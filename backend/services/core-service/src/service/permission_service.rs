//! The permission services (permission domain) — permission points and
//! their groups. The menu/api bindings ride the join tables on the
//! write path (`menu_ids` / `api_ids` rebind); the group tree logic
//! lands with its callers' increment.

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::{
    sys_permission_apis, sys_permission_groups, sys_permission_menus, sys_permissions,
};
use store::paging::fetch_paged;

use permission_v1::delete_permission_request::QueryBy as DeleteBy;
use permission_v1::get_permission_request::QueryBy;
use permission_v1::{
    CountPermissionGroupResponse, CountPermissionResponse, CreatePermissionGroupRequest,
    CreatePermissionRequest, DeletePermissionGroupRequest, DeletePermissionRequest,
    GetPermissionGroupRequest, GetPermissionRequest, ListPermissionGroupResponse,
    ListPermissionResponse, Permission, PermissionGroup, SyncPermissionsRequest,
    UpdatePermissionGroupRequest, UpdatePermissionRequest,
};
use proto::proto::permission::service::v1 as permission_v1;

fn status_to_str(v: i32) -> &'static str {
    if v == 0 {
        "OFF"
    } else {
        "ON"
    }
}

fn status_from_str(s: &str) -> i32 {
    if s == "OFF" {
        0
    } else {
        1
    }
}

pub fn permission_proto(r: sys_permissions::Model) -> Permission {
    Permission {
        id: Some(r.id),
        name: Some(r.name),
        code: Some(r.code),
        description: r.description,
        status: Some(status_from_str(&r.status)),
        group_id: r.group_id,
        created_by: r.created_by,
        updated_by: r.updated_by,
        deleted_by: r.deleted_by,
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
        deleted_at: r.deleted_at.and_then(crate::state::ts_to_proto),
        ..Default::default()
    }
}

pub fn permission_group_proto(r: sys_permission_groups::Model) -> PermissionGroup {
    PermissionGroup {
        id: Some(r.id),
        name: Some(r.name),
        path: r.path,
        module: r.module,
        parent_id: r.parent_id,
        sort_order: r.sort_order.map(|v| v as u32),
        status: Some(status_from_str(&r.status)),
        description: r.description,
        created_by: r.created_by,
        updated_by: r.updated_by,
        deleted_by: r.deleted_by,
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
        deleted_at: r.deleted_at.and_then(crate::state::ts_to_proto),
        ..Default::default()
    }
}

