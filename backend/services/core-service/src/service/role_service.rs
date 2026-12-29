//! The role service (permission domain) — the reference's role_service.go
//! CRUD face. The permission rebind rides `permissions` on the create/
//! update payloads (sys_role_permissions rewrite); the inheritance
//! validation (child ⊆ parent, cycle detection) and the user-role
//! assignment guards land with their callers' increment.

use std::sync::Arc;

use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, Set, TransactionTrait,
};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::{sys_role_permissions, sys_roles};
use store::paging::fetch_paged;

use permission_v1::delete_role_request::QueryBy as DeleteBy;
use permission_v1::get_role_request::QueryBy;
use permission_v1::role::Status as RoleStatus;
use permission_v1::role::Type as RoleType;
use permission_v1::{
    CountRoleResponse, CreateRoleRequest, DeleteRoleRequest, GetRoleRequest, ListRoleResponse,
    Role, UpdateRoleRequest,
};
use proto::proto::permission::service::v1 as permission_v1;

pub fn role_status_to_str(v: i32) -> &'static str {
    RoleStatus::try_from(v)
        .map(|s| s.as_str_name())
        .unwrap_or("ON")
}

pub fn role_status_from_str(s: &str) -> i32 {
    match s {
        "OFF" => RoleStatus::Off as i32,
        _ => RoleStatus::On as i32,
    }
}

fn role_type_to_str(v: i32) -> &'static str {
    RoleType::try_from(v)
        .map(|t| t.as_str_name())
        .unwrap_or("TENANT")
}

fn role_type_from_str(s: &str) -> i32 {
    match s {
        "SYSTEM" => RoleType::System as i32,
        "TEMPLATE" => RoleType::Template as i32,
        _ => RoleType::Tenant as i32,
    }
}

/// 角色 → proto（含权限绑定聚合——BFF perm-codes 链读它）。
pub async fn role_proto_with_permissions<C>(
    db: &C,
    r: sys_roles::Model,
) -> Result<Role, tonic::Status>
where
    C: sea_orm::ConnectionTrait,
{
    let bindings = sys_role_permissions::Entity::find()
        .filter(sys_role_permissions::Column::RoleId.eq(r.id))
        .all(db)
        .await
        .map_err(crate::state::db_status)?;
    let mut role = role_proto(r);
    role.permissions = bindings.iter().map(|b| b.permission_id).collect();
    Ok(role)
}

pub fn role_proto(r: sys_roles::Model) -> Role {
    Role {
        id: Some(r.id),
        name: r.name,
        code: r.code,
        sort_order: r.sort_order.map(|v| v as u32),
        status: Some(role_status_from_str(&r.status)),
        description: r.description,
        is_protected: Some(r.is_protected),
        r#type: Some(role_type_from_str(&r.r#type)),
        parent_id: r.parent_id,
        tenant_id: r.tenant_id,
        created_by: r.created_by,
        updated_by: r.updated_by,
        deleted_by: r.deleted_by,
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
        deleted_at: r.deleted_at.and_then(crate::state::ts_to_proto),
        ..Default::default()
    }
}

pub struct RoleService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl permission_v1::role_service_server::RoleService for RoleService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListRoleResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_roles::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListRoleResponse {
            items: rows.into_iter().map(role_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountRoleResponse>, Status> {
        let total = sys_roles::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(CountRoleResponse {
            count: total as i64,
        }))
    }

    async fn get(&self, request: Request<GetRoleRequest>) -> Result<Response<Role>, Status> {
        let req = request.into_inner();
        let row = match req.query_by {
            Some(QueryBy::Id(id)) => sys_roles::Entity::find_by_id(id).one(&self.state.db).await,
            Some(QueryBy::Code(code)) => {
                sys_roles::Entity::find()
                    .filter(sys_roles::Column::Code.eq(code))
                    .one(&self.state.db)
                    .await
            }
            Some(QueryBy::Name(name)) => {
                sys_roles::Entity::find()
                    .filter(sys_roles::Column::Name.eq(name))
                    .one(&self.state.db)
                    .await
            }
            None => return Err(bad("query_by required")),
        }
        .map_err(db_status)?
        .ok_or_else(|| not_found("role"))?;
        let role = role_proto_with_permissions(&self.state.db, row).await?;
        Ok(Response::new(role))
    }

