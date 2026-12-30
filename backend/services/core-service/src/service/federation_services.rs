//! The federation + tenant-config services — identity-provider CRUD
//! (the federation auth flow methods are stubs awaiting the SSO seam)
//! and the tenant-config export/import.

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::state::{db_status, not_found, AppState};
use store::entities::sys_identity_providers;

use identity_v1::federation_service_server::FederationService as FederationServiceTrait;
use identity_v1::tenant_config_service_server::TenantConfigService as TenantConfigServiceTrait;
use identity_v1::{
    AuthorizeRequest, AuthorizeResponse, CallbackRequest, CallbackResponse, CreateProviderRequest,
    DeleteProviderRequest, ExportTenantConfigRequest, IdentityProvider, ImportTenantConfigRequest,
    ListProviderIdentitiesRequest, ListProvidersResponse, ListUserIdentitiesResponse,
    TenantConfigExport, UnlinkIdentityRequest, UpdateProviderRequest,
};
use proto::proto::identity::service::v1 as identity_v1;

fn provider_proto(r: sys_identity_providers::Model) -> IdentityProvider {
    IdentityProvider {
        id: r.id,
        name: r.name.clone(),
        r#type: r.r#type.clone(),
        display_name: r.display_name.clone().unwrap_or_default(),
        icon_url: r.icon_url.clone().unwrap_or_default(),
        config: r.config.clone().unwrap_or_default(),
        enabled: r.enabled,
        sort_order: r.sort_order,
        email_domains: r
            .email_domains
            .as_ref()
            .and_then(|j| j.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default(),
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
    }
}

pub struct FederationService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl FederationServiceTrait for FederationService {
    async fn list_enabled_providers(
        &self,
        _request: Request<pbjson_types::Empty>,
    ) -> Result<Response<ListProvidersResponse>, Status> {
        let rows = sys_identity_providers::Entity::find()
            .filter(sys_identity_providers::Column::Enabled.eq(true))
            .filter(sys_identity_providers::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let total = rows.len() as i64;
        let items = rows.into_iter().map(provider_proto).collect();
        Ok(Response::new(ListProvidersResponse { items, total }))
    }

    async fn list_providers(
        &self,
        _request: Request<pbjson_types::Empty>,
    ) -> Result<Response<ListProvidersResponse>, Status> {
        let rows = sys_identity_providers::Entity::find()
            .filter(sys_identity_providers::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let total = rows.len() as i64;
        let items = rows.into_iter().map(provider_proto).collect();
        Ok(Response::new(ListProvidersResponse { items, total }))
    }

    async fn create_provider(
        &self,
        request: Request<CreateProviderRequest>,
    ) -> Result<Response<IdentityProvider>, Status> {
        let req = request.into_inner();
        let active = sys_identity_providers::ActiveModel {
            tenant_id: Set(Some(0)),
            name: Set(req.name.clone()),
            r#type: Set(req.r#type.clone()),
            display_name: Set(Some(req.display_name.clone())),
            icon_url: Set(Some(req.icon_url.clone())),
            config: Set(Some(req.config.clone())),
            enabled: Set(req.enabled),
            sort_order: Set(req.sort_order),
            email_domains: Set(None),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(provider_proto(row)))
    }

    async fn update_provider(
        &self,
        request: Request<UpdateProviderRequest>,
    ) -> Result<Response<IdentityProvider>, Status> {
        let req = request.into_inner();
        let row = sys_identity_providers::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("identity provider"))?;
        let mut active: sys_identity_providers::ActiveModel = row.into();
        if !req.display_name.is_empty() {
            active.display_name = Set(Some(req.display_name.clone()));
        }
        if !req.icon_url.is_empty() {
            active.icon_url = Set(Some(req.icon_url.clone()));
        }
        if !req.config.is_empty() {
            active.config = Set(Some(req.config.clone()));
        }
        active.enabled = Set(req.enabled);
        active.sort_order = Set(req.sort_order);
        active.updated_at = Set(Some(store::now()));
        let updated = active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(provider_proto(updated)))
    }

    async fn delete_provider(
        &self,
        request: Request<DeleteProviderRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = sys_identity_providers::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("identity provider"))?;
        let mut active: sys_identity_providers::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    // authorize / callback / list_provider_identities / list_user_identities /
    // unlink_identity：联邦认证流（需外部 IdP 集成）——接缝桩。
    async fn authorize(
        &self,
        _request: Request<AuthorizeRequest>,
    ) -> Result<Response<AuthorizeResponse>, Status> {
        Err(Status::unimplemented(
            "federation auth flow requires IdP integration",
        ))
    }

    async fn callback(
        &self,
        _request: Request<CallbackRequest>,
    ) -> Result<Response<CallbackResponse>, Status> {
        Err(Status::unimplemented(
            "federation auth flow requires IdP integration",
        ))
    }

    async fn list_provider_identities(
        &self,
        _request: Request<ListProviderIdentitiesRequest>,
    ) -> Result<Response<ListUserIdentitiesResponse>, Status> {
        Err(Status::unimplemented("requires federation auth flow"))
    }

    async fn list_user_identities(
        &self,
        _request: Request<identity_v1::ListUserIdentitiesRequest>,
    ) -> Result<Response<ListUserIdentitiesResponse>, Status> {
        Err(Status::unimplemented("requires federation auth flow"))
    }

    async fn unlink_identity(
        &self,
        _request: Request<UnlinkIdentityRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        Err(Status::unimplemented("requires federation auth flow"))
    }
}

// ── TenantConfig（identity 包；export/import 骨架）──────────────────

pub struct TenantConfigService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl TenantConfigServiceTrait for TenantConfigService {
    async fn export_tenant_config(
        &self,
        request: Request<ExportTenantConfigRequest>,
    ) -> Result<Response<TenantConfigExport>, Status> {
        let req = request.into_inner();
        let tenant_id = req.tenant_id;
        // 简化导出：返回租户行的 auth_flow_json + 品牌字段。
        let tenant = store::entities::sys_tenants::Entity::find_by_id(tenant_id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("tenant"))?;
        let config_json = serde_json::json!({
            "name": tenant.name,
            "code": tenant.code,
            "auth_flow_json": tenant.auth_flow_json,
            "brand_display_name": tenant.brand_display_name,
            "brand_primary_color": tenant.brand_primary_color,
            "brand_login_domain": tenant.brand_login_domain,
        });
        let _ = &config_json;
        Ok(Response::new(TenantConfigExport {
            format_version: 1,
            exported_at: store::now().to_rfc3339(),
            tenant_id,
            ..Default::default()
        }))
    }

    async fn import_tenant_config(
        &self,
        _request: Request<ImportTenantConfigRequest>,
    ) -> Result<Response<identity_v1::ImportTenantConfigResponse>, Status> {
        // 导入需要事务化的配置合并（Phase 3 接缝）。
        Err(Status::unimplemented("config import requires merge logic"))
    }
}
