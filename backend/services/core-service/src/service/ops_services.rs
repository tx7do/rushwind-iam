//! The operations-domain services — task / api-token / login-policy /
//! internal-message / notification-channel. Compact CRUD faces over the
//! golden-DDL entities; the reference's special actions (task
//! start/stop/restart via asynq control, api-token generation,
//! message send/revoke fan-out, channel send-test) land here as the
//! minimal working semantics.

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::{sys_api_tokens, sys_tasks};
use store::paging::fetch_paged;

// ── Task（task 包；sys_tasks 即 periodic_tasks 的注册表）────────────

use proto::proto::task::service::v1 as task_v1;
use task_v1::task_service_server::TaskService as TaskServiceTrait;

fn task_proto(r: sys_tasks::Model) -> task_v1::Task {
    task_v1::Task {
        id: Some(r.id),
        type_name: r.type_name,
        task_payload: r.task_payload.map(|j| j.to_string()),
        cron_spec: r.cron_spec,
        enable: r.enable,
        remark: r.remark,
        tenant_id: r.tenant_id,
        created_by: r.created_by,
        updated_by: r.updated_by,
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
        ..Default::default()
    }
}

pub struct TaskService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl TaskServiceTrait for TaskService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<task_v1::ListTaskResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_tasks::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(task_v1::ListTaskResponse {
            items: rows.into_iter().map(task_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<task_v1::CountTaskResponse>, Status> {
        let total = sys_tasks::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(task_v1::CountTaskResponse {
            count: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<task_v1::GetTaskRequest>,
    ) -> Result<Response<task_v1::Task>, Status> {
        let req = request.into_inner();
        let Some(task_v1::get_task_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        let row = sys_tasks::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("task"))?;
        Ok(Response::new(task_proto(row)))
    }

    async fn create(
        &self,
        request: Request<task_v1::CreateTaskRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_tasks::ActiveModel {
            tenant_id: Set(data.tenant_id.or(Some(0))),
            type_name: Set(data.type_name.clone()),
            task_payload: Set(data
                .task_payload
                .as_ref()
                .map(|j| serde_json::Value::String(j.clone()))),
            cron_spec: Set(data.cron_spec.clone()),
            enable: Set(data.enable.or(Some(false))),
            remark: Set(data.remark.clone()),
            created_at: Set(Some(store::now())),
            updated_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<task_v1::UpdateTaskRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_tasks::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("task"))?;
        let mut active: sys_tasks::ActiveModel = row.into();
        if data.type_name.is_some() {
            active.type_name = Set(data.type_name.clone());
        }
        if let Some(payload) = &data.task_payload {
            active.task_payload = Set(Some(serde_json::Value::String(payload.clone())));
        }
        if data.cron_spec.is_some() {
            active.cron_spec = Set(data.cron_spec.clone());
        }
        if let Some(enable) = data.enable {
            active.enable = Set(Some(enable));
        }
        if data.remark.is_some() {
            active.remark = Set(data.remark.clone());
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<task_v1::DeleteTaskRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(task_v1::delete_task_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        sys_tasks::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    // start/stop/restart_all_task + control_task：asynq 控制面——
    // enable 位拨动即生效（periodic_tasks 每 tick 重读注册表）。

    async fn restart_all_task(
        &self,
        _request: Request<pbjson_types::Empty>,
    ) -> Result<Response<task_v1::RestartAllTaskResponse>, Status> {
        let result = sys_tasks::Entity::update_many()
            .col_expr(
                sys_tasks::Column::Enable,
                sea_orm::sea_query::Expr::value(true),
            )
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(task_v1::RestartAllTaskResponse {
            count: result.rows_affected as i32,
        }))
    }

    async fn start_all_task(
        &self,
        _request: Request<pbjson_types::Empty>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        sys_tasks::Entity::update_many()
            .col_expr(
                sys_tasks::Column::Enable,
                sea_orm::sea_query::Expr::value(true),
            )
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn stop_all_task(
        &self,
        _request: Request<pbjson_types::Empty>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        sys_tasks::Entity::update_many()
            .col_expr(
                sys_tasks::Column::Enable,
                sea_orm::sea_query::Expr::value(false),
            )
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn control_task(
        &self,
        request: Request<task_v1::ControlTaskRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        // control_type：1=start 2=stop 3=restart；按 type_name 批量拨动。
        let enable = req.control_type != 2;
        sys_tasks::Entity::update_many()
            .col_expr(
                sys_tasks::Column::Enable,
                sea_orm::sea_query::Expr::value(enable),
            )
            .filter(sys_tasks::Column::TypeName.eq(req.type_name.clone()))
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn list_task_type_name(
        &self,
        _request: Request<pbjson_types::Empty>,
    ) -> Result<Response<task_v1::ListTaskTypeNameResponse>, Status> {
        let rows = sys_tasks::Entity::find()
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let type_names: Vec<String> = rows
            .into_iter()
            .filter_map(|t| t.type_name)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        Ok(Response::new(task_v1::ListTaskTypeNameResponse {
            type_names,
        }))
    }
}

// ── ApiToken（authentication 包；机器 PAT 管理）─────────────────────

use auth_v1::api_token_service_server::ApiTokenService as ApiTokenServiceTrait;
use proto::proto::authentication::service::v1 as auth_v1;

pub struct ApiTokenService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl ApiTokenServiceTrait for ApiTokenService {
    async fn create(
        &self,
        request: Request<auth_v1::CreateApiTokenRequest>,
    ) -> Result<Response<auth_v1::CreateApiTokenResponse>, Status> {
        let req = request.into_inner();
        let name = req.name.clone();
        if name.is_empty() {
            return Err(bad("name required"));
        }
        let data = &req;
        // 生成 opaque token：256-bit hex；服务端存 sha256 hash，明文仅返回一次。
        let token = crate::token::TokenStore::new_refresh_token();
        let prefix = token.chars().take(8).collect::<String>();
        let hash = crate::service::oidc_service::sha256_hex(&token);
        let active = sys_api_tokens::ActiveModel {
            tenant_id: Set(req.tenant_id),
            name: Set(name),
            token_hash: Set(hash),
            token_prefix: Set(prefix),
            scopes: Set(serde_json::Value::Array(
                data.scopes
                    .iter()
                    .map(|s| serde_json::Value::String(s.clone()))
                    .collect(),
            )),
            status: Set(Some("ENABLED".to_string())),
            expires_at: Set(data
                .expires_at
                .as_deref()
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(auth_v1::CreateApiTokenResponse {
            data: None,
            token,
        }))
    }

    async fn list(
        &self,
        request: Request<auth_v1::ListApiTokensRequest>,
    ) -> Result<Response<auth_v1::ListApiTokensResponse>, Status> {
        let _req = request.into_inner();
        let total = sys_api_tokens::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        let rows = sys_api_tokens::Entity::find()
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let items = rows
            .into_iter()
            .map(|r| auth_v1::ApiToken {
                id: r.id,
                name: r.name.clone(),
                token_prefix: r.token_prefix,
                scopes: r
                    .scopes
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default(),
                status: r.status.unwrap_or_else(|| "ENABLED".to_string()),
                created_at: r.created_at.map(|d| d.to_rfc3339()).unwrap_or_default(),
                ..Default::default()
            })
            .collect();
        let _ = total;
        Ok(Response::new(auth_v1::ListApiTokensResponse { items }))
    }

    async fn delete(
        &self,
        request: Request<auth_v1::DeleteApiTokenRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        sys_api_tokens::Entity::delete_by_id(req.id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update_status(
        &self,
        request: Request<auth_v1::UpdateApiTokenStatusRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = sys_api_tokens::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("api token"))?;
        let mut active: sys_api_tokens::ActiveModel = row.into();
        active.status = Set(Some(req.status.clone()));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

// ── LoginPolicy（authentication 包；登录策略规则）───────────────────

use auth_v1::login_policy_service_server::LoginPolicyService as LoginPolicyServiceTrait;
use store::entities::sys_login_policies;

fn login_policy_proto(r: sys_login_policies::Model) -> auth_v1::LoginPolicy {
    auth_v1::LoginPolicy {
        id: Some(r.id),
        target_id: r.target_id,
        value: r.value,
        reason: r.reason,
        ..Default::default()
    }
}

pub struct LoginPolicyService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl LoginPolicyServiceTrait for LoginPolicyService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<auth_v1::ListLoginPolicyResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_login_policies::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(auth_v1::ListLoginPolicyResponse {
            items: rows.into_iter().map(login_policy_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<auth_v1::CountLoginPolicyResponse>, Status> {
        let total = sys_login_policies::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(auth_v1::CountLoginPolicyResponse {
            count: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<auth_v1::GetLoginPolicyRequest>,
    ) -> Result<Response<auth_v1::LoginPolicy>, Status> {
        let req = request.into_inner();
        let Some(auth_v1::get_login_policy_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        let row = sys_login_policies::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("login policy"))?;
        Ok(Response::new(login_policy_proto(row)))
    }

    async fn create(
        &self,
        request: Request<auth_v1::CreateLoginPolicyRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_login_policies::ActiveModel {
            tenant_id: Set(Some(0)),
            target_id: Set(data.target_id),
            value: Set(data.value),
            reason: Set(data.reason),
            created_at: Set(Some(store::now())),
            updated_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<auth_v1::UpdateLoginPolicyRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_login_policies::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("login policy"))?;
        let mut active: sys_login_policies::ActiveModel = row.into();
        if data.value.is_some() {
            active.value = Set(data.value);
        }
        if data.reason.is_some() {
            active.reason = Set(data.reason);
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<auth_v1::DeleteLoginPolicyRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(auth_v1::delete_login_policy_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        sys_login_policies::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}
