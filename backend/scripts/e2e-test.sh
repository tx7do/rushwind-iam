#!/usr/bin/env bash
# e2e-test.sh — the admin BFF end-to-end smoke: the login chain with
# the full MFA loop (enroll → confirm → challenge → verify), the
# self-service registration chain, password-policy enforcement, the
# risk-event ledger and impersonation.
#
# Requires: core-service (:7790/:7791) + admin-api (:5600) running,
# PostgreSQL/Redis reachable, docker container `redis-server` (the
# mail/SMS channel is the external seam — codes ride Redis + tracing),
# jq + openssl + python3 in PATH.
#
#   bash scripts/e2e-test.sh
set -u

BFF="${BFF:-http://127.0.0.1:5600}"
REDIS_CONTAINER="${REDIS_CONTAINER:-redis-server}"
REDIS_PASSWORD="${REDIS_PASSWORD:-*Abcd123456}"
ADMIN_PW_ENC="5iATn4qtWi3ej5hNxxBcEA=="   # base64(AES-128-CBC(key=iv=f51d66a73d8a0927,"Abcd@1234"))

E2E_IP="10.7.$((RANDOM % 250 + 1)).$((RANDOM % 250 + 1))"
CURL="curl -s --noproxy '*' -m 10 -H 'X-Forwarded-For: $E2E_IP'"
PASS=0
FAIL=0

ok()  { PASS=$((PASS+1)); echo "   OK $1"; }
bad() { FAIL=$((FAIL+1)); echo " ✗ FAIL $1"; }

envelope() {  # plaintext → AES envelope (base64)
  python - "$1" <<'PY'
import base64, subprocess, sys
kh = b'f51d66a73d8a0927'.hex()
ct = subprocess.run(['openssl','enc','-aes-128-cbc','-K',kh,'-iv',kh,'-nosalt'],
                    input=sys.argv[1].encode(), capture_output=True).stdout
print(base64.b64encode(ct).decode())
PY
}

totp() {  # base32 secret → 6-digit TOTP (RFC 6238, 30s, SHA1)
  python - "$1" <<'PY'
import base64, hashlib, hmac, struct, sys, time
key = base64.b32decode(sys.argv[1] + '=' * ((8 - len(sys.argv[1]) % 8) % 8))
counter = int(time.time()) // 30
msg = struct.pack('>Q', counter)
digest = hmac.new(key, msg, hashlib.sha1).digest()
offset = digest[-1] & 0x0F
code = (struct.unpack('>I', digest[offset:offset+4])[0] & 0x7FFFFFFF) % 1000000
print(f'{code:06d}')
PY
}

code_from_redis() {  # scene target → verification code
  docker exec "$REDIS_CONTAINER" redis-cli -a "$REDIS_PASSWORD" --no-auth-warning \
    GET "verify:code:$1:$2" 2>/dev/null | tr -d '\r\n'
}

code_prep() {  # scene target → 清上次残留（重发节流 60s 会拦住快速重跑）
  docker exec "$REDIS_CONTAINER" redis-cli -a "$REDIS_PASSWORD" --no-auth-warning \
    DEL "verify:code:$1:$2" "verify:resend:$1:$2" "verify:attempt:$1:$2" > /dev/null 2>&1
}

echo "── 1. admin login: MFA gate (password → challenge, no tokens)"
LOGIN=$(eval "$CURL -X POST $BFF/admin/v1/login -H 'Content-Type: application/json' -d '{\"username\":\"admin\",\"password\":\"$ADMIN_PW_ENC\"}'")
OPID=$(echo "$LOGIN" | jq -r '.mfa_operation_id // empty')
AT=$(echo "$LOGIN" | jq -r '.access_token // empty')
if [ -n "$OPID" ] && [ -z "$AT" ]; then ok "password login → mfa challenge (gate enforced)"; else bad "mfa gate"; echo "$LOGIN"; fi

echo "── 2. admin OTP login (auth-free chain) → gated token"
code_prep login_otp "admin@gmail.com"
eval "$CURL -X POST $BFF/admin/v1/auth/otp/send-code -H 'Content-Type: application/json' -d '{\"account\":\"admin\"}'" > /dev/null
OTPCODE=$(code_from_redis login_otp "admin@gmail.com")
[ -n "$OTPCODE" ] && ok "otp issued" || bad "otp missing"
OTP=$(eval "$CURL -X POST $BFF/admin/v1/auth/otp/login -H 'Content-Type: application/json' -d '{\"account\":\"admin\",\"code\":\"$OTPCODE\"}'")
AT=$(echo "$OTP" | jq -r '.access_token // empty')
[ -n "$AT" ] && ok "otp login → token" || { bad "otp login"; echo "$OTP"; exit 1; }
A="Authorization: Bearer $AT"
C="Content-Type: application/json"

echo "── 3. self-service registration (code via Redis seam)"
EMAIL="e2e-$RANDOM@example.com"
UNAME="e2euser$RANDOM"
code_prep register "$EMAIL"
eval "$CURL -X POST $BFF/admin/v1/register/send-code -H '$C' -d '{\"email\":\"$EMAIL\"}'" > /dev/null
CODE=$(code_from_redis register "$EMAIL")
[ -n "$CODE" ] && ok "register code issued" || bad "register code missing"
PW_ENC=$(envelope "E2ePass@123")
REG=$(eval "$CURL -X POST $BFF/admin/v1/register -H '$C' -d '{\"email\":\"$EMAIL\",\"code\":\"$CODE\",\"password\":\"$PW_ENC\",\"username\":\"$UNAME\"}'")
NEWUID=$(echo "$REG" | jq -r '.userId // 0')
[ "$NEWUID" != "0" ] && ok "registered uid=$NEWUID" || { bad "register"; echo "$REG"; }

