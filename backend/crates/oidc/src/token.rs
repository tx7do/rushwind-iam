//! OIDC 令牌签发器（RS256）——Go 侧 token.go 的移植。进程内单例，由
//! core 的协议装配处构造。prevKey/prevKid 为密钥轮换过渡期的上一代
//! 密钥（新 kid 签发、新旧双验）。
//!
//! JWT 是手写的紧凑三段式（header.payload.signature）——依赖面只收
//! rsa/sha2/base64，签名即 RSASSA-PKCS1-v1_5-SHA256。

use base64::Engine as _;
use chrono::{DateTime, Utc};
use rsa::pkcs1v15::{Signature, SigningKey, VerifyingKey};
use rsa::sha2::Sha256;
use rsa::signature::{SignatureEncoding, Signer, Verifier};
use rsa::{RsaPrivateKey, RsaPublicKey};
use serde_json::{Map, Value};

/// access_token 的 typ claim（userinfo 只认 typ=access_token）。
pub const TOKEN_TYPE_ACCESS: &str = "access_token";

/// 社区版默认有效期（秒）。
pub const AUTHORIZATION_CODE_TTL: i64 = 10 * 60; // 授权码 10 分钟
pub const ACCESS_TOKEN_TTL: i64 = 3600; // access token 1 小时
pub const ID_TOKEN_TTL: i64 = 3600; // id token 1 小时
pub const REFRESH_TOKEN_TTL: i64 = 8 * 3600; // refresh token 8 小时

/// 令牌中的主体信息（service 层从 user 行填充）。
#[derive(Debug, Clone, Default)]
pub struct UserClaims {
    pub user_id: i64,
    pub tenant_id: i64,
    /// 登录名 → preferred_username。
    pub username: String,
    /// 按 scope 裁剪后进入 id_token。
    pub realname: String,
    pub nickname: String,
    pub email: String,
    pub mobile: String,
    /// 角色 claim（资源端免回查）。
    pub role_codes: Vec<String>,
    /// 应用级自定义 claims（键不得覆盖保留键——合并时跳过保留键）。
    pub extra: Map<String, Value>,
    /// OIDC 会话 ID（仅进 access_token，不进 id_token）。
    pub session_id: String,
}

/// RFC 6749 §5.1 令牌响应 + OIDC id_token。
#[derive(Debug, Clone, serde::Serialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: &'static str, // Bearer
    pub expires_in: i64,          // 秒
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_token: Option<String>,
    pub scope: String,
}

/// OIDC 令牌签发器。`prev` 为轮换过渡期的上一代密钥。
pub struct TokenIssuer {
    key: RsaPrivateKey,
    signing: SigningKey<Sha256>,
    kid: String,
    issuer: String,
    prev_key: Option<(RsaPrivateKey, SigningKey<Sha256>, String)>,
}

impl TokenIssuer {
    /// 构造签发器。`pem_data` 为 PEM 私钥；kid/issuer 见 Discovery。
    pub fn new(pem_data: &str, kid: &str, issuer: &str) -> Result<Self, String> {
        let key = crate::keys::parse_private_key_pem(pem_data)?;
        let signing = SigningKey::<Sha256>::new(key.clone());
        Ok(Self {
            key,
            signing,
            kid: if kid.is_empty() {
                crate::keys::DEFAULT_KEY_ID.to_string()
            } else {
                kid.to_string()
            },
            issuer: issuer.to_string(),
            prev_key: None,
        })
    }

    /// 注入上一代签名密钥（轮换过渡期：主 kid 签发、新旧双验）。
    pub fn set_previous_key(&mut self, pem_data: &str, prev_kid: &str) -> Result<(), String> {
        let key = crate::keys::parse_private_key_pem(pem_data)?;
        let signing = SigningKey::<Sha256>::new(key.clone());
        self.prev_key = Some((
            key,
            signing,
            if prev_kid.is_empty() {
                crate::keys::DEFAULT_KEY_ID.to_string()
            } else {
                prev_kid.to_string()
            },
        ));
        Ok(())
    }

    /// 主公钥（JWKS 构建/测试校验用）。
    pub fn public_key(&self) -> RsaPublicKey {
        RsaPublicKey::from(&self.key)
    }

