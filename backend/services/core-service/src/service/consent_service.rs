//! The consent self-service face (monitor domain) — "my authorized
//! apps" over `sys_oauth_consents`, display names joined from
//! `iam_applications`. The admin session face proxies the same logic.

use std::collections::HashMap;
use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::service::context::operator_of;
use crate::state::{db_status, AppState};
use store::entities::{iam_applications, sys_oauth_consents};

use mon_v1::consent_service_server::ConsentService as ConsentServiceTrait;
use mon_v1::{AuthorizedApp, ListMyAuthorizedAppsResponse, RevokeMyAuthorizedAppRequest};
use proto::proto::monitor::service::v1 as mon_v1;

pub struct ConsentService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl ConsentServiceTrait for ConsentService {
    async fn list_my_authorized_apps(
        &self,
        request: Request<pbjson_types::Empty>,
    ) -> Result<Response<ListMyAuthorizedAppsResponse>, Status> {
        let uid = operator_of(request.metadata());
        let rows = sys_oauth_consents::Entity::find()
            .filter(sys_oauth_consents::Column::UserId.eq(uid))
            .filter(sys_oauth_consents::Column::RevokedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let apps = iam_applications::Entity::find()
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let mut names: HashMap<String, (String, Option<String>)> = HashMap::new();
        for a in apps {
            names.insert(a.client_id.clone(), (a.name.clone(), a.logo_url.clone()));
        }
        let items = rows
            .into_iter()
            .map(|c| {
                let (name, logo) = names
                    .get(&c.client_id)
                    .cloned()
                    .unwrap_or_else(|| (c.client_id.clone(), None));
                AuthorizedApp {
                    client_id: c.client_id,
                    app_name: name,
                    logo_url: logo.unwrap_or_default(),
                    scope: c.scope.unwrap_or_default(),
                    granted_at: c.granted_at.and_then(crate::state::ts_to_proto),
                }
            })
            .collect();
        Ok(Response::new(ListMyAuthorizedAppsResponse { items }))
    }

    async fn revoke_my_authorized_app(
        &self,
        request: Request<RevokeMyAuthorizedAppRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let uid = operator_of(request.metadata());
        let req = request.into_inner();
        let rows = sys_oauth_consents::Entity::find()
            .filter(sys_oauth_consents::Column::UserId.eq(uid))
            .filter(sys_oauth_consents::Column::ClientId.eq(&req.client_id))
            .filter(sys_oauth_consents::Column::RevokedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        for row in rows {
            let mut active: sys_oauth_consents::ActiveModel = row.into();
            active.revoked_at = Set(Some(store::now()));
            active.update(&self.state.db).await.map_err(db_status)?;
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }
}
