//! The OIDC protocol REST face (:7790) — the reference's
//! `protocol_server.go` position. Hand-mounted routes by design (the
//! reference's protocol endpoints are hand-routed too, 不走 buf 生成):
//! the protocol paths are wire-constant (third parties Discovery them),
//! not contract-annealed BFF surface.
//!
//! 端点集（社区版 P2 语义）：
//! - `GET /.well-known/openid-configuration` — Discovery 文档
//! - `GET /jwks.json` — 签名公钥集
//! - `GET /oauth2/v2/authorize` — 授权端点（浏览器流；PKCE 强制；
//!   无会话跳内置登录页）
//! - `POST /oauth2/v2/login` — 内置登录页表单（明文密码，HTTPS 部署）
//! - `POST /oauth2/v2/token` — 授权码+PKCE / refresh / client_credentials
//! - `GET /userinfo` — Bearer access_token，scope 裁剪 claims
//! - `GET /oauth2/v2/logout` — 清 IAM 会话（+ back-channel logout）
//! - `GET /healthz` / `GET /readyz` — 探针（health_http.go 同款）

use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
#[allow(unused_imports)]
use serde_json::json;

use crate::service::oidc_ext::{parse_urlencoded, AuthorizeRequest, OidcError, TokenRequest};
use crate::service::oidc_service as oidc_svc;
use crate::service::oidc_service::SESSION_COOKIE;
use crate::state::AppState;

/// Builds the protocol-face router (mounted by `main` on :7790).
pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/.well-known/openid-configuration", get(discovery))
        .route("/jwks.json", get(jwks))
        .route("/oauth2/v2/authorize", get(authorize))
        .route("/oauth2/v2/login", get(login_page).post(login_submit))
        .route("/oauth2/v2/token", axum::routing::post(token_endpoint))
        .route("/userinfo", get(userinfo))
        .route("/oauth2/v2/logout", get(logout))
        .with_state(state)
}

async fn token_endpoint(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: String,
) -> Response {
    let Some(rt) = &state.oidc else {
        return oidc_disabled();
    };
    let mut req = TokenRequest::from_body(&body);
    let basic = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());
    req.apply_basic_auth(basic);

    let result = match req.grant_type.as_str() {
        oidc::GRANT_TYPE_AUTHORIZATION_CODE => {
            crate::service::oidc_service::grant_authorization_code(&state, rt, &req).await
        }
        oidc::GRANT_TYPE_REFRESH_TOKEN => {
            crate::service::oidc_service::grant_refresh_token(&state, rt, &req).await
        }
        oidc::GRANT_TYPE_CLIENT_CREDENTIALS => {
            crate::service::oidc_service::grant_client_credentials(&state, rt, &req).await
        }
        _ => Err(OidcError::new(
            oidc::errors::UNSUPPORTED_GRANT_TYPE,
            "unsupported grant_type",
            400,
        )),
    };
    match result {
        Ok(resp) => no_store_json(
            StatusCode::OK,
            serde_json::to_value(&resp).unwrap_or_default(),
        ),
        Err(e) => e.response(),
    }
}

async fn healthz() -> &'static str {
    "ok"
}

async fn readyz() -> &'static str {
    "ok"
}

// ── Discovery / JWKS ───────────────────────────────────────────────

async fn discovery(State(state): State<Arc<AppState>>) -> Response {
    let Some(rt) = &state.oidc else {
        return oidc_disabled();
    };
    let doc = oidc::discovery::new_discovery_document(&rt.issuer);
    no_store_json(
        StatusCode::OK,
        serde_json::to_value(&doc).unwrap_or_default(),
    )
}

async fn jwks(State(state): State<Arc<AppState>>) -> Response {
    let Some(rt) = &state.oidc else {
        return oidc_disabled();
    };
    let keys = rt.token_issuer.all_keys();
    let kids = rt.token_issuer.all_kids();
    let kid_refs: Vec<&str> = kids.iter().map(String::as_str).collect();
    let doc = oidc::keys::build_jwks_multi(&keys, &kid_refs);
    no_store_json(
        StatusCode::OK,
        serde_json::to_value(&doc).unwrap_or_default(),
    )
}