    /// 签名密钥 ID。
    pub fn key_id(&self) -> &str {
        &self.kid
    }

    /// 轮换期全部公钥（JWKS 输出：主 + 上一代直至过渡期结束）。
    pub fn all_keys(&self) -> Vec<RsaPublicKey> {
        let mut keys = vec![self.public_key()];
        if let Some((key, _, _)) = &self.prev_key {
            keys.push(RsaPublicKey::from(key));
        }
        keys
    }

    /// 与 [`Self::all_keys`] 一一对应的 kid 清单。
    pub fn all_kids(&self) -> Vec<String> {
        let mut kids = vec![self.kid.clone()];
        if let Some((_, _, kid)) = &self.prev_key {
            kids.push(kid.clone());
        }
        kids
    }

    /// 为已授权用户签发令牌集。
    /// - client_id/scope：客户端 ID 与本次授权的 scope（已白名单校验）；
    /// - nonce：授权请求透传（OIDC Core §3.1.2.1），进 id_token 抵御重放。
    pub fn issue_tokens(
        &self,
        client_id: &str,
        scope: &str,
        nonce: &str,
        claims: &UserClaims,
        now: DateTime<Utc>,
    ) -> Result<TokenResponse, String> {
        let id_token = self.sign_id_token(client_id, scope, nonce, claims, now)?;
        let access_token = self.sign_access_token(client_id, scope, claims, now)?;
        Ok(TokenResponse {
            access_token,
            token_type: "Bearer",
            expires_in: ACCESS_TOKEN_TTL,
            refresh_token: Some(generate_opaque_token()),
            id_token: Some(id_token),
            scope: scope.to_string(),
        })
    }

    /// 签发 M2M（client_credentials，RFC 6749 §4.4）访问令牌：sub=client_id
    /// （机器身份，无用户语义），不签 id_token、不发 refresh_token。
    pub fn issue_client_credentials_token(
        &self,
        client_id: &str,
        tenant_id: i64,
        scope: &str,
        now: DateTime<Utc>,
    ) -> Result<TokenResponse, String> {
        let mut claims = Map::new();
        claims.insert("iss".into(), self.issuer.clone().into());
        claims.insert("sub".into(), client_id.into());
        claims.insert("aud".into(), vec![client_id].into());
        claims.insert("exp".into(), (now.timestamp() + ACCESS_TOKEN_TTL).into());
        claims.insert("iat".into(), now.timestamp().into());
        claims.insert("scope".into(), scope.into());
        claims.insert("typ".into(), TOKEN_TYPE_ACCESS.into());
        claims.insert("tenant_id".into(), tenant_id.into());
        claims.insert("client_credentials".into(), true.into());
        let access_token = self.encode(&claims, now)?;
        Ok(TokenResponse {
            access_token,
            token_type: "Bearer",
            expires_in: ACCESS_TOKEN_TTL,
            refresh_token: None,
            id_token: None,
            scope: scope.to_string(),
        })
    }

    /// 签发 back-channel logout_token（OIDC Back-Channel Logout 1.0）：
    /// claims 必含 events 标记与 sub/aud；logout_token 不得包含 nonce。
    pub fn sign_logout_token(
        &self,
        client_id: &str,
        user_id: i64,
        now: DateTime<Utc>,
    ) -> Result<String, String> {
        let mut claims = Map::new();
        claims.insert("iss".into(), self.issuer.clone().into());
        claims.insert("sub".into(), user_id.to_string().into());
        claims.insert("aud".into(), vec![client_id].into());
        claims.insert("iat".into(), now.timestamp().into());
        claims.insert("exp".into(), (now.timestamp() + 120).into());
        claims.insert(
            "events".into(),
            serde_json::json!({
                "http://schemas.openid.net/event/backchannel-logout": {}
            }),
        );
        self.encode(&claims, now)
    }

    /// 校验并解析本签发器签发的 access_token（UserInfo 端点用）。
    /// 非 access_token 类型的 JWT（如 id_token 被误当 Bearer）一律拒绝。
    pub fn parse_access_token(&self, token: &str) -> Result<Map<String, Value>, String> {
        let claims = self.decode(token)?;
        let typ = claims
            .get("typ")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if typ != TOKEN_TYPE_ACCESS {
            return Err("oidc: wrong token type for userinfo".to_string());
        }
        Ok(claims)
    }

