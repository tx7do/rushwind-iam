//! The tenant service (identity domain) — the reference's
//! tenant_service.go CRUD face. Branding/subscription columns ride the
//! same row; `GetBranding` (the login page's anonymous fetch) and the
//! with-admin creation flow land with their callers.

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::sys_tenants;
use store::paging::fetch_paged;

use identity_v1::delete_tenant_request::QueryBy as DeleteBy;
use identity_v1::get_tenant_request::QueryBy;
use identity_v1::tenant::Status as TenantStatus;
use identity_v1::tenant::Type as TenantType;
use identity_v1::{
    CountTenantResponse, CreateTenantRequest, DeleteTenantRequest, GetTenantRequest,
    ListTenantResponse, Tenant, TenantExistsRequest, TenantExistsResponse, UpdateTenantRequest,
};
use proto::proto::identity::service::v1 as identity_v1;

fn tenant_status_to_str(v: i32) -> &'static str {
    TenantStatus::try_from(v)
        .map(|s| s.as_str_name())
        .unwrap_or("ON")
}

fn tenant_status_from_str(s: &str) -> i32 {
    match s {
        "OFF" => TenantStatus::Off as i32,
        "EXPIRED" => TenantStatus::Expired as i32,
        "FREEZE" => TenantStatus::Freeze as i32,
        _ => TenantStatus::On as i32,
    }
}

fn tenant_type_to_str(v: i32) -> &'static str {
    TenantType::try_from(v)
        .map(|t| t.as_str_name())
        .unwrap_or("TENANT_TYPE_UNSPECIFIED")
}

fn tenant_type_from_str(s: &str) -> i32 {
    match s {
        "TRIAL" => TenantType::Trial as i32,
        "PAID" => TenantType::Paid as i32,
        "INTERNAL" => TenantType::Internal as i32,
        "PARTNER" => TenantType::Partner as i32,
        "CUSTOM" => TenantType::Custom as i32,
        _ => TenantType::TenantTypeUnspecified as i32,
    }
}

fn tenant_proto(r: sys_tenants::Model) -> Tenant {
    Tenant {
        id: Some(r.id),
        name: r.name,
        code: r.code,
        domain: r.domain,
        logo_url: r.logo_url,
        industry: r.industry,
        r#type: r.r#type.as_deref().map(tenant_type_from_str),
        remark: r.remark,
        admin_user_id: r.admin_user_id,
        brand_display_name: r.brand_display_name,
        brand_primary_color: r.brand_primary_color,
        brand_login_domain: r.brand_login_domain,
        auth_flow_json: r.auth_flow_json,
        subscription_at: r.subscription_at.and_then(crate::state::ts_to_proto),
        unsubscribe_at: r.unsubscribe_at.and_then(crate::state::ts_to_proto),
        expired_at: r.expired_at.and_then(crate::state::ts_to_proto),
        subscription_plan: r.subscription_plan,
        status: r.status.as_deref().map(tenant_status_from_str),
        created_by: r.created_by,
        updated_by: r.updated_by,
        deleted_by: r.deleted_by,
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
        deleted_at: r.deleted_at.and_then(crate::state::ts_to_proto),
        ..Default::default()
    }
}

pub struct TenantService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl identity_v1::tenant_service_server::TenantService for TenantService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListTenantResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_tenants::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListTenantResponse {
            items: rows.into_iter().map(tenant_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountTenantResponse>, Status> {
        let total = sys_tenants::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(CountTenantResponse {
            count: total as i64,
        }))
    }

    async fn get(&self, request: Request<GetTenantRequest>) -> Result<Response<Tenant>, Status> {
        let req = request.into_inner();
        let row = match req.query_by {
            Some(QueryBy::Id(id)) => {
                sys_tenants::Entity::find_by_id(id)
                    .one(&self.state.db)
                    .await
            }
            Some(QueryBy::Code(code)) => {
                sys_tenants::Entity::find()
                    .filter(sys_tenants::Column::Code.eq(code))
                    .one(&self.state.db)
                    .await
            }
            Some(QueryBy::Name(name)) => {
                sys_tenants::Entity::find()
                    .filter(sys_tenants::Column::Name.eq(name))
                    .one(&self.state.db)
                    .await
            }
            None => return Err(bad("query_by required")),
        }
        .map_err(db_status)?
        .ok_or_else(|| not_found("tenant"))?;
        Ok(Response::new(tenant_proto(row)))
    }

