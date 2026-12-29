//! The remaining audit faces — data-access / permission
//! (audit package) and policy-evaluation (permission package). Same
//! shape as the first trio (list/get/create); the create faces are the
//! producers' targets (audit middleware batches, permission mutations,
//! RBAC policy evaluations), list/get the console audit pages.

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::{
    sys_data_access_audit_logs, sys_permission_audit_logs, sys_policy_evaluation_logs,
};
use store::paging::fetch_paged;

use proto::proto::audit::service::v1 as audit_v1;
use proto::proto::permission::service::v1 as permission_v1;

// ── DataAccessAuditLog（audit 包）───────────────────────────────────

/// varchar access_type ↔ proto 枚举（SELECT/INSERT/UPDATE/DELETE…）。
fn access_type_from_str(s: &str) -> i32 {
    match s {
        "INSERT" => 2,
        "UPDATE" => 3,
        "DELETE" => 4,
        "VIEW" => 5,
        "BULK_READ" => 6,
        "EXPORT" => 7,
        _ => 1, // SELECT
    }
}

fn data_access_proto(r: sys_data_access_audit_logs::Model) -> audit_v1::DataAccessAuditLog {
    audit_v1::DataAccessAuditLog {
        id: Some(r.id),
        tenant_id: r.tenant_id,
        user_id: r.user_id,
        username: r.username,
        ip_address: r.ip_address,
        request_id: r.request_id,
        data_source: r.data_source,
        table_name: r.table_name,
        data_id: r.data_id,
        access_type: r.access_type.as_deref().map(access_type_from_str),
        latency_ms: r.latency_ms.map(|v| v.max(0) as u32),
        ..Default::default()
    }
}