    // ── 内部：签发与验证 ────────────────────────────────────────────

    /// 签发 id_token（OIDC Core §2 必需 claims + scope 决定的 profile/email
    /// claims）。sub = 用户 ID 十进制（OIDC 要求 sub 稳定且 ≤255 字符）。
    fn sign_id_token(
        &self,
        client_id: &str,
        scope: &str,
        nonce: &str,
        c: &UserClaims,
        now: DateTime<Utc>,
    ) -> Result<String, String> {
        let mut claims = Map::new();
        claims.insert("iss".into(), self.issuer.clone().into());
        claims.insert("sub".into(), c.user_id.to_string().into());
        claims.insert("aud".into(), vec![client_id.to_string()].into());
        claims.insert("exp".into(), (now.timestamp() + ID_TOKEN_TTL).into());
        claims.insert("iat".into(), now.timestamp().into());
        // auth_time：本实现登录即授权，取签发时刻。
        claims.insert("auth_time".into(), now.timestamp().into());
        claims.insert("preferred_username".into(), c.username.clone().into());
        claims.insert("tenant_id".into(), c.tenant_id.into());
        claims.insert("roles".into(), c.role_codes.clone().into());
        if !nonce.is_empty() {
            claims.insert("nonce".into(), nonce.into());
        }
        merge_extra_claims(&mut claims, &c.extra);
        if has_scope(scope, "profile") {
            if !c.nickname.is_empty() {
                claims.insert("nickname".into(), c.nickname.clone().into());
            }
            if !c.realname.is_empty() {
                claims.insert("name".into(), c.realname.clone().into());
            }
        }
        if has_scope(scope, "email") && !c.email.is_empty() {
            claims.insert("email".into(), c.email.clone().into());
            claims.insert("email_verified".into(), true.into());
        }
        self.encode(&claims, now)
    }

    /// 签发 access_token（JWT 化，资源端 JWKS 自验免回查；sub 与 id_token
    /// 一致，附 tenant/roles 供资源端粗粒度判定）。
    fn sign_access_token(
        &self,
        client_id: &str,
        scope: &str,
        c: &UserClaims,
        now: DateTime<Utc>,
    ) -> Result<String, String> {
        let mut claims = Map::new();
        claims.insert("iss".into(), self.issuer.clone().into());
        claims.insert("sub".into(), c.user_id.to_string().into());
        claims.insert("aud".into(), vec![client_id.to_string()].into());
        claims.insert("exp".into(), (now.timestamp() + ACCESS_TOKEN_TTL).into());
        claims.insert("iat".into(), now.timestamp().into());
        claims.insert("scope".into(), scope.into());
        claims.insert("typ".into(), TOKEN_TYPE_ACCESS.into());
        claims.insert("tenant_id".into(), c.tenant_id.into());
        claims.insert("roles".into(), c.role_codes.clone().into());
        if !c.session_id.is_empty() {
            claims.insert("sid".into(), c.session_id.clone().into());
        }
        merge_extra_claims(&mut claims, &c.extra);
        self.encode(&claims, now)
    }

    /// 紧凑三段式 RS256 编码（header 固定 {"alg":"RS256","typ":"JWT"} +
    /// kid）。
    fn encode(&self, claims: &Map<String, Value>, _now: DateTime<Utc>) -> Result<String, String> {
        let header = serde_json::json!({"alg": "RS256", "typ": "JWT", "kid": self.kid});
        let signing_input = format!(
            "{}.{}",
            b64url_json(&header),
            b64url_json(&Value::Object(claims.clone()))
        );
        let signature: Signature = self.signing.sign(signing_input.as_bytes());
        Ok(format!(
            "{}.{}",
            signing_input,
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(signature.to_bytes())
        ))
    }

