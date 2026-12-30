#!/usr/bin/env bash
# e2e-test.sh — the admin BFF end-to-end smoke (self-service chain
# included). Requires: core-service (:7790/:7791) + admin-api (:5600)
# running, PostgreSQL/Redis reachable, docker container `redis-server`
# (for verification-code retrieval — the mail/SMS channel is the
# external seam, codes ride tracing + Redis), jq + openssl in PATH.
#
#   bash scripts/e2e-test.sh
set -u

BFF="${BFF:-http://127.0.0.1:5600}"
REDIS_CONTAINER="${REDIS_CONTAINER:-redis-server}"
REDIS_PASSWORD="${REDIS_PASSWORD:-*Abcd123456}"
ADMIN_PW_ENC="5iATn4qtWi3ej5hNxxBcEA=="   # base64(AES-128-CBC(key=iv=f51d66a73d8a0927,"Abcd@1234"))

CURL="curl -s --noproxy '*' -m 10"
# 每轮随机来源 IP（避免共享空 IP 桶撞验证码小时频控）
E2E_IP="10.7.$((RANDOM % 250 + 1)).$((RANDOM % 250 + 1))"
CURL="$CURL -H 'X-Forwarded-For: $E2E_IP'"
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

code_from_redis() {  # scene target → verification code
  docker exec "$REDIS_CONTAINER" redis-cli -a "$REDIS_PASSWORD" --no-auth-warning \
    GET "verify:code:$1:$2" 2>/dev/null | tr -d '\r\n'
}

code_prep() {  # scene target → 清上次残留（重发节流 60s 会拦住快速重跑）
  docker exec "$REDIS_CONTAINER" redis-cli -a "$REDIS_PASSWORD" --no-auth-warning \n    DEL "verify:code:$1:$2" "verify:resend:$1:$2" "verify:attempt:$1:$2" > /dev/null 2>&1
}

echo "── 1. admin login"
LOGIN=$(eval "$CURL -X POST $BFF/admin/v1/login -H 'Content-Type: application/json' -d '{\"username\":\"admin\",\"password\":\"$ADMIN_PW_ENC\"}'")
AT=$(echo "$LOGIN" | jq -r '.access_token // empty')
[ -n "$AT" ] && ok "login" || { bad "login"; echo "$LOGIN"; exit 1; }
A="Authorization: Bearer $AT"
C="Content-Type: application/json"

echo "── 2. self-service registration (code via Redis seam)"
EMAIL="e2e-$RANDOM@example.com"
code_prep register "$EMAIL"
eval "$CURL -X POST $BFF/admin/v1/register/send-code -H '$C' -d '{\"email\":\"$EMAIL\"}'" > /dev/null
CODE=$(code_from_redis register "$EMAIL")
[ -n "$CODE" ] && ok "register code issued" || bad "register code missing"
PW_ENC=$(envelope "E2ePass@123")
REG=$(eval "$CURL -X POST $BFF/admin/v1/register -H '$C' -d '{\"email\":\"$EMAIL\",\"code\":\"$CODE\",\"password\":\"$PW_ENC\",\"username\":\"e2euser$RANDOM\"}'")
NEWUID=$(echo "$REG" | jq -r '.userId // 0')
[ "$NEWUID" != "0" ] && ok "registered uid=$NEWUID" || { bad "register"; echo "$REG"; }

echo "── 3. OTP login chain"
code_prep login_otp "admin@gmail.com"
eval "$CURL -X POST $BFF/admin/v1/auth/otp/send-code -H '$C' -d '{\"account\":\"admin\"}'" > /dev/null
OTPCODE=$(code_from_redis login_otp "admin@gmail.com")
[ -n "$OTPCODE" ] && ok "otp issued (admin@gmail.com)" || { bad "otp missing"; OTPCODE="000000"; }
OTP=$(eval "$CURL -X POST $BFF/admin/v1/auth/otp/login -H '$C' -d '{\"account\":\"admin\",\"code\":\"$OTPCODE\"}'")
[ -n "$(echo "$OTP" | jq -r '.access_token // empty')" ] && ok "otp login" || { bad "otp login"; echo "$OTP"; }

echo "── 4. password policy enforcement"
eval "$CURL -X PUT $BFF/admin/v1/password-policy -H '$A' -H '$C' -d '{\"policy\":{\"minLength\":12,\"requireUppercase\":true,\"requireLowercase\":true,\"requireDigit\":true,\"requireSpecial\":true}}'" > /dev/null
WEAK=$(envelope "short")
CHG=$(eval "$CURL -X POST $BFF/admin/v1/me/password -H '$A' -H '$C' -d '{\"oldPassword\":\"$ADMIN_PW_ENC\",\"newPassword\":\"$WEAK\"}'")
echo "$CHG" | grep -qi "at least" && ok "weak password rejected" || { bad "policy not enforced"; echo "$CHG"; }
# 还原默认策略（minLength 8，无类别要求）
eval "$CURL -X PUT $BFF/admin/v1/password-policy -H '$A' -H '$C' -d '{\"policy\":{\"minLength\":8,\"requireUppercase\":false,\"requireLowercase\":false,\"requireDigit\":false,\"requireSpecial\":false}}'" > /dev/null
ok "policy restored"

echo "── 5. risk events (failed login → observation ledger)"
WRONG=$(envelope 'definitely-wrong')
eval "$CURL -X POST $BFF/admin/v1/login -H '$C' -d '{\"username\":\"admin\",\"password\":\"$WRONG\"}'" > /dev/null
sleep 1
RISK=$(eval "$CURL '$BFF/admin/v1/risk/events?page=1&pageSize=5' -H '$A'")
[ "$(echo "$RISK" | jq -r '.total')" != "0" ] && ok "risk events recorded" || { bad "risk events empty"; echo "$RISK"; }

echo "── 6. impersonation"
IMP=$(eval "$CURL -X POST $BFF/admin/v1/auth/impersonate -H '$A' -H '$C' -d '{\"userId\":$NEWUID,\"reason\":\"e2e smoke\"}'")
[ -n "$(echo "$IMP" | jq -r '.access_token // empty')" ] && ok "impersonation session" || { bad "impersonate"; echo "$IMP"; }

echo
echo "PASS=$PASS FAIL=$FAIL"
[ "$FAIL" = "0" ]
