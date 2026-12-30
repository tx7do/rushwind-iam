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

// ── TenantConfig（identity 包；export/import）───────────────────────

use sea_orm::TransactionTrait;
use store::entities::{iam_applications, sys_org_units, sys_positions, sys_roles};

pub struct TenantConfigService {
    pub state: Arc<AppState>,
}

fn ts_str(v: Option<String>) -> String {
    v.unwrap_or_default()
}

#[async_trait::async_trait]
impl TenantConfigServiceTrait for TenantConfigService {
    async fn export_tenant_config(
        &self,
        request: Request<ExportTenantConfigRequest>,
    ) -> Result<Response<TenantConfigExport>, Status> {
        let req = request.into_inner();
        let tenant_id = req.tenant_id;
        let tenant = store::entities::sys_tenants::Entity::find_by_id(tenant_id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("tenant"))?;
        let tenant_snap = identity_v1::TenantSnapshot {
            id: tenant.id,
            code: ts_str(tenant.code),
            name: ts_str(tenant.name),
            status: ts_str(tenant.status),
            logo_url: ts_str(tenant.logo_url),
            brand_display_name: ts_str(tenant.brand_display_name),
            brand_primary_color: ts_str(tenant.brand_primary_color),
            brand_login_domain: ts_str(tenant.brand_login_domain),
            remark: ts_str(tenant.remark),
            auth_flow_json: ts_str(tenant.auth_flow_json),
        };
        // 角色 / 应用 / 身份源 / 组织 / 岗位（租户域快照）
        let roles = sys_roles::Entity::find()
            .filter(sys_roles::Column::TenantId.eq(tenant_id))
            .filter(sys_roles::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let role_snaps = roles
            .into_iter()
            .map(|r| identity_v1::RoleExport {
                id: r.id,
                code: ts_str(r.code),
                name: ts_str(r.name),
                description: ts_str(r.description),
                r#type: "TENANT".to_string(),
                status: r.status,
                parent_code: String::new(),
                permission_codes: Vec::new(),
            })
            .collect();
        let apps = iam_applications::Entity::find()
            .filter(iam_applications::Column::TenantId.eq(tenant_id))
            .filter(iam_applications::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let app_snaps = apps
            .into_iter()
            .map(|a| identity_v1::ApplicationExport {
                client_id: a.client_id,
                name: a.name,
                logo_url: ts_str(a.logo_url),
                description: ts_str(a.description),
                status: a.status,
                has_client_secret: a.client_secret_hash.is_some(),
                backchannel_logout_uri: a.backchannel_logout_uri,
                frontchannel_logout_uri: a.frontchannel_logout_uri,
                remark: ts_str(a.remark),
                custom_claims_json: ts_str(a.custom_claims_json),
                saml_config_json: ts_str(a.saml_config_json),
                grant_types: Vec::new(),
                redirect_uris: Vec::new(),
                scopes: Vec::new(),
            })
            .collect();
        let idps = sys_identity_providers::Entity::find()
            .filter(sys_identity_providers::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let idp_snaps = idps
            .into_iter()
            .map(|p| identity_v1::IdentityProviderExport {
                name: p.name,
                r#type: p.r#type,
                display_name: ts_str(p.display_name),
                icon_url: ts_str(p.icon_url),
                // include_secrets=false 时配置掩码（不出域）。
                config: if req.include_secrets {
                    ts_str(p.config)
                } else {
                    String::new()
                },
                config_masked: !req.include_secrets,
                enabled: p.enabled,
                sort_order: p.sort_order,
                email_domains: Vec::new(),
            })
            .collect();
        let orgs = sys_org_units::Entity::find()
            .filter(sys_org_units::Column::TenantId.eq(tenant_id))
            .filter(sys_org_units::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let org_snaps = orgs
            .into_iter()
            .map(|o| identity_v1::OrgUnitSnapshot {
                id: o.id,
                parent_id: o.parent_id.unwrap_or(0),
                code: ts_str(o.code),
                name: o.name,
                sort_order: o.sort_order.unwrap_or(0) as i32,
                status: o.status,
                r#type: String::new(),
            })
            .collect();
        let positions = sys_positions::Entity::find()
            .filter(sys_positions::Column::TenantId.eq(tenant_id))
            .filter(sys_positions::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let pos_snaps = positions
            .into_iter()
            .map(|p| identity_v1::PositionSnapshot {
                id: p.id,
                code: p.code,
                name: p.name,
                sort_order: p.sort_order.unwrap_or(0) as i32,
                status: p.status,
            })
            .collect();
        Ok(Response::new(TenantConfigExport {
            format_version: 1,
            exported_at: store::now().to_rfc3339(),
            tenant_id,
            tenant: Some(tenant_snap),
            org_units: org_snaps,
            positions: pos_snaps,
            roles: role_snaps,
            applications: app_snaps,
            identity_providers: idp_snaps,
        }))
    }

    async fn import_tenant_config(
        &self,
        request: Request<ImportTenantConfigRequest>,
    ) -> Result<Response<identity_v1::ImportTenantConfigResponse>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(Status::invalid_argument("data required"));
        };
        let tenant_id = data.tenant_id;
        // 事务化合并：角色按 code、应用按 client_id、身份源按 name
        // upsert（dry_run 只清点不落库——回滚事务）。
        let txn = self.state.db.begin().await.map_err(db_status)?;
        let mut resp = identity_v1::ImportTenantConfigResponse {
            dry_run: req.dry_run,
            ..Default::default()
        };
        for role in &data.roles {
            if role.code.is_empty() {
                continue;
            }
            let existing = sys_roles::Entity::find()
                .filter(sys_roles::Column::TenantId.eq(tenant_id))
                .filter(sys_roles::Column::Code.eq(&role.code))
                .filter(sys_roles::Column::DeletedAt.is_null())
                .one(&txn)
                .await
                .map_err(db_status)?;
            if let Some(row) = existing {
                if !req.dry_run {
                    let mut active: sys_roles::ActiveModel = row.into();
                    active.name = Set(Some(role.name.clone()));
                    active.description = Set(Some(role.description.clone()));
                    active.status = Set(role.status.clone());
                    active.updated_at = Set(Some(store::now()));
                    active.update(&txn).await.map_err(db_status)?;
                }
                resp.roles_updated += 1;
            } else {
                if !req.dry_run {
                    let active = sys_roles::ActiveModel {
                        tenant_id: Set(Some(tenant_id)),
                        code: Set(Some(role.code.clone())),
                        name: Set(Some(role.name.clone())),
                        description: Set(Some(role.description.clone())),
                        status: Set(role.status.clone()),
                        created_at: Set(Some(store::now())),
                        ..Default::default()
                    };
                    active.insert(&txn).await.map_err(db_status)?;
                }
                resp.roles_created += 1;
            }
        }
        for app in &data.applications {
            let existing = iam_applications::Entity::find()
                .filter(iam_applications::Column::TenantId.eq(tenant_id))
                .filter(iam_applications::Column::ClientId.eq(&app.client_id))
                .filter(iam_applications::Column::DeletedAt.is_null())
                .one(&txn)
                .await
                .map_err(db_status)?;
            if let Some(row) = existing {
                if !req.dry_run {
                    let mut active: iam_applications::ActiveModel = row.into();
                    active.name = Set(app.name.clone());
                    active.status = Set(app.status.clone());
                    active.backchannel_logout_uri = Set(app.backchannel_logout_uri.clone());
                    active.frontchannel_logout_uri = Set(app.frontchannel_logout_uri.clone());
                    active.updated_at = Set(Some(store::now()));
                    active.update(&txn).await.map_err(db_status)?;
                }
                resp.applications_updated += 1;
            } else {
                if !req.dry_run {
                    let active = iam_applications::ActiveModel {
                        tenant_id: Set(tenant_id),
                        name: Set(app.name.clone()),
                        client_id: Set(app.client_id.clone()),
                        status: Set(app.status.clone()),
                        backchannel_logout_uri: Set(app.backchannel_logout_uri.clone()),
                        frontchannel_logout_uri: Set(app.frontchannel_logout_uri.clone()),
                        created_at: Set(Some(store::now())),
                        ..Default::default()
                    };
                    active.insert(&txn).await.map_err(db_status)?;
                }
                resp.applications_created += 1;
            }
        }
        for idp in &data.identity_providers {
            let existing = sys_identity_providers::Entity::find()
                .filter(sys_identity_providers::Column::Name.eq(&idp.name))
                .filter(sys_identity_providers::Column::DeletedAt.is_null())
                .one(&txn)
                .await
                .map_err(db_status)?;
            let config = if idp.config_masked {
                ""
            } else {
                idp.config.as_str()
            };
            if let Some(row) = existing {
                if !req.dry_run {
                    let mut active: sys_identity_providers::ActiveModel = row.into();
                    active.display_name = Set(Some(idp.display_name.clone()));
                    active.icon_url = Set(Some(idp.icon_url.clone()));
                    if !config.is_empty() {
                        active.config = Set(Some(config.to_string()));
                    }
                    active.enabled = Set(idp.enabled);
                    active.sort_order = Set(idp.sort_order);
                    active.updated_at = Set(Some(store::now()));
                    active.update(&txn).await.map_err(db_status)?;
                }
                resp.identity_providers_updated += 1;
            } else {
                if !req.dry_run {
                    let active = sys_identity_providers::ActiveModel {
                        tenant_id: Set(Some(tenant_id)),
                        name: Set(idp.name.clone()),
                        r#type: Set(idp.r#type.clone()),
                        display_name: Set(Some(idp.display_name.clone())),
                        icon_url: Set(Some(idp.icon_url.clone())),
                        config: Set((!config.is_empty()).then(|| config.to_string())),
                        enabled: Set(idp.enabled),
                        sort_order: Set(idp.sort_order),
                        created_at: Set(Some(store::now())),
                        ..Default::default()
                    };
                    active.insert(&txn).await.map_err(db_status)?;
                }
                resp.identity_providers_created += 1;
            }
        }
        if req.dry_run {
            txn.rollback().await.map_err(db_status)?;
        } else {
            txn.commit().await.map_err(db_status)?;
        }
        Ok(Response::new(resp))
    }
}
