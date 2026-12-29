//! The audit-write layer — the post-handler persistence the reference's
//! logging middleware carries:
//!
//! * **api log** — every finished request (path/method/status/latency/
//!   operator/ip/request-id) into `sys_api_audit_logs`;
//! * **operation log** — the mutating methods only (POST/PUT/DELETE,
//!   login/captcha exempt) into `sys_operation_audit_logs`.
//!
//! Writes ride the core audit RPCs (fire-and-forget: audit failures
//! never fail the request), best-effort concurrent — the response
//! passes through untouched.

use auditv1::api_audit_log_service_client::ApiAuditLogServiceClient;
use auditv1::login_audit_log_service_client::LoginAuditLogServiceClient;
use auditv1::operation_audit_log_service_client::OperationAuditLogServiceClient;
use proto::proto::audit::service::v1 as auditv1;
use std::sync::Arc;

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

use crate::state::AppState;
use crate::token::UserTokenPayload;

const STATUS_OK: i32 = 1;
const STATUS_FAILED: i32 = 2;

/// The audit layer entry — mounts outermost so it sees final statuses.
pub async fn layer(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().to_string();
    let path = req.uri().path().to_string();
    let query = req.uri().query().map(|q| q.to_string()).unwrap_or_default();
    let query2 = query.clone();
    let headers = req.headers().clone();
    // 操作者归因：外层读扩展时内层鉴权门尚未注入 claims——直接从
    // Authorization 头不验签解析完整 payload（审计归因用途；验签已由
    // 内层门执行）。
    let bearer = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| {
            v.strip_prefix("Bearer ")
                .or_else(|| v.strip_prefix("bearer "))
        })
        .map(str::trim)
        .unwrap_or_default()
        .to_string();
    let started = std::time::Instant::now();

    let response = next.run(req).await;

    // 操作者归因（不验签解析 payload 段——审计用途）。
    let operator = bearer
        .split('.')
        .nth(1)
        .and_then(|seg| {
            use base64::Engine as _;
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(seg)
                .ok()
        })
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| v.as_object().cloned())
        .and_then(|claims| UserTokenPayload::from_claims(&claims));

    // Fire-and-forget: never block or fail the response on audit writes.
    let status = response.status().as_u16().to_string();
    let latency_ms = started.elapsed().as_millis() as i64;
    let success = response.status().is_success();
    let operator: Option<&UserTokenPayload> = operator.as_ref();
    let state2 = Arc::clone(&state);
    let method2 = method.clone();
    let path2 = path.clone();
    let operator_owned = operator.cloned();
    tokio::spawn(async move {
        let operator = operator_owned.as_ref();
        let ip = headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .map(|v| v.split(',').next().unwrap_or("").trim().to_string())
            .filter(|v| !v.is_empty())
            .or_else(|| {
                headers
                    .get("x-real-ip")
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_owned)
            })
            .unwrap_or_default();
        // 缺头时生成（唯一约束 uidx_..._tenant_request_id 兜底防重）。
        let request_id = headers
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| uuid::Uuid::now_v7().to_string());

        // The api log — every request.
        let api_log = proto::proto::audit::service::v1::ApiAuditLog {
            tenant_id: operator.as_ref().map(|o| o.tenant_id),
            user_id: operator.as_ref().map(|o| o.user_id),
            username: operator.as_ref().map(|o| o.username.clone()),
            ip_address: Some(ip.clone()),
            http_method: Some(method2.clone()),
            path: Some(path2.clone()),
            request_uri: if query2.is_empty() {
                Some(path2.clone())
            } else {
                Some(format!("{path2}?{query2}"))
            },
            api_module: Some(module_of(&path2)),
            request_id: Some(request_id.clone()),
            latency_ms: Some(latency_ms as u32),
            success: Some(success),
            status_code: Some(status.parse::<u32>().unwrap_or(500)),
            ..Default::default()
        };
        let mut core = ApiAuditLogServiceClient::new(state2.core_channel.clone());
        let _ = core
            .create(tonic::Request::new(
                proto::proto::audit::service::v1::CreateApiAuditLogRequest {
                    data: Some(api_log),
                },
            ))
            .await;

        // The operation log — mutating methods only, session-only ops
        // exempt (login/captcha/refresh carry no operator yet).
        let is_mutating = matches!(method2.as_str(), "POST" | "PUT" | "DELETE" | "PATCH");
        let is_exempt = path2.contains("/login")
            || path2.contains("/captcha")
            || path2.contains("/refresh-token")
            || path2.contains("/logout");
        if is_mutating && !is_exempt {
            if let Some(op) = operator {
                let op_log = proto::proto::audit::service::v1::OperationAuditLog {
                    tenant_id: Some(op.tenant_id),
                    user_id: Some(op.user_id),
                    username: Some(op.username.clone()),
                    resource_type: Some(resource_of(&path2)),
                    action: Some(action_of(&method2)),
                    request_id: Some(request_id),
                    success: Some(success),
                    ip_address: Some(ip),
                    ..Default::default()
                };
                let mut core = OperationAuditLogServiceClient::new(state2.core_channel.clone());
                let _ = core
                    .create(tonic::Request::new(
                        proto::proto::audit::service::v1::CreateOperationAuditLogRequest {
                            data: Some(op_log),
                        },
                    ))
                    .await;
            }
        }
    });

    response
}