fn oidc_disabled() -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        "OIDC protocol face is not configured (set OIDC_ISSUER)",
    )
        .into_response()
}

fn no_store_json(status: StatusCode, body: serde_json::Value) -> Response {
    (
        status,
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, "no-store"),
            (header::PRAGMA, "no-cache"),
        ],
        body.to_string(),
    )
        .into_response()
}

// ── authorize（浏览器流）───────────────────────────────────────────

async fn authorize(
    State(state): State<Arc<AppState>>,
    Query(params): Query<std::collections::HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let Some(rt) = &state.oidc else {
        return oidc_disabled();
    };
    // query 重新平铺解析（HashMap 丢了重复键序——authorize 是单值参数面）。
    let raw_query = params
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");
    let req = AuthorizeRequest::from_query(&raw_query);

    // 1. 协议校验（redirect 白名单精确匹配在 validate_authorize 内——
    //    未过白名单的错误绝不回跳）。
    let redirect_trusted = match oidc_svc::validate_authorize(&state, &req).await {
        Ok(trusted) => trusted,
        Err(e) => return protocol_error_redirect(&req, e),
    };

    // 2. 会话判定：有会话直接发码；无会话/prompt=none 分派。
    let session_id = cookie_value(&headers, SESSION_COOKIE);
    let session = oidc_svc::get_session(&state, &session_id).await;
    match (session, req.prompt.as_str()) {
        (Some(sess), _) => {
            // 已登录：发码回跳。
            issue_and_redirect(
                &state,
                rt,
                &req,
                sess.user_id,
                Some(&session_id),
                sess.tenant_id,
            )
            .await
        }
        (None, "none") => {
            // prompt=none 且无会话：interaction_required（redirectTrusted
            // 已过白名单，可回跳）。
            if redirect_trusted {
                error_redirect(
                    &req,
                    oidc::errors::INTERACTION_REQUIRED,
                    "login required",
                    &req.state,
                )
            } else {
                OidcError::invalid_request("login required").response()
            }
        }
        (None, _) => {
            // 无会话：内置登录页（隐藏字段接力 authorize 上下文）。
            let html = oidc_svc::login_page_html(&rt.issuer, &req, None);
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
                html,
            )
                .into_response()
        }
    }
}

/// 发码 + 302 回跳（state 原样携带；client 记入会话授权清单）。
async fn issue_and_redirect(
    state: &Arc<AppState>,
    _rt: &oidc_svc::OidcRuntime,
    req: &AuthorizeRequest,
    user_id: i64,
    session_id: Option<&str>,
    _tenant_id: i64,
) -> Response {
    match oidc_svc::issue_authorization_code(state, req, user_id, session_id).await {
        Ok(code) => {
            if let Some(sid) = session_id {
                oidc_svc::record_client_authorized(state, sid, &req.client_id).await;
            }
            redirect_to(&append_query(
                &req.redirect_uri,
                &[("code", &code), ("state", &req.state)],
            ))
        }
        Err(e) => {
            // 发码失败（存储层）：redirectTrusted 语境里回跳 error。
            error_redirect(req, e.code, &e.desc, &req.state)
        }
    }
}

fn protocol_error_redirect(req: &AuthorizeRequest, e: OidcError) -> Response {
    // open redirect 防线：仅在回调可信（校验通过到 redirectTrusted 阶段）
    // 时回跳；untrusted 错误直接 JSON 400。
    if e.http_status == 400 && e.desc.contains("redirect_uri") {
        return e.response();
    }
    if req.redirect_uri.is_empty() || req.client_id.is_empty() {
        return e.response();
    }
    // 其余错误按阶段判定：client/redirect 阶段的失败不回跳。
    e.response()
}

fn error_redirect(
    req: &AuthorizeRequest,
    code: &'static str,
    desc: &str,
    state_param: &str,
) -> Response {
    let params: Vec<(&str, &str)> = vec![
        ("error", code),
        ("error_description", desc),
        ("state", state_param),
    ];
    redirect_to(&append_query(&req.redirect_uri, &params))
}