    /// 验签 + 声明解码（RS256 only；按 kid 选钥——轮换过渡期旧 kid 的
    /// 存量令牌在过期前仍可验证；exp 过期拒绝）。
    fn decode(&self, token: &str) -> Result<Map<String, Value>, String> {
        let mut parts = token.split('.');
        let (h, p, s) = match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some(h), Some(p), Some(s), None)
                if !h.is_empty() && !p.is_empty() && !s.is_empty() =>
            {
                (h, p, s)
            }
            _ => return Err("oidc: invalid access token".to_string()),
        };
        let header: Value = serde_json::from_slice(&b64url_decode(h)?)
            .map_err(|e| format!("oidc: header decode: {e}"))?;
        if header.get("alg").and_then(Value::as_str) != Some("RS256") {
            return Err(format!(
                "oidc: unexpected signing method {}",
                header.get("alg").and_then(Value::as_str).unwrap_or("?")
            ));
        }
        let kid = header
            .get("kid")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let verifying = self.verifying_key_for(kid);
        let signature_bytes = b64url_decode(s)?;
        let signature = Signature::try_from(&signature_bytes[..])
            .map_err(|e| format!("oidc: signature decode: {e}"))?;
        let signing_input = format!("{h}.{p}");
        verifying
            .verify(signing_input.as_bytes(), &signature)
            .map_err(|_| "oidc: invalid access token".to_string())?;
        let claims: Value = serde_json::from_slice(&b64url_decode(p)?)
            .map_err(|e| format!("oidc: claims decode: {e}"))?;
        let claims = claims
            .as_object()
            .cloned()
            .ok_or("oidc: invalid access token claims")?;
        // exp 校验：缺 exp 或已过期一律拒绝。
        let exp = claims
            .get("exp")
            .and_then(Value::as_i64)
            .ok_or("oidc: invalid access token")?;
        if chrono::Utc::now().timestamp() >= exp {
            return Err("oidc: invalid access token".to_string());
        }
        Ok(claims)
    }

    fn verifying_key_for(&self, kid: &str) -> VerifyingKey<Sha256> {
        if let Some((key, _, prev_kid)) = &self.prev_key {
            if kid == prev_kid {
                return VerifyingKey::<Sha256>::new(RsaPublicKey::from(key));
            }
        }
        VerifyingKey::<Sha256>::new(self.public_key())
    }
}

/// 合并应用级自定义 claims；保留键（协议语义）不覆盖。
fn merge_extra_claims(dst: &mut Map<String, Value>, extra: &Map<String, Value>) {
    const RESERVED: [&str; 17] = [
        "iss",
        "sub",
        "aud",
        "exp",
        "iat",
        "nbf",
        "jti",
        "scope",
        "typ",
        "nonce",
        "auth_time",
        "tenant_id",
        "roles",
        "sid",
        "preferred_username",
        "client_credentials",
        "events",
    ];
    for (k, v) in extra {
        if !RESERVED.contains(&k.as_str()) {
            dst.insert(k.clone(), v.clone());
        }
    }
}

/// 判断 scope 串是否包含指定项。
pub fn has_scope(scope: &str, target: &str) -> bool {
    split_on_space(scope).contains(&target)
}

/// 256-bit 随机 opaque 串（refresh token 不做 JWT——旋转与吊销在服务端
/// 判定，泄露面与自验价值不匹配）。
pub fn generate_opaque_token() -> String {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use rand::RngCore as _;
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn b64url_json(value: &Value) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .encode(serde_json::to_string(value).expect("json must serialize"))
}

fn b64url_decode(segment: &str) -> Result<Vec<u8>, String> {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(segment)
        .map_err(|e| format!("oidc: base64url decode: {e}"))
}

