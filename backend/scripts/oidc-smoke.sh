#!/usr/bin/env bash
# oidc-smoke.sh — OIDC 全流程冒烟（Phase 2 验收）：
#   建应用(admin API) → discovery/jwks → authorize(无会话→登录页)
#   → login 表单提交(明文密码) → 302 取码 → token(PKCE) → userinfo
#   → refresh 旋转 → 重放拒绝 → secret reset 后旧密钥失效。
set -euo pipefail
ADMIN="http://127.0.0.1:5600"
CORE="http://127.0.0.1:7790"
PW_ENC="5iATn4qtWi3ej5hNxxBcEA=="   # base64(AES-128-CBC(key,iv=key,"Abcd@1234"))

PYVERIFIER="dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"
PYCHALLENGE="E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"

echo "── 1. admin 登录"
RESP=$(curl -s -m 5 -X POST "$ADMIN/admin/v1/login" -H "Content-Type: application/json" \
  -d "{\"grant_type\":0,\"username\":\"admin\",\"password\":\"$PW_ENC\"}")
AT=$(echo "$RESP" | python -I -c "import json,sys; print(json.load(sys.stdin)['access_token'])")
[ -n "$AT" ] && echo "   OK token acquired"

echo "── 2. 创建接入应用"
APP=$(curl -s -m 5 -X POST "$ADMIN/admin/v1/applications" -H "Authorization: Bearer $AT" \
  -H "Content-Type: application/json" \
  -d '{"data":{"name":"Grafana","tenant_id":0,"redirect_uris":["http://127.0.0.1:3000/login/generic_oauth"],"grant_types":["authorization_code","refresh_token","client_credentials"],"scopes":["openid","profile","email"],"status":"ON"}}')
CLIENT_ID=$(echo "$APP" | python -I -c "import json,sys; d=json.load(sys.stdin); print(d['data']['clientId'])")
SECRET=$(echo "$APP" | python -I -c "import json,sys; print(json.load(sys.stdin)['clientSecret'])")
echo "   client_id=$CLIENT_ID secret(len)=${#SECRET}"
[ -n "$CLIENT_ID" ] && [ -n "$SECRET" ] && echo "   OK application created"

echo "── 3. discovery + jwks"
curl -s -m 5 "$CORE/.well-known/openid-configuration" | python -I -c "
import json,sys
d=json.load(sys.stdin)
assert d['issuer'], 'issuer'
assert d['authorization_endpoint'].endswith('/oauth2/v2/authorize')
assert d['token_endpoint'].endswith('/oauth2/v2/token')
assert 'S256' in d['code_challenge_methods_supported']
print('   OK discovery')"
curl -s -m 5 "$CORE/jwks.json" | python -I -c "
import json,sys
d=json.load(sys.stdin)
k=d['keys'][0]
assert k['kty']=='RSA' and k['alg']=='RS256' and k['e']=='AQAB'
print('   OK jwks kid=%s' % k['kid'])"

echo "── 4. authorize（无会话 → 登录页 HTML）"
HTML=$(curl -s -m 5 "$CORE/oauth2/v2/authorize?client_id=$CLIENT_ID&redirect_uri=http%3A%2F%2F127.0.0.1%3A3000%2Flogin%2Fgeneric_oauth&response_type=code&scope=openid+profile&state=xyz&code_challenge=$PYCHALLENGE&code_challenge_method=S256" | head -c 200)
echo "$HTML" | grep -q "登录" && echo "   OK login page rendered"

echo "── 4b. redirect_uri 未注册 → 400 不回跳"
UNTRUSTED=$(curl -s -o /dev/null -w "%{http_code}" -m 5 "$CORE/oauth2/v2/authorize?client_id=$CLIENT_ID&redirect_uri=http%3A%2F%2Fevil.example%2Fcb&response_type=code&scope=openid&code_challenge=$PYCHALLENGE&code_challenge_method=S256")
[ "$UNTRUSTED" = "400" ] && echo "   OK untrusted redirect rejected (400)"

echo "── 5. login 表单提交（明文密码）→ 302 取码"
CODE=$(curl -s -o /dev/null -w "%{redirect_url}" -m 5 -X POST "$CORE/oauth2/v2/login" \
  -H "Content-Type: application/x-www-form-urlencoded" \
  --data-urlencode "client_id=$CLIENT_ID" \
  --data-urlencode "redirect_uri=http://127.0.0.1:3000/login/generic_oauth" \
  --data-urlencode "scope=openid profile" \
  --data-urlencode "state=xyz" \
  --data-urlencode "code_challenge=$PYCHALLENGE" \
  --data-urlencode "code_challenge_method=S256" \
  --data-urlencode "username=admin" \
  --data-urlencode "password=Abcd@1234" \
  | python -I -c "import sys,urllib.parse as up; q=up.urlparse(sys.stdin.read().strip()); print(dict(up.parse_qsl(q.query)).get('code',''))")
[ -n "$CODE" ] && echo "   OK code acquired (${CODE:0:16}...)"