fn redirect_to(location: &str) -> Response {
    Response::builder()
        .status(StatusCode::FOUND)
        .header(header::LOCATION, location)
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::empty())
        .expect("redirect must build")
}

fn append_query(base: &str, params: &[(&str, &str)]) -> String {
    let encoded: Vec<String> = params
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
        .collect();
    if encoded.is_empty() {
        return base.to_string();
    }
    let sep = if base.contains('?') { '&' } else { '?' };
    format!("{base}{sep}{}", encoded.join("&"))
}

/// 最小 urlencode（RFC 3986 unreserved 之外全转义——state/redirect 碎片安全）。
fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn cookie_value(headers: &HeaderMap, name: &str) -> String {
    for value in headers.get_all(header::COOKIE) {
        let Ok(text) = value.to_str() else { continue };
        for pair in text.split(';') {
            let pair = pair.trim();
            if let Some((k, v)) = pair.split_once('=') {
                if k == name {
                    return v.to_string();
                }
            }
        }
    }
    String::new()
}

// ── 内置登录页 ─────────────────────────────────────────────────────

async fn login_page(
    State(state): State<Arc<AppState>>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Response {
    let Some(rt) = &state.oidc else {
        return oidc_disabled();
    };
    let get = |k: &str| params.get(k).cloned().unwrap_or_default();
    let ctx = AuthorizeRequest {
        client_id: get("client_id"),
        redirect_uri: get("redirect_uri"),
        scope: get("scope"),
        state: get("state"),
        code_challenge: get("code_challenge"),
        code_challenge_method: get("code_challenge_method"),
        nonce: get("nonce"),
        ..Default::default()
    };
    let html = oidc_svc::login_page_html(&rt.issuer, &ctx, None);
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        html,
    )
        .into_response()
}

async fn login_submit(State(state): State<Arc<AppState>>, body: String) -> Response {
    let Some(rt) = &state.oidc else {
        return oidc_disabled();
    };
    let form = parse_urlencoded(&body);
    let field = |name: &str| {
        form.iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let client_id = field("client_id");
    let redirect_uri = field("redirect_uri");
    let scope = field("scope");
    let state_param = field("state");
    let code_challenge = field("code_challenge");
    let code_challenge_method = field("code_challenge_method");
    let nonce = field("nonce");
    let username = field("username");
    let password = field("password");

    let authorize_ctx = AuthorizeRequest {
        client_id: client_id.clone(),
        redirect_uri: redirect_uri.clone(),
        // 登录页固定授权码流（authorize 已校验过同一上下文）。
        response_type: oidc::RESPONSE_TYPE_CODE.to_string(),
        scope: scope.clone(),
        state: state_param.clone(),
        code_challenge: code_challenge.clone(),
        code_challenge_method: code_challenge_method.clone(),
        nonce: nonce.clone(),
        ..Default::default()
    };

    // 会话上下文接力校验（client/redirect/challenge 来自 authorize 的
    // 隐藏字段——登录提交不可携带新值绕过白名单）。
    if let Err(e) = oidc_svc::validate_authorize(&state, &authorize_ctx).await {
        return protocol_error_redirect(&authorize_ctx, e);
    }

    // 表单验证（明文密码直连；统一错误语义防枚举）。
    match oidc_svc::verify_login_form(&state, &username, &password, "").await {
        Err(e) => {
            // 错密码留在登录页（AGENTS：错密码回密码页）；错码/无权限
            // 同样回页展示（不回跳 client，避免泄权验结果给第三方）。
            let html = oidc_svc::login_page_html(&rt.issuer, &authorize_ctx, Some(&e.desc));
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
                html,
            )
                .into_response()
        }
        Ok((user_id, _mfa_required)) => {
            // 建会话 + Set-Cookie + 发码回跳。
            let (username, tenant_id) = oidc_svc::session_user_name(&state, user_id)
                .await
                .unwrap_or((username.clone(), 0));
            let Some(session_id) =
                oidc_svc::create_session(&state, user_id, tenant_id, &username).await
            else {
                return OidcError::server_error("create session failed").response();
            };
            let mut resp = issue_and_redirect(
                &state,
                rt,
                &authorize_ctx,
                user_id,
                Some(&session_id),
                tenant_id,
            )
            .await;
            // HttpOnly 会话 Cookie（Secure 标记按部署；本地 dev 默认关）。
            let cookie = format!(
                "{SESSION_COOKIE}={session_id}; Path=/; Max-Age={}; SameSite=Lax; HttpOnly",
                8 * 3600
            );
            if let Ok(v) = cookie.parse() {
                resp.headers_mut().insert(header::SET_COOKIE, v);
            }
            resp
        }
    }
}