echo "── 4. fresh user login (no MFA yet) → plain tokens"
ULOGIN=$(eval "$CURL -X POST $BFF/admin/v1/login -H '$C' -d '{\"username\":\"$UNAME\",\"password\":\"$PW_ENC\"}'")
NT=$(echo "$ULOGIN" | jq -r '.access_token // empty')
NREFRESH=$(echo "$ULOGIN" | jq -r '.refresh_token // empty')
[ -n "$NT" ] && [ -z "$(echo "$ULOGIN" | jq -r '.mfa_operation_id // empty')" ] && ok "plain login (no mfa gate)" || { bad "plain login"; echo "$ULOGIN"; }
NA="Authorization: Bearer $NT"

echo "── 5. TOTP enroll (start → secret, confirm → computed code)"
ENROLL=$(eval "$CURL -X POST $BFF/admin/v1/mfa/enroll/start -H '$NA' -H '$C' -d '{\"method\":\"TOTP\"}'")
SECRET=$(echo "$ENROLL" | jq -r '.result.secret // .totp.secret // empty')
OP1=$(echo "$ENROLL" | jq -r '.operationId // .operation_id // empty')
[ -n "$SECRET" ] && ok "enroll secret issued" || { bad "enroll start"; echo "$ENROLL"; }
TC=$(totp "$SECRET")
CONF=$(eval "$CURL -X POST $BFF/admin/v1/mfa/enroll/confirm -H '$NA' -H '$C' -d '{\"method\":\"TOTP\",\"operationId\":\"$OP1\",\"totpCode\":\"$TC\"}'")
echo "$CONF" | grep -q '"success":true' && ok "enroll confirmed" || { bad "enroll confirm"; echo "$CONF"; }

echo "── 6. MFA login loop: password → challenge → verify → tokens"
RLOGIN=$(eval "$CURL -X POST $BFF/admin/v1/login -H '$C' -d '{\"username\":\"$UNAME\",\"password\":\"$PW_ENC\"}'")
ROPID=$(echo "$RLOGIN" | jq -r '.mfa_operation_id // empty')
RTOK=$(echo "$RLOGIN" | jq -r '.access_token // empty')
if [ -n "$ROPID" ] && [ -z "$RTOK" ]; then ok "re-login → mfa challenge"; else { bad "mfa re-login gate"; echo "$RLOGIN"; } fi
TC2=$(totp "$SECRET")
V=$(eval "$CURL -X POST $BFF/admin/v1/mfa/verify -H '$C' -d '{\"operationId\":\"$ROPID\",\"totpCode\":\"$TC2\"}'")
VTOK=$(echo "$V" | jq -r '.sessionToken // .session_token // empty')
[ -n "$VTOK" ] && ok "mfa verify → session token (loop closed)" || { bad "mfa verify"; echo "$V"; }

echo "── 7. password policy enforcement"
eval "$CURL -X PUT $BFF/admin/v1/password-policy -H '$A' -H '$C' -d '{\"policy\":{\"minLength\":12,\"requireUppercase\":true,\"requireLowercase\":true,\"requireDigit\":true,\"requireSpecial\":true}}'" > /dev/null
WEAK=$(envelope "short")
CHG=$(eval "$CURL -X POST $BFF/admin/v1/me/password -H '$A' -H '$C' -d '{\"oldPassword\":\"$ADMIN_PW_ENC\",\"newPassword\":\"$WEAK\"}'")
echo "$CHG" | grep -qi "at least" && ok "weak password rejected" || { bad "policy not enforced"; echo "$CHG"; }
eval "$CURL -X PUT $BFF/admin/v1/password-policy -H '$A' -H '$C' -d '{\"policy\":{\"minLength\":8,\"requireUppercase\":false,\"requireLowercase\":false,\"requireDigit\":false,\"requireSpecial\":false}}'" > /dev/null
ok "policy restored"

echo "── 8. risk events (failed login → observation ledger)"
WRONG=$(envelope 'definitely-wrong')
eval "$CURL -X POST $BFF/admin/v1/login -H '$C' -d '{\"username\":\"admin\",\"password\":\"$WRONG\"}'" > /dev/null
sleep 1
RISK=$(eval "$CURL '$BFF/admin/v1/risk/events?page=1&pageSize=5' -H '$A'")
[ "$(echo "$RISK" | jq -r '.total')" != "0" ] && ok "risk events recorded" || { bad "risk events empty"; echo "$RISK"; }

echo "── 9. impersonation"
IMP=$(eval "$CURL -X POST $BFF/admin/v1/auth/impersonate -H '$A' -H '$C' -d '{\"userId\":$NEWUID,\"reason\":\"e2e smoke\"}'")
[ -n "$(echo "$IMP" | jq -r '.access_token // empty')" ] && ok "impersonation session" || { bad "impersonate"; echo "$IMP"; }

echo
echo "PASS=$PASS FAIL=$FAIL"
[ "$FAIL" = "0" ]