pub struct DataAccessAuditLogService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl audit_v1::data_access_audit_log_service_server::DataAccessAuditLogService
    for DataAccessAuditLogService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<audit_v1::ListDataAccessAuditLogResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_data_access_audit_logs::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(audit_v1::ListDataAccessAuditLogResponse {
            items: rows.into_iter().map(data_access_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<audit_v1::GetDataAccessAuditLogRequest>,
    ) -> Result<Response<audit_v1::DataAccessAuditLog>, Status> {
        let req = request.into_inner();
        let Some(audit_v1::get_data_access_audit_log_request::QueryBy::Id(id)) = req.query_by
        else {
            return Err(bad("query_by required"));
        };
        let row = sys_data_access_audit_logs::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("data access audit log"))?;
        Ok(Response::new(data_access_proto(row)))
    }

    async fn create(
        &self,
        request: Request<audit_v1::CreateDataAccessAuditLogRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(d) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_data_access_audit_logs::ActiveModel {
            tenant_id: Set(d.tenant_id.or(Some(0))),
            user_id: Set(d.user_id),
            username: Set(d.username),
            ip_address: Set(d.ip_address),
            request_id: Set(d.request_id),
            data_source: Set(d.data_source),
            table_name: Set(d.table_name),
            data_id: Set(d.data_id),
            access_type: Set(d.access_type.map(|v| {
                match audit_v1::data_access_audit_log::AccessType::try_from(v) {
                    Ok(t) => t.as_str_name().to_string(),
                    Err(_) => "SELECT".to_string(),
                }
            })),
            latency_ms: Set(d.latency_ms.map(|v| v as i64)),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

// ── PermissionAuditLog（audit 包；防篡改链字段 log_hash/signature 由
//    生产者填充，本 face 透传）───────────────────────────────────────

fn permission_audit_proto(r: sys_permission_audit_logs::Model) -> audit_v1::PermissionAuditLog {
    audit_v1::PermissionAuditLog {
        id: Some(r.id),
        tenant_id: r.tenant_id,
        operator_id: r.operator_id,
        target_type: r.target_type,
        target_id: r.target_id,
        action: r.action.as_deref().map(|a| match a {
            "CREATE" => 1,
            "UPDATE" => 2,
            "DELETE" => 3,
            _ => 0,
        }),
        ip_address: Some(r.ip_address),
        request_id: Some(r.request_id),
        reason: Some(r.reason),
        ..Default::default()
    }
}

pub struct PermissionAuditLogService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl audit_v1::permission_audit_log_service_server::PermissionAuditLogService
    for PermissionAuditLogService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<audit_v1::ListPermissionAuditLogResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_permission_audit_logs::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(audit_v1::ListPermissionAuditLogResponse {
            items: rows.into_iter().map(permission_audit_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<audit_v1::GetPermissionAuditLogRequest>,
    ) -> Result<Response<audit_v1::PermissionAuditLog>, Status> {
        let req = request.into_inner();
        let Some(audit_v1::get_permission_audit_log_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        let row = sys_permission_audit_logs::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("permission audit log"))?;
        Ok(Response::new(permission_audit_proto(row)))
    }

    async fn create(
        &self,
        request: Request<audit_v1::CreatePermissionAuditLogRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(d) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_permission_audit_logs::ActiveModel {
            tenant_id: Set(d.tenant_id.or(Some(0))),
            operator_id: Set(d.operator_id),
            target_type: Set(d.target_type),
            target_id: Set(d.target_id),
            action: Set(d.action.map(|v| match v {
                1 => "CREATE".to_string(),
                2 => "UPDATE".to_string(),
                3 => "DELETE".to_string(),
                _ => "OTHER".to_string(),
            })),
            ip_address: Set(d.ip_address.clone().unwrap_or_default()),
            request_id: Set(d.request_id.clone().unwrap_or_default()),
            reason: Set(d.reason.clone().unwrap_or_default()),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

// ── PolicyEvaluationLog（permission 包；RBAC 评估落账）──────────────

fn policy_eval_proto(r: sys_policy_evaluation_logs::Model) -> permission_v1::PolicyEvaluationLog {
    permission_v1::PolicyEvaluationLog {
        id: Some(r.id),
        tenant_id: r.tenant_id,
        user_id: Some(r.user_id),
        membership_id: Some(r.membership_id),
        permission_id: Some(r.permission_id),
        policy_id: r.policy_id,
        request_path: r.request_path,
        request_method: r.request_method,
        result: Some(r.result),
        effect_details: r.effect_details,
        ip_address: r.ip_address,
        trace_id: r.trace_id,
        ..Default::default()
    }
}

pub struct PolicyEvaluationLogService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl permission_v1::policy_evaluation_log_service_server::PolicyEvaluationLogService
    for PolicyEvaluationLogService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<permission_v1::ListPolicyEvaluationLogResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_policy_evaluation_logs::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(
            permission_v1::ListPolicyEvaluationLogResponse {
                items: rows.into_iter().map(policy_eval_proto).collect(),
                total: total as i64,
            },
        ))
    }

    async fn get(
        &self,
        request: Request<permission_v1::GetPolicyEvaluationLogRequest>,
    ) -> Result<Response<permission_v1::PolicyEvaluationLog>, Status> {
        let req = request.into_inner();
        let Some(permission_v1::get_policy_evaluation_log_request::QueryBy::Id(id)) = req.query_by
        else {
            return Err(bad("query_by required"));
        };
        let row = sys_policy_evaluation_logs::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("policy evaluation log"))?;
        Ok(Response::new(policy_eval_proto(row)))
    }

    async fn create(
        &self,
        request: Request<permission_v1::CreatePolicyEvaluationLogRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(d) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_policy_evaluation_logs::ActiveModel {
            tenant_id: Set(d.tenant_id.or(Some(0))),
            user_id: Set(d.user_id.unwrap_or(0)),
            membership_id: Set(d.membership_id.unwrap_or(0)),
            permission_id: Set(d.permission_id.unwrap_or(0)),
            policy_id: Set(d.policy_id),
            request_path: Set(d.request_path),
            request_method: Set(d.request_method),
            result: Set(d.result.unwrap_or(false)),
            effect_details: Set(d.effect_details),
            ip_address: Set(d.ip_address),
            trace_id: Set(d.trace_id),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}