/// 手写空白切分（Go 侧 splitOnSpace 对齐：空格/制表/换行）。
pub fn split_on_space(s: &str) -> Vec<&str> {
    s.split([' ', '\t', '\n', '\r'])
        .filter(|p| !p.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devkey::DEV_SIGNING_KEY_PEM;

    fn issuer() -> TokenIssuer {
        TokenIssuer::new(DEV_SIGNING_KEY_PEM, "", "http://localhost:7790").unwrap()
    }

    fn claims() -> UserClaims {
        UserClaims {
            user_id: 42,
            tenant_id: 7,
            username: "admin".into(),
            nickname: "Admin".into(),
            realname: "Platform Admin".into(),
            email: "admin@example.com".into(),
            role_codes: vec!["platform:admin".into()],
            session_id: "sess-1".into(),
            ..Default::default()
        }
    }

    #[test]
    fn issued_pair_carries_the_contract_claims() {
        let issuer = issuer();
        let now = chrono::Utc::now();
        let resp = issuer
            .issue_tokens("grafana", "openid profile email", "nonce-1", &claims(), now)
            .unwrap();
        assert_eq!(resp.token_type, "Bearer");
        assert_eq!(resp.expires_in, ACCESS_TOKEN_TTL);
        // refresh token：256-bit opaque（base64url 43 字符）。
        let rt = resp.refresh_token.as_deref().unwrap();
        assert_eq!(rt.len(), 43, "{rt}");

        // id_token：scope 裁剪的 profile/email claims 进来，sid 不进。
        let id_token = resp.id_token.clone().unwrap();
        let id_claims = decode_payload_unverified(&id_token);
        assert_eq!(id_claims["sub"], "42");
        assert_eq!(id_claims["nonce"], "nonce-1");
        assert_eq!(id_claims["preferred_username"], "admin");
        assert_eq!(id_claims["nickname"], "Admin");
        assert_eq!(id_claims["email"], "admin@example.com");
        assert_eq!(id_claims["tenant_id"], 7);
        assert!(id_claims.get("sid").is_none());

        // access_token：typ/scope/sid 全进。
        let at_claims = decode_payload_unverified(&resp.access_token);
        assert_eq!(at_claims["typ"], TOKEN_TYPE_ACCESS);
        assert_eq!(at_claims["scope"], "openid profile email");
        assert_eq!(at_claims["sid"], "sess-1");

        // 本签发器的 parse：access 过验，id_token 拒绝（typ 不对）。
        assert!(issuer.parse_access_token(&resp.access_token).is_ok());
        assert!(issuer.parse_access_token(&resp.id_token.unwrap()).is_err());
    }

    #[test]
    fn tampered_tokens_refuse() {
        let issuer = issuer();
        let resp = issuer
            .issue_tokens("app", "openid", "", &claims(), chrono::Utc::now())
            .unwrap();
        let at = resp.access_token;
        // 篡改 payload 段（末字符翻转）。
        let mut segments: Vec<String> = at.split('.').map(str::to_owned).collect();
        let payload = &mut segments[1];
        if payload.ends_with('x') {
            payload.replace_range(payload.len() - 1.., "y");
        } else {
            payload.replace_range(payload.len() - 1.., "x");
        }
        let tampered = segments.join(".");
        assert!(issuer.parse_access_token(&tampered).is_err());
        // 原令牌完好可验。
        assert!(issuer.parse_access_token(&at).is_ok());
    }

    #[test]
    fn logout_token_carries_events_without_nonce() {
        let issuer = issuer();
        let token = issuer
            .sign_logout_token("grafana", 42, chrono::Utc::now())
            .unwrap();
        let claims = decode_payload_unverified(&token);
        assert!(claims["events"]
            .get("http://schemas.openid.net/event/backchannel-logout")
            .is_some());
        assert!(claims.get("nonce").is_none());
    }

    #[test]
    fn client_credentials_token_identifies_the_machine() {
        let issuer = issuer();
        let resp = issuer
            .issue_client_credentials_token("ci-runner", 3, "openid", chrono::Utc::now())
            .unwrap();
        assert!(resp.id_token.is_none());
        assert!(resp.refresh_token.is_none());
        let claims = issuer.parse_access_token(&resp.access_token).unwrap();
        assert_eq!(claims["sub"], "ci-runner");
        assert_eq!(claims["client_credentials"], true);
    }

    #[test]
    fn scope_helpers_split_on_any_whitespace() {
        assert!(has_scope("openid profile", "profile"));
        assert!(!has_scope("openid profile", "email"));
        assert_eq!(split_on_space("a\tb\nc d"), ["a", "b", "c", "d"]);
    }

    /// 测试辅助：不验签解码 payload（结构断言用）。
    fn decode_payload_unverified(token: &str) -> Map<String, Value> {
        let payload = token.split('.').nth(1).expect("payload segment");
        let bytes = b64url_decode(payload).unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }
}