    async fn create(
        &self,
        request: Request<CreateTenantRequest>,
    ) -> Result<Response<Tenant>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = tenant_active(&data);
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        crate::service::hook_engine::emit(&self.state, "tenant.created", row.id, 0, row.id);
        Ok(Response::new(tenant_proto(row)))
    }

    // create_tenant_with_admin_user / assign_tenant_admin：事务化建租户 +
    // 管理员 + 绑定，随管理面聚合批次落地（默认桩 Unimplemented）。

    async fn update(
        &self,
        request: Request<UpdateTenantRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_tenants::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("tenant"))?;
        let mut active: sys_tenants::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name);
        }
        if data.code.is_some() {
            active.code = Set(data.code);
        }
        if data.domain.is_some() {
            active.domain = Set(data.domain);
        }
        if data.logo_url.is_some() {
            active.logo_url = Set(data.logo_url);
        }
        if data.industry.is_some() {
            active.industry = Set(data.industry);
        }
        if data.r#type.is_some() {
            active.r#type = Set(data.r#type.map(tenant_type_to_str).map(str::to_string));
        }
        if data.remark.is_some() {
            active.remark = Set(data.remark);
        }
        if data.admin_user_id.is_some() {
            active.admin_user_id = Set(data.admin_user_id);
        }
        if data.brand_display_name.is_some() {
            active.brand_display_name = Set(data.brand_display_name);
        }
        if data.brand_primary_color.is_some() {
            active.brand_primary_color = Set(data.brand_primary_color);
        }
        if data.brand_login_domain.is_some() {
            active.brand_login_domain = Set(data.brand_login_domain);
        }
        if data.auth_flow_json.is_some() {
            active.auth_flow_json = Set(data.auth_flow_json);
        }
        if data.subscription_plan.is_some() {
            active.subscription_plan = Set(data.subscription_plan);
        }
        if data.subscription_at.is_some() {
            active.subscription_at = Set(data
                .subscription_at
                .as_ref()
                .and_then(crate::state::ts_from_proto));
        }
        if data.unsubscribe_at.is_some() {
            active.unsubscribe_at = Set(data
                .unsubscribe_at
                .as_ref()
                .and_then(crate::state::ts_from_proto));
        }
        if data.expired_at.is_some() {
            active.expired_at = Set(data
                .expired_at
                .as_ref()
                .and_then(crate::state::ts_from_proto));
        }
        if data.status.is_some() {
            active.status = Set(data.status.map(tenant_status_to_str).map(str::to_string));
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<DeleteTenantRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let id = match req.query_by {
            Some(DeleteBy::Id(id)) => id,
            Some(DeleteBy::Code(code)) => {
                let row = sys_tenants::Entity::find()
                    .filter(sys_tenants::Column::Code.eq(code))
                    .one(&self.state.db)
                    .await
                    .map_err(db_status)?
                    .ok_or_else(|| not_found("tenant"))?;
                row.id
            }
            None => return Err(bad("query_by required")),
        };
        // 软删除：置 deleted_at。
        let row = sys_tenants::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("tenant"))?;
        let mut active: sys_tenants::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.deleted_by = Set(None);
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn tenant_exists(
        &self,
        request: Request<TenantExistsRequest>,
    ) -> Result<Response<TenantExistsResponse>, Status> {
        let req = request.into_inner();
        let mut any = false;
        let mut cond = sea_orm::Condition::all();
        if !req.name.is_empty() {
            cond = cond.add(sys_tenants::Column::Name.eq(req.name.clone()));
            any = true;
        }
        if !req.code.is_empty() {
            cond = cond.add(sys_tenants::Column::Code.eq(req.code.clone()));
            any = true;
        }
        if !any {
            return Err(bad("name/code required"));
        }
        let exists = sys_tenants::Entity::find()
            .filter(cond)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .is_some();
        Ok(Response::new(TenantExistsResponse { exist: exists }))
    }
}

fn tenant_active(data: &Tenant) -> sys_tenants::ActiveModel {
    sys_tenants::ActiveModel {
        name: Set(data.name.clone()),
        code: Set(data.code.clone()),
        domain: Set(data.domain.clone()),
        logo_url: Set(data.logo_url.clone()),
        industry: Set(data.industry.clone()),
        r#type: Set(data.r#type.map(tenant_type_to_str).map(str::to_string)),
        remark: Set(data.remark.clone()),
        admin_user_id: Set(data.admin_user_id),
        brand_display_name: Set(data.brand_display_name.clone()),
        brand_primary_color: Set(data.brand_primary_color.clone()),
        brand_login_domain: Set(data.brand_login_domain.clone()),
        auth_flow_json: Set(data.auth_flow_json.clone()),
        status: Set(data
            .status
            .map(tenant_status_to_str)
            .map(str::to_string)
            .or_else(|| Some("ON".to_string()))),
        created_at: Set(Some(store::now())),
        updated_at: Set(Some(store::now())),
        ..Default::default()
    }
}