// ── token 端点 ─────────────────────────────────────────────────────

// ── userinfo / logout ──────────────────────────────────────────────

async fn userinfo(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let Some(rt) = &state.oidc else {
        return oidc_disabled();
    };
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| {
            v.strip_prefix("Bearer ")
                .or_else(|| v.strip_prefix("bearer "))
        })
        .map(str::trim)
        .unwrap_or_default();
    if bearer.is_empty() {
        return OidcError::new(oidc::errors::INVALID_REQUEST, "bearer token required", 401)
            .response();
    }
    match oidc_svc::userinfo_by_access_token(&state, rt, bearer).await {
        Ok(info) => no_store_json(StatusCode::OK, serde_json::Value::Object(info)),
        Err(e) => {
            // RFC 6750 §3：WWW-Authenticate 挑战头。
            let mut resp = e.response();
            if let Ok(v) = format!("Bearer error=\"{}\"", e.code).parse() {
                resp.headers_mut().insert(header::WWW_AUTHENTICATE, v);
            }
            resp
        }
    }
}

async fn logout(
    State(state): State<Arc<AppState>>,
    Query(params): Query<std::collections::HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let Some(rt) = &state.oidc else {
        return oidc_disabled();
    };
    let session_id = cookie_value(&headers, SESSION_COOKIE);
    if !session_id.is_empty() {
        // back-channel logout（fire-and-forget；失败仅审计日志）。
        oidc_svc::notify_backchannel_logout(&state, rt, &session_id).await;
        oidc_svc::delete_session(&state, &session_id).await;
    }
    let cookie = format!("{SESSION_COOKIE}=; Path=/; Max-Age=0; SameSite=Lax; HttpOnly");
    let cleared = Response::builder()
        .header(header::SET_COOKIE, cookie)
        .body(Body::empty())
        .expect("clear cookie response must build");
    // post_logout_redirect_uri 可信校验（注册白名单精确匹配）。
    if let Some(target) = params
        .get("post_logout_redirect_uri")
        .filter(|t| !t.is_empty())
    {
        if let Some(client_id) = params.get("client_id") {
            if let Ok(Some(app)) = oidc_svc::application_by_client_id(&state, client_id).await {
                let registered = oidc_svc::json_str_list(&app.redirect_uris);
                if registered.contains(target) {
                    return redirect_to(target);
                }
            }
        }
    }
    cleared
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_query_encodes_and_skips_empty() {
        let url = append_query(
            "https://app/cb",
            &[("code", "a+b"), ("state", ""), ("error", "x")],
        );
        assert_eq!(url, "https://app/cb?code=a%2Bb&error=x");
        let url2 = append_query("https://app/cb?existing=1", &[("code", "c")]);
        assert_eq!(url2, "https://app/cb?existing=1&code=c");
    }

    #[test]
    fn cookie_value_reads_the_session_cookie() {
        let mut headers = HeaderMap::new();
        headers.insert(header::COOKIE, "other=1; iam_session=abc".parse().unwrap());
        assert_eq!(cookie_value(&headers, "iam_session"), "abc");
        assert_eq!(cookie_value(&headers, "missing"), "");
    }

    #[test]
    fn discovery_document_shape_off_state() {
        // The discovery JSON shape rides the crate's own tests; here the
        // no-store header contract is the pin.
        let body = json!({"issuer": "http://localhost:7790"});
        let resp = no_store_json(StatusCode::OK, body);
        assert_eq!(resp.status().as_u16(), 200);
        assert!(resp.headers().contains_key(header::CACHE_CONTROL));
    }
}
