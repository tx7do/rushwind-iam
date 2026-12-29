//! The audit log services (audit domain) — the BFF audit-write layer's
//! persistence targets: api / login / operation faces (create = the
//! middleware's fire-and-forget writes; list/get = the console audit
//! pages). Data-access / permission / policy-evaluation faces stay on
//! the generated stubs until their producers land (Phase 3 尾批).

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::{sys_api_audit_logs, sys_login_audit_logs, sys_operation_audit_logs};
use store::paging::fetch_paged;

use audit_v1::login_audit_log::ActionType;
use proto::proto::audit::service::v1 as audit_v1;

// ── ApiAuditLog ─────────────────────────────────────────────────────

fn api_audit_proto(r: sys_api_audit_logs::Model) -> audit_v1::ApiAuditLog {
    audit_v1::ApiAuditLog {
        id: Some(r.id),
        tenant_id: r.tenant_id,
        user_id: r.user_id,
        username: r.username,
        ip_address: r.ip_address,
        http_method: r.http_method,
        path: r.path,
        request_uri: r.request_uri,
        api_module: r.api_module,
        api_operation: r.api_operation,
        request_id: r.request_id,
        latency_ms: r.latency_ms.map(|v| v.max(0) as u32),
        success: r.success,
        status_code: r.status_code.map(|v| v.max(0) as u32),
        reason: r.reason,
        ..Default::default()
    }
}

fn api_audit_active(d: audit_v1::ApiAuditLog) -> sys_api_audit_logs::ActiveModel {
    sys_api_audit_logs::ActiveModel {
        tenant_id: Set(d.tenant_id.or(Some(0))),
        user_id: Set(d.user_id),
        username: Set(d.username),
        ip_address: Set(d.ip_address),
        http_method: Set(d.http_method),
        path: Set(d.path),
        request_uri: Set(d.request_uri),
        api_module: Set(d.api_module),
        api_operation: Set(d.api_operation),
        request_id: Set(d.request_id),
        trace_id: Set(d.trace_id),
        span_id: Set(d.span_id),
        latency_ms: Set(d.latency_ms.map(|v| v as i64)),
        success: Set(d.success),
        status_code: Set(d.status_code.map(|v| v as i64)),
        reason: Set(d.reason),
        ..Default::default()
    }
}

pub struct ApiAuditLogService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl audit_v1::api_audit_log_service_server::ApiAuditLogService for ApiAuditLogService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<audit_v1::ListApiAuditLogResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_api_audit_logs::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(audit_v1::ListApiAuditLogResponse {
            items: rows.into_iter().map(api_audit_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<audit_v1::GetApiAuditLogRequest>,
    ) -> Result<Response<audit_v1::ApiAuditLog>, Status> {
        let req = request.into_inner();
        let Some(audit_v1::get_api_audit_log_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        let row = sys_api_audit_logs::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("api audit log"))?;
        Ok(Response::new(api_audit_proto(row)))
    }

    async fn create(
        &self,
        request: Request<audit_v1::CreateApiAuditLogRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = api_audit_active(data);
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

// ── LoginAuditLog ───────────────────────────────────────────────────

/// varchar 列 ↔ proto 枚举（LOGIN_SUCCESS/LOGIN_FAILURE 拼写按生成枚举）。
/// proto 枚举拼写表驱动（try_from_name 未生成——手工映射）。
const LOGIN_STATUS_SPELLINGS: [(i32, &str); 5] = [
    (0, "UNSPECIFIED"),
    (1, "SUCCESS"),
    (2, "FAILED"),
    (3, "PARTIAL"),
    (4, "LOCKED"),
];

fn login_status_to_str(v: i32) -> &'static str {
    LOGIN_STATUS_SPELLINGS
        .iter()
        .find(|(n, _)| *n == v)
        .map(|(_, s)| *s)
        .unwrap_or("SUCCESS")
}

fn login_status_from_str(s: &str) -> i32 {
    LOGIN_STATUS_SPELLINGS
        .iter()
        .find(|(_, name)| *name == s)
        .map(|(n, _)| *n)
        .unwrap_or(1)
}

const LOGIN_ACTION_SPELLINGS: [(i32, &str); 8] = [
    (0, "UNSPECIFIED"),
    (1, "Login"),
    (2, "Logout"),
    (3, "SessionExpired"),
    (4, "KickedOut"),
    (5, "PasswordReset"),
    (6, "Register"),
    (7, "Close"),
];

fn login_action_to_str(v: i32) -> &'static str {
    LOGIN_ACTION_SPELLINGS
        .iter()
        .find(|(n, _)| *n == v)
        .map(|(_, s)| *s)
        .unwrap_or("Login")
}

/// 操作审计 action 枚举（1=Create 2=Update 3=Delete 0=Other）。
const OPERATION_ACTION_SPELLINGS: [(i32, &str); 4] =
    [(0, "OTHER"), (1, "CREATE"), (2, "UPDATE"), (3, "DELETE")];

fn operation_action_to_str(v: i32) -> &'static str {
    OPERATION_ACTION_SPELLINGS
        .iter()
        .find(|(n, _)| *n == v)
        .map(|(_, s)| *s)
        .unwrap_or("OTHER")
}

