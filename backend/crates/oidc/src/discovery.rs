//! Discovery 文档（OIDC Discovery §3）——第三方系统（Grafana/GitLab/
//! Jenkins…）自动配置所需的最小充分集。字段与 Go 侧 DiscoveryDocument
//! 逐一对应（serde 蛇形命名即 JSON 键，与 Go 的 json tag 一致）。

/// 规范路径常量（discovery 与 protocol 装配共用，漂移即编译错）。
pub mod paths {
    pub const DISCOVERY: &str = "/.well-known/openid-configuration";
    pub const JWKS: &str = "/jwks.json";
    pub const AUTHORIZE: &str = "/oauth2/v2/authorize";
    pub const TOKEN: &str = "/oauth2/v2/token";
    pub const USERINFO: &str = "/userinfo";
    /// 内置登录页表单提交端点（非协议端点）。
    pub const LOGIN: &str = "/oauth2/v2/login";
    /// 令牌自检端点（RFC 7662 §2；client 认证后查询令牌状态）。
    pub const INTROSPECTION: &str = "/oauth2/v2/token/introspection";
    /// 令牌吊销端点（RFC 7009 §2）。
    pub const REVOKE: &str = "/oauth2/v2/revoke";
    /// 动态客户端注册端点（RFC 7591；管理子端点为 /{client_id}）。
    pub const REGISTER: &str = "/oauth2/v2/register";
    /// 推送授权请求端点（RFC 9126）。
    pub const PAR: &str = "/oauth2/v2/par";
    /// CIBA 后通道认证端点（OpenID CIBA Core）。
    pub const CIBA: &str = "/oauth2/v2/bc-authorize";
    /// CIBA 用户确认页（非协议端点）。
    pub const CIBA_APPROVAL: &str = "/oauth2/v2/ciba";
    /// OIDC Session Management 的 OP iframe 端点。
    pub const CHECK_SESSION: &str = "/oauth2/v2/check-session";
    /// 设备授权码验证/批准页（RFC 8628 §3.3）。
    pub const DEVICE: &str = "/oauth2/v2/device";
    /// RP 发起的单点登出（front-channel 简化版）。
    pub const LOGOUT: &str = "/oauth2/v2/logout";
    /// 授权同意页（非协议端点）。
    pub const CONSENT: &str = "/oauth2/v2/consent";
    /// 公开品牌查询端点（登录前匿名可读）。
    pub const BRANDING: &str = "/oauth2/v2/branding";
    /// 登录页身份源端点（B2B 组织感知；公开匿名）。
    pub const IDENTITY_SOURCES: &str = "/oauth2/v2/identity-sources";
}

/// OIDC Discovery 文档。serde 跳过 None（对应 Go 的 omitempty）。
#[derive(Debug, serde::Serialize)]
pub struct DiscoveryDocument {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub userinfo_endpoint: String,
    pub jwks_uri: String,

    pub response_types_supported: Vec<&'static str>,
    pub grant_types_supported: Vec<&'static str>,
    pub subject_types_supported: Vec<&'static str>,
    pub id_token_signing_alg_values_supported: Vec<&'static str>,
    pub scopes_supported: Vec<&'static str>,
    pub code_challenge_methods_supported: Vec<&'static str>,

    pub claims_supported: Vec<&'static str>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub introspection_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_authorization_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revocation_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_session_iframe: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backchannel_authentication_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backchannel_token_delivery_modes_supported: Option<Vec<&'static str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pushed_authorization_request_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frontchannel_logout_supported: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frontchannel_logout_session_supported: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_endpoint_auth_methods_supported: Option<Vec<&'static str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_exchange_supported: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_types_supported: Option<Vec<&'static str>>,
}

/// 以 issuer（如 https://auth.example.com）构建 Discovery 文档。
/// 端点一律绝对 URL（规范要求）。
pub fn new_discovery_document(issuer: &str) -> DiscoveryDocument {
    DiscoveryDocument {
        issuer: issuer.to_string(),
        authorization_endpoint: format!("{}{}", issuer, paths::AUTHORIZE),
        token_endpoint: format!("{}{}", issuer, paths::TOKEN),
        userinfo_endpoint: format!("{}{}", issuer, paths::USERINFO),
        jwks_uri: format!("{}{}", issuer, paths::JWKS),

        response_types_supported: crate::supported_response_types(),
        grant_types_supported: crate::supported_grant_types(),
        subject_types_supported: vec!["public"],
        id_token_signing_alg_values_supported: vec!["RS256"],
        scopes_supported: crate::supported_scopes(),
        code_challenge_methods_supported: crate::supported_code_challenge_methods(),

        claims_supported: vec![
            "iss",
            "sub",
            "aud",
            "exp",
            "iat",
            "auth_time",
            "nonce",
            "preferred_username",
            "name",
            "nickname",
            "email",
            "email_verified",
            "phone_number",
            "tenant_id",
        ],

        introspection_endpoint: Some(format!("{}{}", issuer, paths::INTROSPECTION)),
        revocation_endpoint: Some(format!("{}{}", issuer, paths::REVOKE)),
        device_authorization_endpoint: Some(format!("{}{}", issuer, paths::DEVICE)),
        registration_endpoint: Some(format!("{}{}", issuer, paths::REGISTER)),
        check_session_iframe: Some(format!("{}{}", issuer, paths::CHECK_SESSION)),
        backchannel_authentication_endpoint: Some(format!("{}{}", issuer, paths::CIBA)),
        backchannel_token_delivery_modes_supported: Some(vec!["poll"]),
        pushed_authorization_request_endpoint: Some(format!("{}{}", issuer, paths::PAR)),
        frontchannel_logout_supported: Some(true),
        frontchannel_logout_session_supported: Some(true),
        token_endpoint_auth_methods_supported: Some(vec![
            "client_secret_post",
            "client_secret_basic",
        ]),
        token_exchange_supported: Some(true),
        token_types_supported: Some(vec![crate::token::TOKEN_TYPE_ACCESS]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_carries_absolute_endpoints_off_the_issuer() {
        let doc = new_discovery_document("http://localhost:7790");
        assert_eq!(doc.issuer, "http://localhost:7790");
        assert_eq!(
            doc.authorization_endpoint,
            "http://localhost:7790/oauth2/v2/authorize"
        );
        assert_eq!(doc.jwks_uri, "http://localhost:7790/jwks.json");
        assert_eq!(doc.userinfo_endpoint, "http://localhost:7790/userinfo");
    }

    #[test]
    fn json_keys_match_the_go_wire_shapes() {
        let doc = new_discovery_document("https://auth.example.com");
        let json = serde_json::to_value(&doc).unwrap();
        for key in [
            "issuer",
            "authorization_endpoint",
            "token_endpoint",
            "userinfo_endpoint",
            "jwks_uri",
            "response_types_supported",
            "grant_types_supported",
            "subject_types_supported",
            "id_token_signing_alg_values_supported",
            "scopes_supported",
            "code_challenge_methods_supported",
            "claims_supported",
            "introspection_endpoint",
            "revocation_endpoint",
            "check_session_iframe",
            "frontchannel_logout_supported",
        ] {
            assert!(json.get(key).is_some(), "{key} missing");
        }
        assert_eq!(
            json["response_types_supported"],
            serde_json::json!(["code"])
        );
        assert_eq!(
            json["id_token_signing_alg_values_supported"],
            serde_json::json!(["RS256"])
        );
    }
}
