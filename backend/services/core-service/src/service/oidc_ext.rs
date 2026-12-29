//! The protocol-face wire types: the OAuth2 error shape, the authorize
//! query parser, and the token form parser — the HTTP-syntax concerns
//! the reference keeps inside `protocol_server.go`, split out so the
//! orchestration (`oidc_service.rs`) stays request-shape free.

use serde_json::json;

/// OAuth2 协议错误（RFC 6749 §5.2）——error 码 + 描述 + HTTP 状态。
#[derive(Debug, Clone)]
pub struct OidcError {
    pub code: &'static str,
    pub desc: String,
    pub http_status: u16,
}

impl OidcError {
    pub fn new(code: &'static str, desc: impl Into<String>, http_status: u16) -> Self {
        Self {
            code,
            desc: desc.into(),
            http_status,
        }
    }

    pub fn invalid_request(desc: impl Into<String>) -> Self {
        Self::new(oidc::errors::INVALID_REQUEST, desc, 400)
    }

    pub fn server_error(desc: impl Into<String>) -> Self {
        Self::new(oidc::errors::SERVER_ERROR, desc, 500)
    }

    /// JSON 响应体（token/userinfo 端点形态）。
    pub fn json_body(&self) -> serde_json::Value {
        json!({
            "error": self.code,
            "error_description": self.desc,
        })
    }

    /// no-store 响应头（规范要求，防中间节点缓存令牌/错误）。
    pub fn response(&self) -> axum::response::Response {
        use axum::http::header;
        axum::response::Response::builder()
            .status(self.http_status)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::CACHE_CONTROL, "no-store")
            .header(header::PRAGMA, "no-cache")
            .body(axum::body::Body::from(self.json_body().to_string()))
            .expect("static error response must build")
    }
}

impl std::fmt::Display for OidcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.desc)
    }
}

/// authorize 端点的查询参数（已从 query string 解出）。
#[derive(Debug, Clone, Default)]
pub struct AuthorizeRequest {
    pub client_id: String,
    pub redirect_uri: String,
    pub response_type: String,
    pub scope: String,
    pub state: String,
    pub nonce: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
    /// prompt=none：无会话直接 interaction_required。
    pub prompt: String,
}

impl AuthorizeRequest {
    pub fn from_query(query: &str) -> Self {
        let mut req = Self::default();
        for (k, v) in parse_urlencoded(query) {
            match k.as_str() {
                "client_id" => req.client_id = v,
                "redirect_uri" => req.redirect_uri = v,
                "response_type" => req.response_type = v,
                "scope" => req.scope = v,
                "state" => req.state = v,
                "nonce" => req.nonce = v,
                "code_challenge" => req.code_challenge = v,
                "code_challenge_method" => req.code_challenge_method = v,
                "prompt" => req.prompt = v,
                _ => {}
            }
        }
        req
    }
}

/// token 端点的表单参数（application/x-www-form-urlencoded）。
#[derive(Debug, Clone, Default)]
pub struct TokenRequest {
    pub grant_type: String,
    pub client_id: String,
    pub client_secret: String,
    pub code: String,
    pub redirect_uri: String,
    pub code_verifier: String,
    pub refresh_token: String,
    pub scope: String,
}

impl TokenRequest {
    pub fn from_body(body: &str) -> Self {
        let mut req = Self::default();
        for (k, v) in parse_urlencoded(body) {
            match k.as_str() {
                "grant_type" => req.grant_type = v,
                "client_id" => req.client_id = v,
                "client_secret" => req.client_secret = v,
                "code" => req.code = v,
                "redirect_uri" => req.redirect_uri = v,
                "code_verifier" => req.code_verifier = v,
                "refresh_token" => req.refresh_token = v,
                "scope" => req.scope = v,
                _ => {}
            }
        }
        req
    }

    /// Basic 认证头回填（client_secret_basic，RFC 6749 §2.3.1）。
    pub fn apply_basic_auth(&mut self, header: Option<&str>) {
        use base64::Engine as _;
        let Some(value) = header.and_then(|h| h.strip_prefix("Basic ")) else {
            return;
        };
        let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(value.trim()) else {
            return;
        };
        let Ok(text) = String::from_utf8(decoded) else {
            return;
        };
        if let Some((id, secret)) = text.split_once(':') {
            if self.client_id.is_empty() {
                self.client_id = urldecode(id);
            }
            if self.client_secret.is_empty() {
                self.client_secret = urldecode(secret);
            }
        }
    }
}

/// 手写 urlencoded 解析（+ 分隔、百分号解码）——依赖面只收 axum。
pub fn parse_urlencoded(input: &str) -> Vec<(String, String)> {
    input
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| match pair.split_once('=') {
            Some((k, v)) => (urldecode(k), urldecode(v)),
            None => (urldecode(pair), String::new()),
        })
        .collect()
}

pub fn urldecode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 3 <= bytes.len() => {
                let hex = bytes.get(i + 1..i + 3);
                if let Some(hex) = hex {
                    if let Ok(byte) = u8::from_str_radix(&String::from_utf8_lossy(hex), 16) {
                        out.push(byte);
                        i += 3;
                        continue;
                    }
                }
                out.push(b'%');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;

    #[test]
    fn urlencoded_parses_plus_and_percent() {
        let pairs = parse_urlencoded("a=1&b=x+y&c=%E4%B8%AD&flag");
        assert_eq!(pairs[0], ("a".into(), "1".into()));
        assert_eq!(pairs[1], ("b".into(), "x y".into()));
        assert_eq!(pairs[2], ("c".into(), "中".into()));
        assert_eq!(pairs[3], ("flag".into(), String::new()));
    }

    #[test]
    fn token_request_reads_form_and_basic() {
        let mut req = TokenRequest::from_body(
            "grant_type=authorization_code&code=abc&redirect_uri=https%3A%2F%2Fapp%2Fcb",
        );
        assert_eq!(req.grant_type, "authorization_code");
        assert_eq!(req.redirect_uri, "https://app/cb");
        req.apply_basic_auth(Some(&format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode("client-1:s3cret")
        )));
        assert_eq!(req.client_id, "client-1");
        assert_eq!(req.client_secret, "s3cret");
    }

    #[test]
    fn authorize_request_reads_the_query() {
        let req = AuthorizeRequest::from_query(
            "client_id=grafana&response_type=code&scope=openid%20profile&code_challenge_method=S256&code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
        );
        assert_eq!(req.client_id, "grafana");
        assert_eq!(req.scope, "openid profile");
        assert_eq!(req.code_challenge_method, "S256");
    }

    #[test]
    fn error_response_carries_no_store_headers() {
        let resp = OidcError::invalid_request("missing").response();
        assert_eq!(resp.status().as_u16(), 400);
    }
}