fn operation_action_from_str(s: &str) -> i32 {
    OPERATION_ACTION_SPELLINGS
        .iter()
        .find(|(_, name)| *name == s)
        .map(|(n, _)| *n)
        .unwrap_or(0)
}

fn login_audit_proto(r: sys_login_audit_logs::Model) -> audit_v1::LoginAuditLog {
    audit_v1::LoginAuditLog {
        id: Some(r.id),
        tenant_id: r.tenant_id,
        user_id: r.user_id,
        username: r.username,
        ip_address: r.ip_address,
        status: r.status.as_deref().map(login_status_from_str),
        failure_reason: r.failure_reason,
        request_id: r.request_id,
        ..Default::default()
    }
}

fn login_audit_active(d: audit_v1::LoginAuditLog) -> sys_login_audit_logs::ActiveModel {
    sys_login_audit_logs::ActiveModel {
        tenant_id: Set(d.tenant_id.or(Some(0))),
        user_id: Set(d.user_id),
        username: Set(d.username),
        ip_address: Set(d.ip_address),
        action_type: Set(d.action_type.map(login_action_to_str).map(str::to_string)),
        status: Set(d.status.map(login_status_to_str).map(str::to_string)),
        failure_reason: Set(d.failure_reason),
        request_id: Set(d.request_id),
        ..Default::default()
    }
}

pub struct LoginAuditLogService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl audit_v1::login_audit_log_service_server::LoginAuditLogService for LoginAuditLogService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<audit_v1::ListLoginAuditLogResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_login_audit_logs::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(audit_v1::ListLoginAuditLogResponse {
            items: rows.into_iter().map(login_audit_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<audit_v1::GetLoginAuditLogRequest>,
    ) -> Result<Response<audit_v1::LoginAuditLog>, Status> {
        let req = request.into_inner();
        let Some(audit_v1::get_login_audit_log_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        let row = sys_login_audit_logs::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("login audit log"))?;
        Ok(Response::new(login_audit_proto(row)))
    }

    async fn create(
        &self,
        request: Request<audit_v1::CreateLoginAuditLogRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = login_audit_active(data);
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

// ── OperationAuditLog ───────────────────────────────────────────────

fn operation_audit_proto(r: sys_operation_audit_logs::Model) -> audit_v1::OperationAuditLog {
    audit_v1::OperationAuditLog {
        id: Some(r.id),
        tenant_id: r.tenant_id,
        user_id: r.user_id,
        username: r.username,
        resource_type: r.resource_type,
        action: r.action.as_deref().map(operation_action_from_str),
        request_id: r.request_id,
        success: r.success,
        ip_address: r.ip_address,
        ..Default::default()
    }
}

fn operation_audit_active(d: audit_v1::OperationAuditLog) -> sys_operation_audit_logs::ActiveModel {
    sys_operation_audit_logs::ActiveModel {
        tenant_id: Set(d.tenant_id.or(Some(0))),
        user_id: Set(d.user_id),
        username: Set(d.username),
        resource_type: Set(d.resource_type),
        action: Set(d.action.map(operation_action_to_str).map(str::to_string)),
        request_id: Set(d.request_id),
        success: Set(d.success),
        ip_address: Set(d.ip_address),
        ..Default::default()
    }
}

pub struct OperationAuditLogService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl audit_v1::operation_audit_log_service_server::OperationAuditLogService
    for OperationAuditLogService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<audit_v1::ListOperationAuditLogResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_operation_audit_logs::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(audit_v1::ListOperationAuditLogResponse {
            items: rows.into_iter().map(operation_audit_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<audit_v1::GetOperationAuditLogRequest>,
    ) -> Result<Response<audit_v1::OperationAuditLog>, Status> {
        let req = request.into_inner();
        let Some(audit_v1::get_operation_audit_log_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        let row = sys_operation_audit_logs::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("operation audit log"))?;
        Ok(Response::new(operation_audit_proto(row)))
    }

    async fn create(
        &self,
        request: Request<audit_v1::CreateOperationAuditLogRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = operation_audit_active(data);
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

// ActionType 常量位（login face 用）。
#[allow(dead_code)]
const LOGIN_ACTION: i32 = ActionType::Login as i32;
