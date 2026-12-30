//! The permission-package domain services — permission policy (engine
//! definition CRUD), relation tuples (the Zanzibar-style graph with
//! check/bulk/export/expansion), privilege elevation (the JIT approval
//! state machine with temporary role bindings) and dynamic groups (the
//! rule-driven membership reconcile) — mirroring the reference's
//! service implementations method by method.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::service::context::operator_of;
use crate::service::dynamic_group_rule::{parse_rule, EvalUser};
use crate::state::{db_status, not_found, ts_to_proto, AppState};
use store::entities::{
    sys_dynamic_groups, sys_permission_policies, sys_privilege_elevations, sys_relation_tuples,
    sys_user_org_units, sys_user_positions, sys_user_roles, sys_users,
};
use store::paging::fetch_paged;

use perm_v1::dynamic_group::Status as DynGroupStatus;
use perm_v1::get_dynamic_group_request::QueryBy as DynGroupQueryBy;
use perm_v1::permission_policy::PolicyEngine;
use perm_v1::privilege_elevation::Status as ElevationStatus;
use proto::proto::permission::service::v1 as perm_v1;

// ── 状态/枚举 ↔ varchar 映射 ─────────────────────────────────────────

fn dyn_group_status_to_str(v: i32) -> &'static str {
    DynGroupStatus::try_from(v)
        .map(|s| s.as_str_name())
        .unwrap_or("ENABLED")
}

fn dyn_group_status_from_str(s: &str) -> i32 {
    match s {
        "DISABLED" => DynGroupStatus::Disabled as i32,
        _ => DynGroupStatus::Enabled as i32,
    }
}

fn engine_to_str(v: i32) -> &'static str {
    PolicyEngine::try_from(v)
        .map(|s| s.as_str_name())
        .unwrap_or("POLICY_ENGINE_UNSPECIFIED")
}

fn engine_from_str(s: &str) -> i32 {
    match s {
        "CASBIN" => PolicyEngine::Casbin as i32,
        "CEL" => PolicyEngine::Cel as i32,
        "SQL" => PolicyEngine::Sql as i32,
        "OPA" => PolicyEngine::Opa as i32,
        _ => PolicyEngine::Unspecified as i32,
    }
}

fn elevation_status_from_str(s: &str) -> i32 {
    match s {
        "PENDING" => ElevationStatus::Pending as i32,
        "APPROVED" => ElevationStatus::Approved as i32,
        "REJECTED" => ElevationStatus::Rejected as i32,
        "REVOKED" => ElevationStatus::Revoked as i32,
        "EXPIRED" => ElevationStatus::Expired as i32,
        _ => ElevationStatus::Unspecified as i32,
    }
}

// ── proto 组装 ──────────────────────────────────────────────────────

fn policy_proto(r: sys_permission_policies::Model) -> perm_v1::PermissionPolicy {
    perm_v1::PermissionPolicy {
        id: Some(r.id),
        permission_id: Some(r.permission_id),
        policy_engine: Some(engine_from_str(&r.policy_engine)),
        definition: r.definition.as_ref().map(|j| j.to_string()),
        version: Some(r.version as u32),
        eval_order: Some(r.eval_order as u32),
        cache_ttl: Some(r.cache_ttl as u32),
        tenant_id: None,
        status: Some(if r.status == "ON" {
            perm_v1::permission_policy::Status::On as i32
        } else {
            perm_v1::permission_policy::Status::Off as i32
        }),
        created_by: r.created_by,
        updated_by: r.updated_by,
        deleted_by: r.deleted_by,
        created_at: r.created_at.and_then(ts_to_proto),
        updated_at: r.updated_at.and_then(ts_to_proto),
        deleted_at: r.deleted_at.and_then(ts_to_proto),
    }
}

fn tuple_proto(r: sys_relation_tuples::Model) -> perm_v1::RelationTuple {
    perm_v1::RelationTuple {
        id: Some(r.id),
        object: Some(r.object),
        relation: Some(r.relation),
        user: Some(r.user),
        tenant_id: r.tenant_id,
        status: r.status.parse::<i32>().ok(),
        created_by: r.created_by.map(|v| v.to_string()),
        updated_by: r.updated_by.map(|v| v.to_string()),
        created_at: r.created_at.and_then(ts_to_proto),
        updated_at: r.updated_at.and_then(ts_to_proto),
    }
}

fn elevation_proto(r: sys_privilege_elevations::Model) -> perm_v1::PrivilegeElevation {
    perm_v1::PrivilegeElevation {
        id: Some(r.id),
        tenant_id: r.tenant_id,
        user_id: r.user_id,
        role_id: r.role_id,
        status: r
            .status
            .as_deref()
            .map(elevation_status_from_str)
            .or(Some(ElevationStatus::Unspecified as i32)),
        reason: r.reason,
        approve_comment: r.approve_comment,
        approver_id: r.approver_id,
        approved_at: r.approved_at.and_then(ts_to_proto),
        start_at: r.start_at.and_then(ts_to_proto),
        expires_at: r.expires_at.and_then(ts_to_proto),
        duration_minutes: r.duration_minutes,
        require_approval: r.require_approval,
        created_by: r.created_by,
        updated_by: r.updated_by,
        created_at: r.created_at.and_then(ts_to_proto),
        updated_at: r.updated_at.and_then(ts_to_proto),
    }
}

fn dyn_group_proto(r: sys_dynamic_groups::Model) -> perm_v1::DynamicGroup {
    perm_v1::DynamicGroup {
        id: Some(r.id),
        name: r.name,
        code: r.code,
        description: r.description,
        rule: r.rule,
        role_id: r.role_id,
        status: r
            .status
            .as_deref()
            .map(dyn_group_status_from_str)
            .or(Some(DynGroupStatus::Enabled as i32)),
        tenant_id: r.tenant_id,
        last_reconciled_at: r.last_reconciled_at.and_then(ts_to_proto),
        member_count: r.member_count,
        created_by: r.created_by,
        updated_by: r.updated_by,
        created_at: r.created_at.and_then(ts_to_proto),
        updated_at: r.updated_at.and_then(ts_to_proto),
    }
}