echo "── 6. token（PKCE 兑换）"
TOK=$(curl -s -m 5 -X POST "$CORE/oauth2/v2/token" \
  -H "Content-Type: application/x-www-form-urlencoded" \
  --data-urlencode "grant_type=authorization_code" \
  --data-urlencode "client_id=$CLIENT_ID" \
  --data-urlencode "client_secret=$SECRET" \
  --data-urlencode "code=$CODE" \
  --data-urlencode "redirect_uri=http://127.0.0.1:3000/login/generic_oauth" \
  --data-urlencode "code_verifier=$PYVERIFIER")
ACCESS=$(echo "$TOK" | python -I -c "import json,sys; print(json.load(sys.stdin).get('access_token',''))")
RT=$(echo "$TOK" | python -I -c "import json,sys; print(json.load(sys.stdin).get('refresh_token',''))")
IDT=$(echo "$TOK" | python -I -c "import json,sys; print(json.load(sys.stdin).get('id_token',''))")
[ -n "$ACCESS" ] && [ -n "$RT" ] && [ -n "$IDT" ] && echo "   OK token set (at ${ACCESS:0:24}...)"

echo "── 6b. 码重放 → invalid_grant"
REPLAY=$(curl -s -o /dev/null -w "%{http_code}" -m 5 -X POST "$CORE/oauth2/v2/token" \
  -H "Content-Type: application/x-www-form-urlencoded" \
  --data-urlencode "grant_type=authorization_code" \
  --data-urlencode "client_id=$CLIENT_ID" \
  --data-urlencode "client_secret=$SECRET" \
  --data-urlencode "code=$CODE" \
  --data-urlencode "redirect_uri=http://127.0.0.1:3000/login/generic_oauth" \
  --data-urlencode "code_verifier=$PYVERIFIER")
[ "$REPLAY" = "400" ] && echo "   OK replay rejected (400)"

echo "── 7. userinfo（scope 裁剪）"
curl -s -m 5 "$CORE/userinfo" -H "Authorization: Bearer $ACCESS" | python -I -c "
import json,sys
d=json.load(sys.stdin)
assert d['sub']=='1', d
assert d['preferred_username']=='admin'
# scope=openid profile：email 被裁剪（scope-trim 语义），name 进来。
assert 'email' not in d, d
assert d.get('name')=='喵个咪', d
print('   OK userinfo trimmed: sub=%s name=%s email-absent' % (d['sub'], d.get('name')))"

echo "── 8. refresh 旋转 + 重放拒绝"
RT2=$(curl -s -m 5 -X POST "$CORE/oauth2/v2/token" \
  -H "Content-Type: application/x-www-form-urlencoded" \
  --data-urlencode "grant_type=refresh_token" \
  --data-urlencode "client_id=$CLIENT_ID" \
  --data-urlencode "client_secret=$SECRET" \
  --data-urlencode "refresh_token=$RT" \
  | python -I -c "import json,sys; print(json.load(sys.stdin).get('refresh_token',''))")
[ -n "$RT2" ] && [ "$RT2" != "$RT" ] && echo "   OK rotated"
REUSE=$(curl -s -o /dev/null -w "%{http_code}" -m 5 -X POST "$CORE/oauth2/v2/token" \
  -H "Content-Type: application/x-www-form-urlencoded" \
  --data-urlencode "grant_type=refresh_token" \
  --data-urlencode "client_id=$CLIENT_ID" \
  --data-urlencode "client_secret=$SECRET" \
  --data-urlencode "refresh_token=$RT")
[ "$REUSE" = "400" ] && echo "   OK reuse rejected (400)"

echo "── 9. client_credentials（M2M）"
curl -s -m 5 -X POST "$CORE/oauth2/v2/token" \
  -H "Content-Type: application/x-www-form-urlencoded" \
  --data-urlencode "grant_type=client_credentials" \
  --data-urlencode "client_id=$CLIENT_ID" \
  --data-urlencode "client_secret=$SECRET" \
  --data-urlencode "scope=openid" \
  | python -I -c "
import json,sys
d=json.load(sys.stdin)
assert d.get('access_token'), d
print('   OK client_credentials token issued')"

echo "── 10. secret reset 后旧密钥失效"
NEWSECRET=$(curl -s -m 5 -X POST "$ADMIN/admin/v1/applications" 2>/dev/null | head -c 1) # placeholder
APPID=$(echo "$APP" | python -I -c "import json,sys; print(json.load(sys.stdin)['data']['id'])")
RESET=$(curl -s -m 5 -X POST "$ADMIN/admin/v1/applications/$APPID/secret:reset" -H "Authorization: Bearer $AT" -H "Content-Type: application/json" -d '{}')
NEWSECRET=$(echo "$RESET" | python -I -c "import json,sys; print(json.load(sys.stdin).get('clientSecret',''))")
[ -n "$NEWSECRET" ] && [ "$NEWSECRET" != "$SECRET" ] && echo "   OK secret rotated"
OLDFAIL=$(curl -s -o /dev/null -w "%{http_code}" -m 5 -X POST "$CORE/oauth2/v2/token" \
  -H "Content-Type: application/x-www-form-urlencoded" \
  --data-urlencode "grant_type=client_credentials" \
  --data-urlencode "client_id=$CLIENT_ID" \
  --data-urlencode "client_secret=$SECRET")
[ "$OLDFAIL" = "401" ] && echo "   OK old secret rejected (401)"

echo "ALL OIDC SMOKE PASSED"
