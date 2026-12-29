//! The OIDC provider library of the IAM core — the reference's
//! `pkg/oidc`, ported module-for-module:
//!
//! * [`discovery`] — the `/.well-known/openid-configuration` document
//!   and the canonical endpoint path constants.
//! * [`keys`] — the RS256 signing key set (JWKS), PEM load + kid.
//! * [`pkce`] — the S256/plain verifier grammar (43~128).
//! * [`token`] — id_token / access_token / logout_token minting (RS256,
//!   compact JWT), the access-token parser, and the opaque refresh
//!   generator.
//! * [`devkey`] — the bundled development signing key (never
//!   confidential; production overrides via `OIDC_SIGNING_KEY_FILE`).
//!
//! Pure-library design (no HTTP/storage dependencies): endpoint
//! assembly lives in the core service's protocol face, persistence
//! (sea-orm/redis) in its service layer — mirroring the reference's
//! split (`pkg/oidc` vs `internal/service/oidc_service.go`).

pub mod devkey;
pub mod discovery;
pub mod keys;
pub mod pkce;
pub mod token;

// ── Scope 常量（OIDC Core §2）────────────────────────────────────────
pub const SCOPE_OPENID: &str = "openid";
pub const SCOPE_PROFILE: &str = "profile";
pub const SCOPE_EMAIL: &str = "email";
pub const SCOPE_OFFLINE_ACCESS: &str = "offline_access";

// ── GrantType 常量（RFC 6749）────────────────────────────────────────
pub const GRANT_TYPE_AUTHORIZATION_CODE: &str = "authorization_code";
pub const GRANT_TYPE_REFRESH_TOKEN: &str = "refresh_token";
/// M2M 机器对机器授权（RFC 6749 §4.4）。
pub const GRANT_TYPE_CLIENT_CREDENTIALS: &str = "client_credentials";
/// 设备授权码轮询（RFC 8628 §3.4）。
pub const GRANT_TYPE_DEVICE_CODE: &str = "urn:ietf:params:oauth:grant-type:device_code";
/// CIBA 后通道授权轮询（OpenID CIBA Core §7.3.1）。
pub const GRANT_TYPE_CIBA: &str = "urn:openid:params:grant-type:ciba";
/// RFC 8693 令牌交换。
pub const GRANT_TYPE_TOKEN_EXCHANGE: &str = "urn:ietf:params:oauth:grant-type:token-exchange";

/// ResponseType / PKCE method 常量。
pub const RESPONSE_TYPE_CODE: &str = "code";

/// 社区版支持的 scope 集合。
pub fn supported_scopes() -> Vec<&'static str> {
    vec![
        SCOPE_OPENID,
        SCOPE_PROFILE,
        SCOPE_EMAIL,
        SCOPE_OFFLINE_ACCESS,
    ]
}

/// 社区版支持的 response_type 集合。
pub fn supported_response_types() -> Vec<&'static str> {
    vec![RESPONSE_TYPE_CODE]
}

/// 社区版支持的 grant_type 集合。
pub fn supported_grant_types() -> Vec<&'static str> {
    vec![
        GRANT_TYPE_AUTHORIZATION_CODE,
        GRANT_TYPE_REFRESH_TOKEN,
        GRANT_TYPE_CLIENT_CREDENTIALS,
        GRANT_TYPE_DEVICE_CODE,
        GRANT_TYPE_CIBA,
        GRANT_TYPE_TOKEN_EXCHANGE,
    ]
}

/// 社区版支持的 PKCE 方法集合（授权码流一律要求 PKCE，RFC 6749 及
/// OAuth 2.1 方向；plain 仅保留兼容）。
pub fn supported_code_challenge_methods() -> Vec<&'static str> {
    vec![pkce::S256_METHOD, pkce::PLAIN_METHOD]
}

/// 校验请求 scope：必须包含 openid，且全部在白名单内。
pub fn valid_scope(requested: &str, allowed: &[&str]) -> bool {
    if requested.is_empty() {
        return false;
    }
    let mut has_openid = false;
    for scope in token::split_on_space(requested) {
        if scope == SCOPE_OPENID {
            has_openid = true;
        }
        if !allowed.contains(&scope) {
            return false;
        }
    }
    has_openid
}

// ── OAuth2 协议错误码（RFC 6749 §5.2 / OIDC Core §3.1.2.6）──────────
pub mod errors {
    /// 枚举值即 error 参数，响应体 `{"error": "...", "error_description": "..."}`。
    pub const INVALID_REQUEST: &str = "invalid_request";
    pub const INVALID_CLIENT: &str = "invalid_client";
    pub const INVALID_GRANT: &str = "invalid_grant";
    pub const UNAUTHORIZED_CLIENT: &str = "unauthorized_client";
    pub const UNSUPPORTED_GRANT_TYPE: &str = "unsupported_grant_type";
    pub const UNSUPPORTED_RESPONSE_TYPE: &str = "unsupported_response_type";
    pub const ACCESS_DENIED: &str = "access_denied";
    pub const EXPIRED_TOKEN: &str = "expired_token";
    pub const AUTHORIZATION_PENDING: &str = "authorization_pending";
    pub const SLOW_DOWN: &str = "slow_down";
    /// CIBA bc-authorize 错误码（OpenID CIBA Core §7.3.3）。
    pub const UNKNOWN_USER_ID: &str = "unknown_user_id";
    pub const SERVER_ERROR: &str = "server_error";
    /// prompt=none 但需要用户交互（如同意授权）时返回。
    pub const INTERACTION_REQUIRED: &str = "interaction_required";
    /// RFC 6750 资源端点错误码：令牌无效或持有者绑定不满足。
    pub const INVALID_TOKEN: &str = "invalid_token";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_validation_requires_openid_and_whitelisted_entries() {
        let allowed = supported_scopes();
        assert!(valid_scope("openid", &allowed));
        assert!(valid_scope("openid profile email", &allowed));
        assert!(valid_scope("  openid   profile  ", &allowed));
        assert!(!valid_scope("", &allowed));
        assert!(!valid_scope("profile", &allowed), "openid missing");
        assert!(!valid_scope("openid admin", &allowed), "not whitelisted");
    }

    #[test]
    fn capability_lists_match_the_reference_surface() {
        assert_eq!(supported_response_types(), ["code"]);
        assert_eq!(
            supported_grant_types(),
            [
                "authorization_code",
                "refresh_token",
                "client_credentials",
                "urn:ietf:params:oauth:grant-type:device_code",
                "urn:openid:params:grant-type:ciba",
                "urn:ietf:params:oauth:grant-type:token-exchange",
            ]
        );
        assert_eq!(supported_code_challenge_methods(), ["S256", "plain"]);
    }
}