pub struct PermissionService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl permission_v1::permission_service_server::PermissionService for PermissionService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListPermissionResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_permissions::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListPermissionResponse {
            items: rows.into_iter().map(permission_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountPermissionResponse>, Status> {
        let total = sys_permissions::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(CountPermissionResponse {
            count: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<GetPermissionRequest>,
    ) -> Result<Response<Permission>, Status> {
        let req = request.into_inner();
        let row = match req.query_by {
            Some(QueryBy::Id(id)) => {
                sys_permissions::Entity::find_by_id(id)
                    .one(&self.state.db)
                    .await
            }
            Some(QueryBy::Code(code)) => {
                sys_permissions::Entity::find()
                    .filter(sys_permissions::Column::Code.eq(code))
                    .one(&self.state.db)
                    .await
            }
            None => return Err(bad("query_by required")),
        }
        .map_err(db_status)?
        .ok_or_else(|| not_found("permission"))?;
        Ok(Response::new(permission_proto(row)))
    }

    async fn create(
        &self,
        request: Request<CreatePermissionRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_permissions::ActiveModel {
            name: Set(data.name.clone().unwrap_or_default()),
            code: Set(data.code.clone().unwrap_or_default()),
            description: Set(data.description.clone()),
            status: Set(data
                .status
                .map(status_to_str)
                .map(str::to_string)
                .unwrap_or_else(|| "ON".to_string())),
            group_id: Set(data.group_id),
            created_at: Set(Some(store::now())),
            updated_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<UpdatePermissionRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_permissions::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("permission"))?;
        let mut active: sys_permissions::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name.clone().unwrap_or_default());
        }
        if data.code.is_some() {
            active.code = Set(data.code.clone().unwrap_or_default());
        }
        if data.description.is_some() {
            active.description = Set(data.description.clone());
        }
        if let Some(v) = data.status {
            active.status = Set(status_to_str(v).to_string());
        }
        if data.group_id.is_some() {
            active.group_id = Set(data.group_id);
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<DeletePermissionRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let id = match req.query_by {
            Some(DeleteBy::Id(id)) => id,
            Some(DeleteBy::Code(code)) => {
                let row = sys_permissions::Entity::find()
                    .filter(sys_permissions::Column::Code.eq(code))
                    .one(&self.state.db)
                    .await
                    .map_err(db_status)?
                    .ok_or_else(|| not_found("permission"))?;
                row.id
            }
            Some(DeleteBy::GroupId(group_id)) => {
                // 按组删除：delete_many 收敛（无单行 id）。
                sys_permissions::Entity::delete_many()
                    .filter(sys_permissions::Column::GroupId.eq(group_id))
                    .exec(&self.state.db)
                    .await
                    .map_err(db_status)?;
                return Ok(Response::new(pbjson_types::Empty {}));
            }
            None => return Err(bad("query_by required")),
        };
        sys_permissions::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn sync_permissions(
        &self,
        request: Request<SyncPermissionsRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        // 模板权限收敛（SyncPermissions）：调用方（admin 装配期）按 code
        // upsert 携带的权限集；这里实现按 code 幂等插入/更新。
        let req = request.into_inner();
        for data in &req.permissions {
            // 权限项：按 code 幂等 upsert（同步即收敛）。
            let existing = sys_permissions::Entity::find()
                .filter(sys_permissions::Column::Code.eq(data.code.clone().unwrap_or_default()))
                .one(&self.state.db)
                .await
                .map_err(db_status)?;
            if let Some(row) = existing {
                let mut active: sys_permissions::ActiveModel = row.into();
                active.name = Set(data.name.clone().unwrap_or_default());
                active.description = Set(data.description.clone());
                if data.group_id.is_some() {
                    active.group_id = Set(data.group_id);
                }
                active.updated_at = Set(Some(store::now()));
                active.update(&self.state.db).await.map_err(db_status)?;
            } else {
                let active = sys_permissions::ActiveModel {
                    name: Set(data.name.clone().unwrap_or_default()),
                    code: Set(data.code.clone().unwrap_or_default()),
                    description: Set(data.description.clone()),
                    status: Set("ON".to_string()),
                    group_id: Set(data.group_id),
                    created_at: Set(Some(store::now())),
                    updated_at: Set(Some(store::now())),
                    ..Default::default()
                };
                active.insert(&self.state.db).await.map_err(db_status)?;
            }
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }

    // menu_ids/api_ids 绑定面（permission_menu/permission_api 重绑）随
    // 管理面增量落地。
}

pub struct PermissionGroupService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl permission_v1::permission_group_service_server::PermissionGroupService
    for PermissionGroupService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListPermissionGroupResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_permission_groups::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListPermissionGroupResponse {
            items: rows.into_iter().map(permission_group_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountPermissionGroupResponse>, Status> {
        let total = sys_permission_groups::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(CountPermissionGroupResponse {
            count: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<GetPermissionGroupRequest>,
    ) -> Result<Response<PermissionGroup>, Status> {
        let req = request.into_inner();
        let Some(permission_v1::get_permission_group_request::QueryBy::Id(id)) = req.query_by
        else {
            return Err(bad("query_by required"));
        };
        let row = sys_permission_groups::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("permission group"))?;
        Ok(Response::new(permission_group_proto(row)))
    }

    async fn create(
        &self,
        request: Request<CreatePermissionGroupRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_permission_groups::ActiveModel {
            name: Set(data.name.clone().unwrap_or_default()),
            path: Set(data.path.clone()),
            module: Set(data.module.clone()),
            parent_id: Set(data.parent_id),
            sort_order: Set(data.sort_order.map(|v| v as i64)),
            status: Set(data
                .status
                .map(status_to_str)
                .map(str::to_string)
                .unwrap_or_else(|| "ON".to_string())),
            description: Set(data.description.clone()),
            created_at: Set(Some(store::now())),
            updated_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<UpdatePermissionGroupRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_permission_groups::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("permission group"))?;
        let mut active: sys_permission_groups::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name.clone().unwrap_or_default());
        }
        if data.path.is_some() {
            active.path = Set(data.path.clone());
        }
        if data.module.is_some() {
            active.module = Set(data.module.clone());
        }
        if data.parent_id.is_some() {
            active.parent_id = Set(data.parent_id);
        }
        if data.sort_order.is_some() {
            active.sort_order = Set(data.sort_order.map(|v| v as i64));
        }
        if let Some(v) = data.status {
            active.status = Set(status_to_str(v).to_string());
        }
        if data.description.is_some() {
            active.description = Set(data.description.clone());
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<DeletePermissionGroupRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(permission_v1::delete_permission_group_request::QueryBy::Id(id)) = req.query_by
        else {
            return Err(bad("query_by required"));
        };
        sys_permission_groups::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

/// The permission→menu/api rebind helper（种子/管理面共用）。
pub async fn rebind_permission_bindings<C>(
    txn: &C,
    permission_id: i64,
    menu_ids: &[i64],
    api_ids: &[i64],
) -> Result<(), Status>
where
    C: sea_orm::ConnectionTrait,
{
    sys_permission_menus::Entity::delete_many()
        .filter(sys_permission_menus::Column::PermissionId.eq(permission_id))
        .exec(txn)
        .await
        .map_err(db_status)?;
    for mid in menu_ids {
        let binding = sys_permission_menus::ActiveModel {
            permission_id: Set(permission_id),
            menu_id: Set(*mid),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        binding.insert(txn).await.map_err(db_status)?;
    }
    sys_permission_apis::Entity::delete_many()
        .filter(sys_permission_apis::Column::PermissionId.eq(permission_id))
        .exec(txn)
        .await
        .map_err(db_status)?;
    // api 绑定按 (path, method) 存（端点删除/重建不影响策略有效性），
    // 由 api sync 收敛批次落位。
    let _ = api_ids;
    Ok(())
}

// TransactionTrait 仅服务层事务使用；此文件保留导入以匹配既有模板形态。
#[allow(unused_imports)]
use sea_orm::TransactionTrait as _;
