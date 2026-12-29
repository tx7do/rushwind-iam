//! The api service (resource domain) — the endpoint registry
//! (sys_apis) CRUD plus `sync` (the BFF's contract-scan convergence:
//! delete-all + insert under one transaction).

use std::sync::Arc;

use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, Set, TransactionTrait,
};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::sys_apis;
use store::paging::fetch_paged;

use proto::proto::resource::service::v1 as resource_v1;
use resource_v1::api::Scope as ApiScope;
use resource_v1::{
    Api, CountApiResponse, CreateApiRequest, DeleteApiRequest, GetApiRequest, ListApiResponse,
    SyncApisRequest, UpdateApiRequest,
};

fn scope_to_str(v: i32) -> &'static str {
    ApiScope::try_from(v)
        .map(|s| s.as_str_name())
        .unwrap_or("ADMIN")
}

fn scope_from_str(s: &str) -> i32 {
    match s {
        "APP" => ApiScope::App as i32,
        _ => ApiScope::Admin as i32,
    }
}

pub fn api_proto(r: sys_apis::Model) -> Api {
    Api {
        id: Some(r.id),
        operation: r.operation,
        path: r.path,
        method: r.method,
        module: r.module,
        module_description: r.module_description,
        description: r.description,
        scope: r.scope.as_deref().map(scope_from_str),
        status: Some(if r.status == "OFF" { 0 } else { 1 }),
        created_by: r.created_by,
        updated_by: r.updated_by,
        deleted_by: r.deleted_by,
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
        deleted_at: r.deleted_at.and_then(crate::state::ts_to_proto),
    }
}

pub struct ApiService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl resource_v1::api_service_server::ApiService for ApiService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListApiResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_apis::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListApiResponse {
            items: rows.into_iter().map(api_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountApiResponse>, Status> {
        let total = sys_apis::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(CountApiResponse {
            count: total as i64,
        }))
    }

    async fn get(&self, request: Request<GetApiRequest>) -> Result<Response<Api>, Status> {
        let req = request.into_inner();
        let Some(resource_v1::get_api_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        let row = sys_apis::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("api"))?;
        Ok(Response::new(api_proto(row)))
    }

    async fn create(
        &self,
        request: Request<CreateApiRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = api_active(&data);
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<UpdateApiRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_apis::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("api"))?;
        let mut active: sys_apis::ActiveModel = row.into();
        if data.operation.is_some() {
            active.operation = Set(data.operation);
        }
        if data.path.is_some() {
            active.path = Set(data.path);
        }
        if data.method.is_some() {
            active.method = Set(data.method);
        }
        if data.module.is_some() {
            active.module = Set(data.module);
        }
        if data.module_description.is_some() {
            active.module_description = Set(data.module_description);
        }
        if data.description.is_some() {
            active.description = Set(data.description);
        }
        if data.scope.is_some() {
            active.scope = Set(data.scope.map(scope_to_str).map(str::to_string));
        }
        if data.status.is_some() {
            active.status = Set(if data.status == Some(0) { "OFF" } else { "ON" }.to_string());
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<DeleteApiRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(resource_v1::delete_api_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        sys_apis::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn sync_apis(
        &self,
        request: Request<SyncApisRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        // 契约扫描收敛：delete-all + insert（一个事务）。调用方（admin BFF
        // 装配期/契约同步后）携带全量端点集；同时收敛模板权限的端点绑定
        // （platform:admin = 全集；tenant_manager = 全集 − 平台黑名单，
        // 见 seed::TENANT_MANAGER_DENIED_PREFIXES）。
        let req = request.into_inner();
        let apis = req.apis;
        let txn = self.state.db.begin().await.map_err(db_status)?;
        sys_apis::Entity::delete_many()
            .exec(&txn)
            .await
            .map_err(db_status)?;
        let mut endpoints: Vec<(String, String)> = Vec::with_capacity(apis.len());
        for api in &apis {
            let active = sys_apis::ActiveModel {
                operation: Set(api.operation.clone()),
                path: Set(api.path.clone()),
                method: Set(api.method.clone()),
                module: Set(api.module.clone()),
                module_description: Set(api.module_description.clone()),
                description: Set(api.description.clone()),
                scope: Set(api.scope.map(scope_to_str).map(str::to_string)),
                status: Set(if api.status == Some(0) { "OFF" } else { "ON" }.to_string()),
                created_at: Set(Some(store::now())),
                updated_at: Set(Some(store::now())),
                ..Default::default()
            };
            active.insert(&txn).await.map_err(db_status)?;
            // 契约注解保证 path/method 非空（BFF 语料生成面）。
            if let (Some(path), Some(method)) = (api.path.as_ref(), api.method.as_ref()) {
                endpoints.push((path.clone(), method.clone()));
            }
        }
        // 同步即收敛：模板权限的端点绑定刷新到语义化全集——
        // platform:admin = 全部端点；tenant_manager = 全集 − 平台黑名单。
        converge_template_bindings(&txn, &endpoints).await?;
        txn.commit().await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

/// 模板权限端点绑定收敛（Go SyncApis 的 createDefaultPermissions 对齐）。
/// 幂等：先删两模板权限的旧绑定再插全集/黑名单扣减集。
async fn converge_template_bindings<C>(
    txn: &C,
    endpoints: &[(String, String)],
) -> Result<(), Status>
where
    C: sea_orm::ConnectionTrait,
{
    use std::collections::BTreeSet;
    use store::entities::{sys_permission_apis, sys_permissions};

    let templates = [("sys:platform_admin", false), ("sys:tenant_manager", true)];
    for (code, denied_filtered) in templates {
        let Some(permission) = sys_permissions::Entity::find()
            .filter(sys_permissions::Column::Code.eq(code))
            .one(txn)
            .await
            .map_err(db_status)?
        else {
            continue;
        };
        sys_permission_apis::Entity::delete_many()
            .filter(sys_permission_apis::Column::PermissionId.eq(permission.id))
            .exec(txn)
            .await
            .map_err(db_status)?;
        let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
        for (path, method) in endpoints {
            if denied_filtered && crate::service::seed::is_tenant_manager_denied_path(path) {
                continue;
            }
            if seen.insert((path.clone(), method.clone())) {
                let binding = sys_permission_apis::ActiveModel {
                    permission_id: Set(permission.id),
                    path: Set(Some(path.clone())),
                    method: Set(Some(method.clone())),
                    created_at: Set(Some(store::now())),
                    ..Default::default()
                };
                binding.insert(txn).await.map_err(db_status)?;
            }
        }
    }
    Ok(())
}

fn api_active(data: &Api) -> sys_apis::ActiveModel {
    sys_apis::ActiveModel {
        operation: Set(data.operation.clone()),
        path: Set(data.path.clone()),
        method: Set(data.method.clone()),
        module: Set(data.module.clone()),
        module_description: Set(data.module_description.clone()),
        description: Set(data.description.clone()),
        scope: Set(data.scope.map(scope_to_str).map(str::to_string)),
        status: Set(if data.status == Some(0) { "OFF" } else { "ON" }.to_string()),
        created_at: Set(Some(store::now())),
        updated_at: Set(Some(store::now())),
        ..Default::default()
    }
}
