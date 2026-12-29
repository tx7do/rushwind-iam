//! The admin portal hand face — the BFF aggregation the console boots
//! from: the route tree (menus → MenuRouteItem nesting), the caller's
//! permission codes, and the initial-context bundle. The permission
//! codes ride the operator's roles' permission bindings (core gRPC).

use std::sync::Arc;

use proto::gen_admin::services::AdminPortalServiceHandlers;
use proto::proto::admin::service::v1 as admin_v1;
use proto::proto::resource::service::v1 as resource_v1;
use rushwind_http_binding::ctx::RequestContext as Ctx;

use crate::services::map_status;
use crate::state::{AppState, StatusError};

pub struct AdminPortalService {
    pub state: Arc<AppState>,
}

impl AdminPortalService {
    /// Flat menu rows → the nested route tree (sort by parent, order by
    /// insertion).
    fn build_tree(rows: Vec<resource_v1::Menu>) -> Vec<resource_v1::MenuRouteItem> {
        fn attach(
            parent_id: Option<i64>,
            rows: &[resource_v1::Menu],
        ) -> Vec<resource_v1::MenuRouteItem> {
            rows.iter()
                .filter(|m| m.parent_id == parent_id)
                .map(|m| resource_v1::MenuRouteItem {
                    name: m.name.clone(),
                    path: m.path.clone(),
                    redirect: m.redirect.clone(),
                    alias: m.alias.clone(),
                    component: m.component.clone(),
                    meta: m.meta.clone(),
                    children: attach(m.id, rows),
                })
                .collect()
        }
        attach(None, &rows)
    }

    /// The caller's permission codes — the roles' bound permission codes
    /// (the tenant-manager blacklist semantics ride the role bindings
    /// themselves, not a second filter here).
    async fn permission_codes(&self, ctx: &Ctx, uid: i64) -> Result<Vec<String>, StatusError> {
        let mut core =
            proto::proto::identity::service::v1::user_service_client::UserServiceClient::new(
                self.state.core_channel.clone(),
            );
        let req = proto::proto::identity::service::v1::GetUserRequest {
            query_by: Some(proto::proto::identity::service::v1::get_user_request::QueryBy::Id(uid)),
            ..Default::default()
        };
        let user = core
            .get(crate::services::with_operator(ctx, req))
            .await
            .map_err(map_status)?
            .into_inner();
        // 角色绑定 → 各角色权限码：经 RoleService.get(code) 的 permissions
        // 列表聚合（模板角色展开为码集）。首期从角色码直查权限点绑定，
        // 缺角色面时回退到角色码本身。
        let mut role_client =
            proto::proto::permission::service::v1::role_service_client::RoleServiceClient::new(
                self.state.core_channel.clone(),
            );
        let mut codes = Vec::new();
        for code in &user.roles {
            let req = proto::proto::permission::service::v1::GetRoleRequest {
                query_by: Some(
                    proto::proto::permission::service::v1::get_role_request::QueryBy::Code(
                        code.clone(),
                    ),
                ),
                ..Default::default()
            };
            if let Ok(role) = role_client
                .get(crate::services::with_operator(ctx, req))
                .await
            {
                let role = role.into_inner();
                for pid in &role.permissions {
                    let req = proto::proto::permission::service::v1::GetPermissionRequest {
                        query_by: Some(
                            proto::proto::permission::service::v1::get_permission_request::QueryBy::Id(
                                *pid,
                            ),
                        ),
                        ..Default::default()
                    };
                    let mut pc =
                        proto::proto::permission::service::v1::permission_service_client::PermissionServiceClient::new(
                            self.state.core_channel.clone(),
                        );
                    if let Ok(p) = pc.get(crate::services::with_operator(ctx, req)).await {
                        if let Some(code) = p.into_inner().code {
                            codes.push(code);
                        }
                    }
                }
            }
            codes.push(code.clone());
        }
        codes.sort();
        codes.dedup();
        Ok(codes)
    }
}

#[async_trait::async_trait]
impl AdminPortalServiceHandlers for AdminPortalService {
    async fn get_navigation(
        &self,
        ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::ListRouteResponse, StatusError> {
        let mut core =
            proto::proto::resource::service::v1::menu_service_client::MenuServiceClient::new(
                self.state.core_channel.clone(),
            );
        let resp = core
            .list(crate::services::with_operator(&ctx, pagination_request()))
            .await
            .map_err(map_status)?
            .into_inner();
        Ok(admin_v1::ListRouteResponse {
            items: Self::build_tree(resp.items),
        })
    }

    async fn get_my_permission_code(
        &self,
        ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::ListPermissionCodeResponse, StatusError> {
        let uid = ctx
            .claims
            .as_ref()
            .and_then(|c| c.get("uid"))
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let codes = self.permission_codes(&ctx, uid).await?;
        Ok(admin_v1::ListPermissionCodeResponse { codes })
    }

    async fn get_initial_context(
        &self,
        ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::InitialContextResponse, StatusError> {
        let uid = ctx
            .claims
            .as_ref()
            .and_then(|c| c.get("uid"))
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let mut core =
            proto::proto::resource::service::v1::menu_service_client::MenuServiceClient::new(
                self.state.core_channel.clone(),
            );
        let resp = core
            .list(crate::services::with_operator(&ctx, pagination_request()))
            .await
            .map_err(map_status)?
            .into_inner();
        let codes = self.permission_codes(&ctx, uid).await?;
        Ok(admin_v1::InitialContextResponse {
            menus: Self::build_tree(resp.items),
            permissions: codes,
        })
    }
}

/// 全量拉取的分页请求（portal 聚合面：no_paging）。
fn pagination_request() -> proto::proto::pagination::PagingRequest {
    proto::proto::pagination::PagingRequest {
        no_paging: Some(true),
        ..Default::default()
    }
}