/// The login-attempt audit (called from the auth service after each
/// login verdict — success or failure alike). The `login_method` column
/// stays unset: the reference's audit middleware never fills it (the
/// LoginMethod enum has no refresh-grant member, and a GrantType
/// ordinal is not a LoginMethod value).
pub struct LoginAudit<'a> {
    pub username: &'a str,
    pub user_id: i64,
    pub tenant_id: i64,
    pub success: bool,
    pub failure_reason: &'a str,
    pub ip: &'a str,
    pub request_id: &'a str,
}

pub async fn write_login_audit(state: &AppState, a: LoginAudit<'_>) {
    let log = proto::proto::audit::service::v1::LoginAuditLog {
        tenant_id: Some(a.tenant_id),
        user_id: Some(a.user_id),
        username: Some(a.username.to_string()),
        ip_address: Some(a.ip.to_string()),
        action_type: Some(
            proto::proto::audit::service::v1::login_audit_log::ActionType::Login as i32,
        ),
        status: Some(if a.success { STATUS_OK } else { STATUS_FAILED }),
        failure_reason: if a.success {
            None
        } else {
            Some(a.failure_reason.to_string())
        },
        request_id: Some(a.request_id.to_string()),
        ..Default::default()
    };
    let mut core = LoginAuditLogServiceClient::new(state.core_channel.clone());
    let _ = core
        .create(tonic::Request::new(
            proto::proto::audit::service::v1::CreateLoginAuditLogRequest { data: Some(log) },
        ))
        .await;
}

fn module_of(path: &str) -> String {
    // /admin/v1/<module>/... → the module segment
    path.split('/')
        .filter(|s| !s.is_empty())
        .nth(2)
        .unwrap_or("admin")
        .to_string()
}

fn resource_of(path: &str) -> String {
    module_of(path)
}

fn action_of(method: &str) -> i32 {
    match method {
        "POST" => 1,
        "PUT" | "PATCH" => 2,
        "DELETE" => 3,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_extracts_the_third_segment() {
        assert_eq!(module_of("/admin/v1/users/42"), "users");
        assert_eq!(module_of("/admin/v1/file/upload"), "file");
        assert_eq!(module_of("/admin/v1/login"), "login");
        // short shapes fall back to the admin label
        assert_eq!(module_of("/admin"), "admin");
        assert_eq!(module_of(""), "admin");
    }

    #[test]
    fn action_maps_write_methods() {
        assert_eq!(action_of("POST"), 1);
        assert_eq!(action_of("PUT"), 2);
        assert_eq!(action_of("PATCH"), 2);
        assert_eq!(action_of("DELETE"), 3);
        assert_eq!(action_of("GET"), 0);
    }
}