// ── PermissionPolicy ────────────────────────────────────────────────

pub struct PermissionPolicyService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl perm_v1::permission_policy_service_server::PermissionPolicyService
    for PermissionPolicyService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<perm_v1::ListPermissionPolicyResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_permission_policies::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(perm_v1::ListPermissionPolicyResponse {
            items: rows.into_iter().map(policy_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<perm_v1::GetPermissionPolicyRequest>,
    ) -> Result<Response<perm_v1::PermissionPolicy>, Status> {
        let Some(Some(perm_v1::get_permission_policy_request::QueryBy::Id(id))) =
            request.into_inner().query_by.map(Some)
        else {
            return Err(Status::invalid_argument("query_by required"));
        };
        let row = sys_permission_policies::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("permission policy"))?;
        Ok(Response::new(policy_proto(row)))
    }

    async fn create(
        &self,
        request: Request<perm_v1::CreatePermissionPolicyRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let operator = operator_of(request.metadata());
        let req = request.into_inner();
        let data = req
            .data
            .ok_or_else(|| Status::invalid_argument("data required"))?;
        let active = sys_permission_policies::ActiveModel {
            permission_id: Set(data.permission_id.unwrap_or(0)),
            policy_engine: Set(engine_to_str(data.policy_engine.unwrap_or(0)).to_string()),
            definition: Set(data
                .definition
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())),
            version: Set(i64::from(data.version.unwrap_or(1))),
            eval_order: Set(i64::from(data.eval_order.unwrap_or(0))),
            cache_ttl: Set(i64::from(data.cache_ttl.unwrap_or(0))),
            status: Set(if data
                .status
                .unwrap_or(perm_v1::permission_policy::Status::Off as i32)
                == perm_v1::permission_policy::Status::On as i32
            {
                "ON"
            } else {
                "OFF"
            }
            .to_string()),
            created_by: Set((operator > 0).then_some(operator)),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<perm_v1::UpdatePermissionPolicyRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let operator = operator_of(request.metadata());
        let req = request.into_inner();
        let data = req
            .data
            .ok_or_else(|| Status::invalid_argument("data required"))?;
        let id = data
            .id
            .ok_or_else(|| Status::invalid_argument("id required"))?;
        let row = sys_permission_policies::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("permission policy"))?;
        let mut active: sys_permission_policies::ActiveModel = row.into();
        if let Some(pid) = data.permission_id {
            active.permission_id = Set(pid);
        }
        if let Some(e) = data.policy_engine {
            active.policy_engine = Set(engine_to_str(e).to_string());
        }
        if let Some(d) = data.definition {
            active.definition = Set(serde_json::from_str(&d).ok());
        }
        if let Some(v) = data.version {
            active.version = Set(i64::from(v));
        }
        if let Some(v) = data.eval_order {
            active.eval_order = Set(i64::from(v));
        }
        if let Some(v) = data.cache_ttl {
            active.cache_ttl = Set(i64::from(v));
        }
        if let Some(s) = data.status {
            active.status = Set(if s == perm_v1::permission_policy::Status::On as i32 {
                "ON".to_string()
            } else {
                "OFF".to_string()
            });
        }
        if operator > 0 {
            active.updated_by = Set(Some(operator));
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<perm_v1::DeletePermissionPolicyRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let operator = operator_of(request.metadata());
        let req = request.into_inner();
        let row = sys_permission_policies::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("permission policy"))?;
        let mut active: sys_permission_policies::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.deleted_by = Set((operator > 0).then_some(operator));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

// ── RelationTuple ───────────────────────────────────────────────────

pub struct RelationTupleService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl perm_v1::relation_tuple_service_server::RelationTupleService for RelationTupleService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<perm_v1::ListRelationTupleResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_relation_tuples::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(perm_v1::ListRelationTupleResponse {
            items: rows.into_iter().map(tuple_proto).collect(),
            total: total as u32,
        }))
    }

    async fn get(
        &self,
        request: Request<perm_v1::GetRelationTupleRequest>,
    ) -> Result<Response<perm_v1::RelationTuple>, Status> {
        let Some(Some(perm_v1::get_relation_tuple_request::QueryBy::Id(id))) =
            request.into_inner().query_by.map(Some)
        else {
            return Err(Status::invalid_argument("query_by required"));
        };
        let row = sys_relation_tuples::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("relation tuple"))?;
        Ok(Response::new(tuple_proto(row)))
    }

    async fn create(
        &self,
        request: Request<perm_v1::CreateRelationTupleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let operator = operator_of(request.metadata());
        let req = request.into_inner();
        let data = req
            .data
            .ok_or_else(|| Status::invalid_argument("data required"))?;
        let active = sys_relation_tuples::ActiveModel {
            object: Set(data.object.clone().unwrap_or_default()),
            relation: Set(data.relation.clone().unwrap_or_default()),
            user: Set(data.user.clone().unwrap_or_default()),
            tenant_id: Set(data.tenant_id),
            status: Set(data.status.unwrap_or(1).to_string()),
            created_by: Set((operator > 0)
                .then_some(operator)
                .or(data.created_by.and_then(|s| s.parse().ok()))),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<perm_v1::UpdateRelationTupleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let operator = operator_of(request.metadata());
        let req = request.into_inner();
        let data = req
            .data
            .ok_or_else(|| Status::invalid_argument("data required"))?;
        let id = data
            .id
            .ok_or_else(|| Status::invalid_argument("id required"))?;
        let row = sys_relation_tuples::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("relation tuple"))?;
        let mut active: sys_relation_tuples::ActiveModel = row.into();
        if let Some(v) = data.object {
            active.object = Set(v);
        }
        if let Some(v) = data.relation {
            active.relation = Set(v);
        }
        if let Some(v) = data.user {
            active.user = Set(v);
        }
        if let Some(v) = data.status {
            active.status = Set(v.to_string());
        }
        if operator > 0 {
            active.updated_by = Set(Some(operator));
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<perm_v1::DeleteRelationTupleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = sys_relation_tuples::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("relation tuple"))?;
        let mut active: sys_relation_tuples::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn check(
        &self,
        request: Request<perm_v1::CheckRelationTupleRequest>,
    ) -> Result<Response<perm_v1::CheckRelationTupleResponse>, Status> {
        let req = request.into_inner();
        let hit = sys_relation_tuples::Entity::find()
            .filter(sys_relation_tuples::Column::Object.eq(req.object))
            .filter(sys_relation_tuples::Column::Relation.eq(req.relation))
            .filter(sys_relation_tuples::Column::User.eq(req.user))
            .filter(sys_relation_tuples::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .is_some();
        Ok(Response::new(perm_v1::CheckRelationTupleResponse {
            allowed: hit,
        }))
    }

    async fn bulk_write(
        &self,
        request: Request<perm_v1::BulkWriteRelationTuplesRequest>,
    ) -> Result<Response<perm_v1::BulkWriteRelationTuplesResponse>, Status> {
        let operator = operator_of(request.metadata());
        let req = request.into_inner();
        let mut written = 0i32;
        let mut skipped = 0i32;
        for item in req.items {
            let (Some(object), Some(relation), Some(user)) =
                (item.object, item.relation, item.user)
            else {
                skipped += 1;
                continue;
            };
            let exists = sys_relation_tuples::Entity::find()
                .filter(sys_relation_tuples::Column::Object.eq(&object))
                .filter(sys_relation_tuples::Column::Relation.eq(&relation))
                .filter(sys_relation_tuples::Column::User.eq(&user))
                .filter(sys_relation_tuples::Column::DeletedAt.is_null())
                .one(&self.state.db)
                .await
                .map_err(db_status)?;
            if exists.is_some() {
                skipped += 1;
                continue;
            }
            let active = sys_relation_tuples::ActiveModel {
                object: Set(object),
                relation: Set(relation),
                user: Set(user),
                tenant_id: Set(item.tenant_id),
                status: Set(item.status.unwrap_or(1).to_string()),
                created_by: Set((operator > 0)
                    .then_some(operator)
                    .or(item.created_by.and_then(|s| s.parse().ok()))),
                created_at: Set(Some(store::now())),
                ..Default::default()
            };
            active.insert(&self.state.db).await.map_err(db_status)?;
            written += 1;
        }
        Ok(Response::new(perm_v1::BulkWriteRelationTuplesResponse {
            written,
            skipped,
        }))
    }

    async fn export(
        &self,
        _request: Request<pbjson_types::Empty>,
    ) -> Result<Response<perm_v1::ExportRelationTuplesResponse>, Status> {
        let rows = sys_relation_tuples::Entity::find()
            .filter(sys_relation_tuples::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(perm_v1::ExportRelationTuplesResponse {
            items: rows.into_iter().map(tuple_proto).collect(),
        }))
    }

    async fn list_users_for_object(
        &self,
        request: Request<perm_v1::ListUsersForObjectRequest>,
    ) -> Result<Response<perm_v1::ListUsersForObjectResponse>, Status> {
        let req = request.into_inner();
        let rows = sys_relation_tuples::Entity::find()
            .filter(sys_relation_tuples::Column::Object.eq(req.object))
            .filter(sys_relation_tuples::Column::Relation.eq(req.relation))
            .filter(sys_relation_tuples::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(perm_v1::ListUsersForObjectResponse {
            users: rows.into_iter().map(|r| r.user).collect(),
        }))
    }
}

// ── PrivilegeElevation ──────────────────────────────────────────────

/// JIT 临时角色绑定：sys_user_roles.source = JIT。
const SOURCE_JIT: &str = "JIT";

const DEFAULT_ELEVATION_MINUTES: i32 = 60;
const MAX_ELEVATION_MINUTES: i32 = 24 * 60;

pub struct PrivilegeElevationService {
    pub state: Arc<AppState>,
}

impl PrivilegeElevationService {
    /// 写入 JIT 来源的角色绑定（已存在同角色绑定时不覆盖——仅 JIT 绑定时续期）。
    async fn grant_temporary_role(
        &self,
        user_id: i64,
        tenant_id: i64,
        role_id: i64,
        operator_id: i64,
    ) -> Result<(), Status> {
        if user_id <= 0 || role_id <= 0 {
            return Ok(());
        }
        let existing = sys_user_roles::Entity::find()
            .filter(sys_user_roles::Column::UserId.eq(user_id))
            .filter(sys_user_roles::Column::RoleId.eq(role_id))
            .filter(sys_user_roles::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        if let Some(row) = existing.into_iter().next() {
            // 已有同角色绑定：仅当其是 JIT 绑定时才续期（刷新分配时间）。
            if row.source == SOURCE_JIT {
                let mut active: sys_user_roles::ActiveModel = row.into();
                active.assigned_at = Set(Some(store::now()));
                active.update(&self.state.db).await.map_err(db_status)?;
            }
            return Ok(());
        }
        let active = sys_user_roles::ActiveModel {
            tenant_id: Set((tenant_id > 0).then_some(tenant_id)),
            user_id: Set(user_id),
            role_id: Set(role_id),
            status: Set("ACTIVE".to_string()),
            source: Set(SOURCE_JIT.to_string()),
            is_primary: Set(false),
            assigned_at: Set(Some(store::now())),
            assigned_by: Set((operator_id > 0).then_some(operator_id)),
            created_by: Set((operator_id > 0).then_some(operator_id)),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(())
    }

    /// 回收 JIT 绑定（仅删 JIT 来源，手工/动态绑定不受影响）。
    async fn revoke_temporary_role(
        &self,
        user_id: i64,
        _tenant_id: i64,
        role_id: i64,
    ) -> Result<(), Status> {
        let rows = sys_user_roles::Entity::find()
            .filter(sys_user_roles::Column::UserId.eq(user_id))
            .filter(sys_user_roles::Column::RoleId.eq(role_id))
            .filter(sys_user_roles::Column::Source.eq(SOURCE_JIT))
            .filter(sys_user_roles::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        for row in rows {
            let mut active: sys_user_roles::ActiveModel = row.into();
            active.deleted_at = Set(Some(store::now()));
            active.update(&self.state.db).await.map_err(db_status)?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl perm_v1::privilege_elevation_service_server::PrivilegeElevationService
    for PrivilegeElevationService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<perm_v1::ListPrivilegeElevationResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_privilege_elevations::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(perm_v1::ListPrivilegeElevationResponse {
            items: rows.into_iter().map(elevation_proto).collect(),
            total: total as u32,
        }))
    }

    async fn get(
        &self,
        request: Request<perm_v1::GetPrivilegeElevationRequest>,
    ) -> Result<Response<perm_v1::PrivilegeElevation>, Status> {
        let req = request.into_inner();
        let row = sys_privilege_elevations::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("privilege elevation"))?;
        Ok(Response::new(elevation_proto(row)))
    }

    async fn create(
        &self,
        request: Request<perm_v1::CreatePrivilegeElevationRequest>,
    ) -> Result<Response<perm_v1::PrivilegeElevation>, Status> {
        let operator = operator_of(request.metadata());
        let req = request.into_inner();
        let data = req
            .data
            .ok_or_else(|| Status::invalid_argument("data required"))?;
        let user_id = data.user_id.unwrap_or(0);
        let role_id = data.role_id.unwrap_or(0);
        if user_id <= 0 || role_id <= 0 {
            return Err(Status::invalid_argument("user_id and role_id are required"));
        }
        // 激活时长：缺省 60 分钟，上限 24 小时
        let mut minutes = data.duration_minutes.unwrap_or(0);
        if minutes <= 0 {
            minutes = DEFAULT_ELEVATION_MINUTES;
        }
        if minutes > MAX_ELEVATION_MINUTES {
            minutes = MAX_ELEVATION_MINUTES;
        }
        let require_approval = data.require_approval.unwrap_or(true);
        // 防重复：同角色待审批申请已存在时拒绝
        let pending = sys_privilege_elevations::Entity::find()
            .filter(sys_privilege_elevations::Column::UserId.eq(user_id))
            .filter(sys_privilege_elevations::Column::RoleId.eq(role_id))
            .filter(sys_privilege_elevations::Column::Status.eq("PENDING"))
            .filter(sys_privilege_elevations::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?;
        if pending.is_some() {
            return Err(Status::invalid_argument(
                "a pending elevation for this role already exists",
            ));
        }
        let now = store::now();
        let active = sys_privilege_elevations::ActiveModel {
            tenant_id: Set(data.tenant_id),
            user_id: Set(Some(user_id)),
            role_id: Set(Some(role_id)),
            status: Set(Some(
                if require_approval {
                    "PENDING"
                } else {
                    "APPROVED"
                }
                .to_string(),
            )),
            reason: Set(data.reason),
            approve_comment: Set(None),
            approver_id: Set(None),
            approved_at: Set((!require_approval).then_some(now)),
            start_at: Set((!require_approval).then_some(now)),
            expires_at: Set(
                (!require_approval).then(|| now + chrono::Duration::minutes(i64::from(minutes)))
            ),
            duration_minutes: Set(Some(minutes)),
            require_approval: Set(Some(require_approval)),
            created_by: Set(Some(operator)),
            created_at: Set(Some(now)),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        // 申请即生效时立即下发临时角色绑定
        if !require_approval {
            self.grant_temporary_role(user_id, data.tenant_id.unwrap_or(0), role_id, operator)
                .await?;
        }
        Ok(Response::new(elevation_proto(row)))
    }

    async fn approve(
        &self,
        request: Request<perm_v1::ApprovePrivilegeElevationRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let approver_id = operator_of(request.metadata());
        let req = request.into_inner();
        if req.id <= 0 {
            return Err(Status::invalid_argument("invalid parameter"));
        }
        let row = sys_privilege_elevations::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("privilege elevation"))?;
        if row.status.as_deref() != Some("PENDING") {
            return Err(Status::invalid_argument("elevation is not pending"));
        }
        let now = store::now();
        if !req.approved {
            let mut active: sys_privilege_elevations::ActiveModel = row.into();
            active.status = Set(Some("REJECTED".to_string()));
            active.approver_id = Set(Some(approver_id));
            if !req.comment.is_empty() {
                active.approve_comment = Set(Some(req.comment));
            }
            active.approved_at = Set(Some(now));
            active.updated_at = Set(Some(now));
            active.update(&self.state.db).await.map_err(db_status)?;
            return Ok(Response::new(pbjson_types::Empty {}));
        }
        let mut minutes = req.duration_minutes;
        if minutes <= 0 {
            minutes = row.duration_minutes.unwrap_or(0);
        }
        if minutes <= 0 {
            minutes = DEFAULT_ELEVATION_MINUTES;
        }
        if minutes > MAX_ELEVATION_MINUTES {
            minutes = MAX_ELEVATION_MINUTES;
        }
        let expires_at = now + chrono::Duration::minutes(i64::from(minutes));
        {
            let mut active: sys_privilege_elevations::ActiveModel = row.clone().into();
            active.status = Set(Some("APPROVED".to_string()));
            active.approver_id = Set(Some(approver_id));
            if !req.comment.is_empty() {
                active.approve_comment = Set(Some(req.comment));
            }
            active.approved_at = Set(Some(now));
            active.start_at = Set(Some(now));
            active.expires_at = Set(Some(expires_at));
            active.duration_minutes = Set(Some(minutes));
            active.updated_at = Set(Some(now));
            active.update(&self.state.db).await.map_err(db_status)?;
        }
        // 先落状态再下发绑定（状态 APPROVED 但绑定缺失可由 Expire 兜底）
        let (user_id, role_id, tenant_id) = (
            row.user_id.unwrap_or(0),
            row.role_id.unwrap_or(0),
            row.tenant_id.unwrap_or(0),
        );
        if user_id > 0 && role_id > 0 {
            self.grant_temporary_role(user_id, tenant_id, role_id, approver_id)
                .await?;
        }
        crate::service::hook_engine::emit(
            &self.state,
            "elevation.approved",
            tenant_id,
            approver_id,
            req.id,
        );
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn revoke(
        &self,
        request: Request<perm_v1::RevokePrivilegeElevationRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = sys_privilege_elevations::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("privilege elevation"))?;
        {
            let mut active: sys_privilege_elevations::ActiveModel = row.clone().into();
            active.status = Set(Some("REVOKED".to_string()));
            if !req.comment.is_empty() {
                active.approve_comment = Set(Some(req.comment));
            }
            active.updated_at = Set(Some(store::now()));
            active.update(&self.state.db).await.map_err(db_status)?;
        }
        if let (Some(user_id), Some(role_id)) = (row.user_id, row.role_id) {
            self.revoke_temporary_role(user_id, row.tenant_id.unwrap_or(0), role_id)
                .await?;
        }
        crate::service::hook_engine::emit(
            &self.state,
            "elevation.revoked",
            row.tenant_id.unwrap_or(0),
            0,
            req.id,
        );
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn list_active_for_user(
        &self,
        request: Request<perm_v1::ListActivePrivilegeElevationsRequest>,
    ) -> Result<Response<perm_v1::ListPrivilegeElevationResponse>, Status> {
        let req = request.into_inner();
        let now = store::now();
        let rows = sys_privilege_elevations::Entity::find()
            .filter(sys_privilege_elevations::Column::UserId.eq(req.user_id))
            .filter(sys_privilege_elevations::Column::Status.eq("APPROVED"))
            .filter(sys_privilege_elevations::Column::DeletedAt.is_null())
            .filter(sys_privilege_elevations::Column::ExpiresAt.gt(now))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let total = rows.len() as u32;
        Ok(Response::new(perm_v1::ListPrivilegeElevationResponse {
            items: rows.into_iter().map(elevation_proto).collect(),
            total,
        }))
    }

    async fn expire(
        &self,
        request: Request<perm_v1::ExpirePrivilegeElevationsRequest>,
    ) -> Result<Response<perm_v1::ExpirePrivilegeElevationsResponse>, Status> {
        let req = request.into_inner();
        let now = store::now();
        let mut q = sys_privilege_elevations::Entity::find()
            .filter(sys_privilege_elevations::Column::Status.eq("APPROVED"))
            .filter(sys_privilege_elevations::Column::DeletedAt.is_null())
            .filter(sys_privilege_elevations::Column::ExpiresAt.lt(now));
        if req.user_id > 0 {
            q = q.filter(sys_privilege_elevations::Column::UserId.eq(req.user_id));
        }
        let expired = q.all(&self.state.db).await.map_err(db_status)?;
        let mut resp = perm_v1::ExpirePrivilegeElevationsResponse::default();
        for item in expired {
            let mut active: sys_privilege_elevations::ActiveModel = item.clone().into();
            active.status = Set(Some("EXPIRED".to_string()));
            active.updated_at = Set(Some(store::now()));
            if active
                .update(&self.state.db)
                .await
                .map_err(db_status)
                .is_err()
            {
                continue;
            }
            if let (Some(user_id), Some(role_id)) = (item.user_id, item.role_id) {
                let _ = self
                    .revoke_temporary_role(user_id, item.tenant_id.unwrap_or(0), role_id)
                    .await;
            }
            resp.expired += 1;
            resp.elevation_ids.push(item.id);
            crate::service::hook_engine::emit(
                &self.state,
                "elevation.expired",
                item.tenant_id.unwrap_or(0),
                0,
                item.id,
            );
        }
        Ok(Response::new(resp))
    }

    async fn sync_temporary_role(
        &self,
        request: Request<perm_v1::SyncTemporaryRoleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        if req.user_id <= 0 || req.role_id <= 0 {
            return Err(Status::invalid_argument("invalid parameter"));
        }
        if req.grant {
            if req.expires_at.is_none() {
                return Err(Status::invalid_argument(
                    "expires_at is required when granting",
                ));
            }
            self.grant_temporary_role(req.user_id, req.tenant_id, req.role_id, req.operator_id)
                .await?;
            return Ok(Response::new(pbjson_types::Empty {}));
        }
        self.revoke_temporary_role(req.user_id, req.tenant_id, req.role_id)
            .await?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

// ── DynamicGroup ────────────────────────────────────────────────────

/// DYNAMIC 来源绑定标记（动态组成员落库形态）。
const SOURCE_DYNAMIC: &str = "DYNAMIC";

pub struct DynamicGroupService {
    pub state: Arc<AppState>,
}

impl DynamicGroupService {
    /// 参与求值的用户属性元组（按租户过滤，0=全部；`only` 限定单用户），
    /// 批量装配组织/岗位/角色关联 ID。
    async fn load_eval_users(
        &self,
        tenant_id: i64,
        only: Option<i64>,
    ) -> Result<Vec<EvalUser>, Status> {
        let mut q = sys_users::Entity::find().filter(sys_users::Column::DeletedAt.is_null());
        if let Some(uid) = only {
            q = q.filter(sys_users::Column::Id.eq(uid));
        } else if tenant_id > 0 {
            q = q.filter(sys_users::Column::TenantId.eq(tenant_id));
        }
        let users = q.all(&self.state.db).await.map_err(db_status)?;
        if users.is_empty() {
            return Ok(Vec::new());
        }

        let mut org_map: HashMap<i64, Vec<i64>> = HashMap::new();
        for r in sys_user_org_units::Entity::find()
            .filter(sys_user_org_units::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?
        {
            org_map.entry(r.user_id).or_default().push(r.org_unit_id);
        }
        let mut pos_map: HashMap<i64, Vec<i64>> = HashMap::new();
        for r in sys_user_positions::Entity::find()
            .filter(sys_user_positions::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?
        {
            pos_map.entry(r.user_id).or_default().push(r.position_id);
        }
        let mut role_map: HashMap<i64, Vec<i64>> = HashMap::new();
        for r in sys_user_roles::Entity::find()
            .filter(sys_user_roles::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?
        {
            role_map.entry(r.user_id).or_default().push(r.role_id);
        }

        Ok(users
            .into_iter()
            .map(|u| EvalUser {
                id: u.id,
                tenant_id: u.tenant_id.unwrap_or(0),
                username: u.username.clone().unwrap_or_default(),
                nickname: u.nickname.clone().unwrap_or_default(),
                realname: u.realname.clone().unwrap_or_default(),
                email: u.email.clone().unwrap_or_default(),
                mobile: u.mobile.clone().unwrap_or_default(),
                telephone: u.telephone.clone().unwrap_or_default(),
                status: u.status.clone().unwrap_or_else(|| "NORMAL".to_string()),
                gender: u.gender.clone().unwrap_or_default(),
                org_unit_ids: org_map.remove(&u.id).unwrap_or_default(),
                position_ids: pos_map.remove(&u.id).unwrap_or_default(),
                role_ids: role_map.remove(&u.id).unwrap_or_default(),
                in_group_codes: Vec::new(),
            })
            .collect())
    }

    /// 嵌套组条件（in_group_codes）的成员资格：以已物化 DYNAMIC 绑定
    /// 反查启用组的编码，注回求值元组（查询失败返回空，fail-closed）。
    async fn inject_group_codes(&self, users: &mut [EvalUser]) {
        let groups = sys_dynamic_groups::Entity::find()
            .filter(sys_dynamic_groups::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .unwrap_or_default();
        let mut code_by_role: HashMap<i64, String> = HashMap::new();
        for g in groups {
            if let (Some(role_id), Some(code)) = (g.role_id, g.code) {
                code_by_role.insert(role_id, code);
            }
        }
        for u in users.iter_mut() {
            u.in_group_codes = u
                .role_ids
                .iter()
                .filter_map(|rid| code_by_role.get(rid).cloned())
                .collect();
        }
    }

    /// 同步 DYNAMIC 来源绑定：命中且未绑定 → 新增；prune 且不命中 → 移除。
    async fn sync_dynamic_bindings(
        &self,
        role_id: i64,
        tenant_id: i64,
        matched: &[i64],
        prune: bool,
    ) -> Result<(i32, i32), Status> {
        let existing = sys_user_roles::Entity::find()
            .filter(sys_user_roles::Column::RoleId.eq(role_id))
            .filter(sys_user_roles::Column::Source.eq(SOURCE_DYNAMIC))
            .filter(sys_user_roles::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let existing_ids: HashSet<i64> = existing.iter().map(|r| r.user_id).collect();
        let want: HashSet<i64> = matched.iter().copied().collect();

        let mut added = 0i32;
        for uid in matched {
            if !existing_ids.contains(uid) {
                let active = sys_user_roles::ActiveModel {
                    tenant_id: Set((tenant_id > 0).then_some(tenant_id)),
                    user_id: Set(*uid),
                    role_id: Set(role_id),
                    status: Set("ACTIVE".to_string()),
                    source: Set(SOURCE_DYNAMIC.to_string()),
                    is_primary: Set(false),
                    assigned_at: Set(Some(store::now())),
                    ..Default::default()
                };
                active.insert(&self.state.db).await.map_err(db_status)?;
                added += 1;
            }
        }
        let mut removed = 0i32;
        if prune {
            for row in existing {
                if !want.contains(&row.user_id) {
                    let mut active: sys_user_roles::ActiveModel = row.into();
                    active.deleted_at = Set(Some(store::now()));
                    active.update(&self.state.db).await.map_err(db_status)?;
                    removed += 1;
                }
            }
        }
        Ok((added, removed))
    }

    async fn mark_reconciled(&self, id: i64, member_count: i32) -> Result<(), Status> {
        let row = sys_dynamic_groups::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("dynamic group"))?;
        let mut active: sys_dynamic_groups::ActiveModel = row.into();
        active.last_reconciled_at = Set(Some(store::now()));
        active.member_count = Set(Some(member_count));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(())
    }

    /// 单组重算（对齐参考 reconcileGroup：未绑定角色时仅返回命中）。
    async fn reconcile_group(
        &self,
        group: sys_dynamic_groups::Model,
        prune: bool,
    ) -> Result<perm_v1::ReconcileDynamicGroupResponse, Status> {
        let rule_raw = group.rule.clone().unwrap_or_default();
        let rule = parse_rule(&rule_raw)
            .map_err(|e| Status::invalid_argument(format!("invalid rule: {e}")))?;
        let mut users = self
            .load_eval_users(group.tenant_id.unwrap_or(0), None)
            .await?;
        self.inject_group_codes(&mut users).await;
        let matched: Vec<i64> = users
            .iter()
            .filter(|u| rule.matches(u))
            .map(|u| u.id)
            .collect();
        let resp = perm_v1::ReconcileDynamicGroupResponse {
            group_id: group.id,
            matched: matched.len() as i32,
            added: 0,
            removed: 0,
            user_ids: matched.clone(),
        };
        let role_id = group.role_id.unwrap_or(0);
        if role_id <= 0 {
            self.mark_reconciled(group.id, resp.matched).await?;
            return Ok(resp);
        }
        let (added, removed) = self
            .sync_dynamic_bindings(role_id, group.tenant_id.unwrap_or(0), &matched, prune)
            .await?;
        self.mark_reconciled(group.id, resp.matched).await?;
        crate::service::hook_engine::emit(
            &self.state,
            "dynamic_group.reconciled",
            group.tenant_id.unwrap_or(0),
            0,
            group.id,
        );
        Ok(perm_v1::ReconcileDynamicGroupResponse {
            added,
            removed,
            ..resp
        })
    }
}

#[async_trait::async_trait]
impl perm_v1::dynamic_group_service_server::DynamicGroupService for DynamicGroupService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<perm_v1::ListDynamicGroupResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_dynamic_groups::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        let total = total as u32;
        Ok(Response::new(perm_v1::ListDynamicGroupResponse {
            items: rows.into_iter().map(dyn_group_proto).collect(),
            total,
        }))
    }

    async fn get(
        &self,
        request: Request<perm_v1::GetDynamicGroupRequest>,
    ) -> Result<Response<perm_v1::DynamicGroup>, Status> {
        let req = request.into_inner();
        let row = match req.query_by {
            Some(DynGroupQueryBy::Id(id)) => sys_dynamic_groups::Entity::find_by_id(id)
                .one(&self.state.db)
                .await
                .map_err(db_status)?,
            Some(DynGroupQueryBy::Code(code)) => sys_dynamic_groups::Entity::find()
                .filter(sys_dynamic_groups::Column::Code.eq(code))
                .filter(sys_dynamic_groups::Column::DeletedAt.is_null())
                .one(&self.state.db)
                .await
                .map_err(db_status)?,
            None => return Err(Status::invalid_argument("query_by required")),
        };
        let row = row.ok_or_else(|| not_found("dynamic group"))?;
        Ok(Response::new(dyn_group_proto(row)))
    }

    async fn create(
        &self,
        request: Request<perm_v1::CreateDynamicGroupRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let operator = operator_of(request.metadata());
        let req = request.into_inner();
        let data = req
            .data
            .ok_or_else(|| Status::invalid_argument("data required"))?;
        // 规则校验（非法规则 400，与参考一致）
        parse_rule(data.rule.as_deref().unwrap_or_default()).map_err(Status::invalid_argument)?;
        let active = sys_dynamic_groups::ActiveModel {
            name: Set(data.name),
            code: Set(data.code),
            description: Set(data.description),
            rule: Set(data.rule),
            role_id: Set(data.role_id),
            status: Set(Some(
                dyn_group_status_to_str(data.status.unwrap_or(DynGroupStatus::Enabled as i32))
                    .to_string(),
            )),
            tenant_id: Set(data.tenant_id),
            member_count: Set(Some(0)),
            created_by: Set(Some(operator)),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<perm_v1::UpdateDynamicGroupRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let operator = operator_of(request.metadata());
        let req = request.into_inner();
        let data = req
            .data
            .ok_or_else(|| Status::invalid_argument("data required"))?;
        let id = data
            .id
            .ok_or_else(|| Status::invalid_argument("id required"))?;
        if let Some(rule) = data.rule.as_deref() {
            parse_rule(rule).map_err(Status::invalid_argument)?;
        }
        let row = sys_dynamic_groups::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("dynamic group"))?;
        let mut active: sys_dynamic_groups::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name);
        }
        if data.code.is_some() {
            active.code = Set(data.code);
        }
        if data.description.is_some() {
            active.description = Set(data.description);
        }
        if data.rule.is_some() {
            active.rule = Set(data.rule);
        }
        if data.role_id.is_some() {
            active.role_id = Set(data.role_id);
        }
        if let Some(s) = data.status {
            active.status = Set(Some(dyn_group_status_to_str(s).to_string()));
        }
        if data.tenant_id.is_some() {
            active.tenant_id = Set(data.tenant_id);
        }
        if operator > 0 {
            active.updated_by = Set(Some(operator));
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<perm_v1::DeleteDynamicGroupRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = sys_dynamic_groups::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("dynamic group"))?;
        let mut active: sys_dynamic_groups::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn reconcile(
        &self,
        request: Request<perm_v1::ReconcileDynamicGroupRequest>,
    ) -> Result<Response<perm_v1::ReconcileDynamicGroupResponse>, Status> {
        let req = request.into_inner();
        let prune = req.prune.unwrap_or(true);
        let row = sys_dynamic_groups::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("dynamic group"))?;
        let resp = self.reconcile_group(row, prune).await?;
        Ok(Response::new(resp))
    }

    async fn reconcile_all(
        &self,
        request: Request<perm_v1::ReconcileAllDynamicGroupsRequest>,
    ) -> Result<Response<perm_v1::ReconcileAllDynamicGroupsResponse>, Status> {
        let req = request.into_inner();
        let prune = req.prune.unwrap_or(true);
        let groups = sys_dynamic_groups::Entity::find()
            .filter(sys_dynamic_groups::Column::DeletedAt.is_null())
            .filter(sys_dynamic_groups::Column::Status.eq("ENABLED"))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let mut results = Vec::new();
        for g in groups {
            // 单组失败不阻断整体重算
            if let Ok(r) = self.reconcile_group(g, prune).await {
                results.push(r);
            }
        }
        Ok(Response::new(perm_v1::ReconcileAllDynamicGroupsResponse {
            results,
        }))
    }

    async fn preview(
        &self,
        request: Request<perm_v1::PreviewDynamicGroupRequest>,
    ) -> Result<Response<perm_v1::PreviewDynamicGroupResponse>, Status> {
        let req = request.into_inner();
        let rule = parse_rule(&req.rule).map_err(Status::invalid_argument)?;
        let mut users = self
            .load_eval_users(req.tenant_id.unwrap_or(0), None)
            .await?;
        self.inject_group_codes(&mut users).await;
        let ids: Vec<i64> = users
            .iter()
            .filter(|u| rule.matches(u))
            .map(|u| u.id)
            .collect();
        let total = ids.len() as u32;
        Ok(Response::new(perm_v1::PreviewDynamicGroupResponse {
            user_ids: ids,
            total,
        }))
    }

    async fn list_groups_for_user(
        &self,
        request: Request<perm_v1::ListDynamicGroupsForUserRequest>,
    ) -> Result<Response<perm_v1::ListDynamicGroupsForUserResponse>, Status> {
        let req = request.into_inner();
        if req.user_id <= 0 {
            return Err(Status::invalid_argument("invalid parameter"));
        }
        let role_ids: Vec<i64> = sys_user_roles::Entity::find()
            .filter(sys_user_roles::Column::UserId.eq(req.user_id))
            .filter(sys_user_roles::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?
            .into_iter()
            .map(|r| r.role_id)
            .collect();
        if role_ids.is_empty() {
            return Ok(Response::new(
                perm_v1::ListDynamicGroupsForUserResponse::default(),
            ));
        }
        let groups = sys_dynamic_groups::Entity::find()
            .filter(sys_dynamic_groups::Column::DeletedAt.is_null())
            .filter(sys_dynamic_groups::Column::Status.eq("ENABLED"))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let want: HashSet<i64> = role_ids.into_iter().collect();
        let items: Vec<perm_v1::DynamicGroup> = groups
            .into_iter()
            .filter(|g| {
                g.role_id
                    .map(|rid| rid > 0 && want.contains(&rid))
                    .unwrap_or(false)
            })
            .map(dyn_group_proto)
            .collect();
        let total = items.len() as u32;
        Ok(Response::new(perm_v1::ListDynamicGroupsForUserResponse {
            items,
            total,
        }))
    }

    async fn reconcile_user(
        &self,
        request: Request<perm_v1::ReconcileDynamicGroupUserRequest>,
    ) -> Result<Response<perm_v1::ReconcileDynamicGroupUserResponse>, Status> {
        let req = request.into_inner();
        if req.user_id <= 0 {
            return Err(Status::invalid_argument("invalid parameter"));
        }
        let user = sys_users::Entity::find_by_id(req.user_id)
            .filter(sys_users::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?;
        let Some(user) = user else {
            return Ok(Response::new(
                perm_v1::ReconcileDynamicGroupUserResponse::default(),
            ));
        };
        let groups = sys_dynamic_groups::Entity::find()
            .filter(sys_dynamic_groups::Column::DeletedAt.is_null())
            .filter(sys_dynamic_groups::Column::Status.eq("ENABLED"))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        // 该用户当前的 DYNAMIC 绑定角色集合
        let bound: HashSet<i64> = sys_user_roles::Entity::find()
            .filter(sys_user_roles::Column::UserId.eq(req.user_id))
            .filter(sys_user_roles::Column::Source.eq(SOURCE_DYNAMIC))
            .filter(sys_user_roles::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?
            .into_iter()
            .map(|r| r.role_id)
            .collect();
        // 单用户属性元组（含嵌套组编码注回）
        let mut eval = self.load_eval_users(0, Some(req.user_id)).await?;
        self.inject_group_codes(&mut eval).await;
        let Some(eval_user) = eval.into_iter().next() else {
            return Ok(Response::new(
                perm_v1::ReconcileDynamicGroupUserResponse::default(),
            ));
        };
        let _ = &user;
        let mut resp = perm_v1::ReconcileDynamicGroupUserResponse::default();
        for g in groups {
            let Some(role_id) = g.role_id else { continue };
            if role_id <= 0 {
                continue;
            }
            // 租户隔离（tenant=0 平台级）
            if g.tenant_id.unwrap_or(0) > 0 && g.tenant_id != user.tenant_id {
                continue;
            }
            let Ok(rule) = parse_rule(g.rule.as_deref().unwrap_or_default()) else {
                continue;
            };
            let hit = rule.matches(&eval_user);
            let is_bound = bound.contains(&role_id);
            if hit && !is_bound {
                let active = sys_user_roles::ActiveModel {
                    tenant_id: Set(g.tenant_id),
                    user_id: Set(req.user_id),
                    role_id: Set(role_id),
                    status: Set("ACTIVE".to_string()),
                    source: Set(SOURCE_DYNAMIC.to_string()),
                    is_primary: Set(false),
                    assigned_at: Set(Some(store::now())),
                    ..Default::default()
                };
                active.insert(&self.state.db).await.map_err(db_status)?;
                resp.added_group_ids.push(g.id);
            } else if !hit && is_bound {
                let rows = sys_user_roles::Entity::find()
                    .filter(sys_user_roles::Column::UserId.eq(req.user_id))
                    .filter(sys_user_roles::Column::RoleId.eq(role_id))
                    .filter(sys_user_roles::Column::Source.eq(SOURCE_DYNAMIC))
                    .filter(sys_user_roles::Column::DeletedAt.is_null())
                    .all(&self.state.db)
                    .await
                    .map_err(db_status)?;
                for row in rows {
                    let mut active: sys_user_roles::ActiveModel = row.into();
                    active.deleted_at = Set(Some(store::now()));
                    active.update(&self.state.db).await.map_err(db_status)?;
                }
                resp.removed_group_ids.push(g.id);
            }
        }
        Ok(Response::new(resp))
    }
}