    async fn create(
        &self,
        request: Request<CreateRoleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_roles::ActiveModel {
            name: Set(data.name.clone()),
            code: Set(data.code.clone()),
            sort_order: Set(data.sort_order.map(|v| v as i64)),
            status: Set(data
                .status
                .map(role_status_to_str)
                .map(str::to_string)
                .unwrap_or_else(|| "ON".to_string())),
            description: Set(data.description.clone()),
            is_protected: Set(data.is_protected.unwrap_or(false)),
            r#type: Set(data
                .r#type
                .map(role_type_to_str)
                .map(str::to_string)
                .unwrap_or_else(|| "TENANT".to_string())),
            parent_id: Set(data.parent_id),
            tenant_id: Set(data.tenant_id),
            created_at: Set(Some(store::now())),
            updated_at: Set(Some(store::now())),
            ..Default::default()
        };
        // 角色 + 权限绑定一个事务（重绑语义与 update 一致）。
        let txn = self.state.db.begin().await.map_err(db_status)?;
        let row = active.insert(&txn).await.map_err(db_status)?;
        rebind_permissions(&txn, row.id, &data.permissions).await?;
        txn.commit().await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<UpdateRoleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_roles::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("role"))?;
        let mut active: sys_roles::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name.clone());
        }
        if data.code.is_some() {
            active.code = Set(data.code.clone());
        }
        if data.sort_order.is_some() {
            active.sort_order = Set(data.sort_order.map(|v| v as i64));
        }
        if let Some(v) = data.status {
            active.status = Set(role_status_to_str(v).to_string());
        }
        if data.description.is_some() {
            active.description = Set(data.description.clone());
        }
        if data.parent_id.is_some() {
            active.parent_id = Set(data.parent_id);
        }
        active.updated_at = Set(Some(store::now()));
        let txn = self.state.db.begin().await.map_err(db_status)?;
        active.update(&txn).await.map_err(db_status)?;
        // permissions 非空 = 重绑。
        if !data.permissions.is_empty() {
            rebind_permissions(&txn, req.id, &data.permissions).await?;
        }
        txn.commit().await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<DeleteRoleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let id = match req.query_by {
            Some(DeleteBy::Id(id)) => id,
            Some(DeleteBy::Code(code)) => {
                let row = sys_roles::Entity::find()
                    .filter(sys_roles::Column::Code.eq(code))
                    .one(&self.state.db)
                    .await
                    .map_err(db_status)?
                    .ok_or_else(|| not_found("role"))?;
                row.id
            }
            Some(DeleteBy::TenantId(_)) => {
                // 按租户批量删除走管理面专用收敛，不在单行 CRUD 面。
                return Err(bad("tenant-scope delete not supported here"));
            }
            None => return Err(bad("query_by required")),
        };
        // 软删除语义：绑定行随角色一并清理（参考 recycle-bin 语义在
        // Phase 3 补停置位）。
        // 软删除：置 deleted_at（权限绑定行保留——restore 后绑定即恢复）。
        let row = sys_roles::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("role"))?;
        let mut active: sys_roles::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.deleted_by = Set(None);
        active.status = Set("OFF".to_string());
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
    async fn list_role_api_endpoint_policies(
        &self,
        _request: Request<permission_v1::ListRoleApiEndpointPoliciesRequest>,
    ) -> Result<Response<permission_v1::ListRoleApiEndpointPoliciesResponse>, Status> {
        // 策略快照：角色 → 其权限点绑定的端点集（sys_permission_apis 按
        // (path, method) 存——端点删除/重建不影响策略有效性）。
        use store::entities::sys_permission_apis;
        let bindings = sys_role_permissions::Entity::find()
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let role_ids: Vec<i64> = bindings.iter().map(|b| b.role_id).collect();
        // 角色码映射（快照键 = 角色码——BFF 按 token 的 roc 匹配）。
        let mut role_codes: std::collections::HashMap<i64, String> =
            std::collections::HashMap::new();
        if !role_ids.is_empty() {
            for r in sys_roles::Entity::find()
                .filter(sys_roles::Column::Id.is_in(role_ids))
                .all(&self.state.db)
                .await
                .map_err(db_status)?
            {
                role_codes.insert(r.id, r.code.unwrap_or_default());
            }
        }
        // permission_id → 端点集。
        let mut permission_endpoints: std::collections::HashMap<
            i64,
            Vec<permission_v1::RoleApiEndpoint>,
        > = std::collections::HashMap::new();
        for api in sys_permission_apis::Entity::find()
            .all(&self.state.db)
            .await
            .map_err(db_status)?
        {
            let (Some(path), Some(method)) = (api.path, api.method) else {
                continue;
            };
            permission_endpoints
                .entry(api.permission_id)
                .or_default()
                .push(permission_v1::RoleApiEndpoint {
                    path,
                    method,
                    condition: None,
                    cache_ttl: None,
                });
        }
        // role_code(+tenant) → 聚合端点集。
        let mut policies: std::collections::HashMap<
            (String, Option<i64>),
            Vec<permission_v1::RoleApiEndpoint>,
        > = std::collections::HashMap::new();
        for b in &bindings {
            let Some(code) = role_codes.get(&b.role_id) else {
                continue;
            };
            let tenant = if code.starts_with("platform:") {
                Some(0)
            } else {
                b.tenant_id
            };
            let entry = policies.entry((code.clone(), tenant)).or_default();
            if let Some(eps) = permission_endpoints.get(&b.permission_id) {
                for e in eps {
                    if !entry
                        .iter()
                        .any(|x| x.path == e.path && x.method == e.method)
                    {
                        entry.push(e.clone());
                    }
                }
            }
        }
        let items = policies
            .into_iter()
            .map(
                |((role_code, tenant_id), endpoints)| permission_v1::RoleApiEndpointPolicy {
                    role_code,
                    tenant_id,
                    endpoints,
                },
            )
            .collect();
        Ok(Response::new(
            permission_v1::ListRoleApiEndpointPoliciesResponse {
                items,
                relation_tuples: Vec::new(),
            },
        ))
    }
}

/// 重绑角色的权限集合（delete-all + insert 的收敛写）。
async fn rebind_permissions<C>(txn: &C, role_id: i64, permission_ids: &[i64]) -> Result<(), Status>
where
    C: sea_orm::ConnectionTrait,
{
    sys_role_permissions::Entity::delete_many()
        .filter(sys_role_permissions::Column::RoleId.eq(role_id))
        .exec(txn)
        .await
        .map_err(db_status)?;
    for pid in permission_ids {
        let binding = sys_role_permissions::ActiveModel {
            tenant_id: Set(Some(0)),
            role_id: Set(role_id),
            permission_id: Set(*pid),
            status: Set("ON".to_string()),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        binding.insert(txn).await.map_err(db_status)?;
    }
    Ok(())
}
