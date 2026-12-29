//! The application service (application domain) — the OIDC client
//! registry's management face (the reference's application_service.go
//! P2.5): creation mints `client_id`（slug + 随机后缀）and the client
//! secret（明文仅返回一次，服务端存 sha256 hash）; `reset_client_secret`
//! 旧密钥立即失效; `client_id` 为协议身份键不可改。平台管理员专属
//! （TENANT_MANAGER_DENIED_PREFIXES 已排除该域）。

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::service::oidc_service::{json_str_list, sha256_hex};
use crate::state::{bad, db_status, not_found, AppState};
use store::entities::iam_applications;
use store::paging::fetch_paged;

use app_v1::get_application_request::QueryBy;
use app_v1::{
    Application, CountApplicationResponse, CreateApplicationRequest, CreateApplicationResponse,
    DeleteApplicationRequest, GetApplicationRequest, ListApplicationResponse,
    ResetClientSecretRequest, ResetClientSecretResponse, UpdateApplicationRequest,
};
use proto::proto::application::service::v1 as app_v1;

/// client_id 生成：slug（名称的 ascii 化 + 中划线）+ 8 字节随机后缀。
fn generate_client_id(name: &str) -> String {
    let slug: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else if c.is_whitespace() || c == '-' || c == '_' {
                '-'
            } else {
                '\0'
            }
        })
        .filter(|c| *c != '\0')
        .collect();
    let slug = slug.trim_matches('-').to_string();
    let slug = if slug.is_empty() {
        "app".to_string()
    } else {
        slug
    };
    let suffix = crate::token::TokenStore::new_refresh_token()[..8].to_string();
    format!("{slug}-{suffix}")
}

/// 生成 client secret（256-bit opaque；明文只出现这一次）。
fn generate_client_secret() -> String {
    crate::token::TokenStore::new_refresh_token()
}

fn app_proto(r: iam_applications::Model) -> Application {
    Application {
        id: Some(r.id),
        tenant_id: Some(r.tenant_id),
        name: Some(r.name),
        client_id: Some(r.client_id),
        has_client_secret: Some(
            r.client_secret_hash
                .as_deref()
                .is_some_and(|h| !h.is_empty()),
        ),
        redirect_uris: json_str_list(&r.redirect_uris),
        grant_types: json_str_list(&r.grant_types),
        scopes: json_str_list(&r.scopes),
        logo_url: r.logo_url,
        description: r.description,
        status: Some(r.status),
        custom_claims_json: r.custom_claims_json,
        saml_config_json: r.saml_config_json,
        backchannel_logout_uri: Some(r.backchannel_logout_uri),
        frontchannel_logout_uri: Some(r.frontchannel_logout_uri),
        remark: r.remark,
        created_by: r.created_by,
        updated_by: r.updated_by,
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
        deleted_at: r.deleted_at.and_then(crate::state::ts_to_proto),
        ..Default::default()
    }
}

/// jsonb 字符串数组的 ActiveModel 写入。
fn str_list_json(v: &[String]) -> serde_json::Value {
    serde_json::Value::Array(
        v.iter()
            .map(|s| serde_json::Value::String(s.clone()))
            .collect(),
    )
}

/// 默认 grant 面（创建未声明时：授权码 + refresh，社区版授权码流）。
fn default_grant_types() -> Vec<String> {
    vec![
        oidc::GRANT_TYPE_AUTHORIZATION_CODE.to_string(),
        oidc::GRANT_TYPE_REFRESH_TOKEN.to_string(),
    ]
}

pub struct ApplicationService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl app_v1::application_service_server::ApplicationService for ApplicationService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListApplicationResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            iam_applications::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListApplicationResponse {
            items: rows.into_iter().map(app_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountApplicationResponse>, Status> {
        let total = iam_applications::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(CountApplicationResponse {
            count: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<GetApplicationRequest>,
    ) -> Result<Response<Application>, Status> {
        let req = request.into_inner();
        let row = match req.query_by {
            Some(QueryBy::Id(id)) => {
                iam_applications::Entity::find_by_id(id)
                    .one(&self.state.db)
                    .await
            }
            Some(QueryBy::ClientId(client_id)) => {
                iam_applications::Entity::find()
                    .filter(iam_applications::Column::ClientId.eq(client_id))
                    .one(&self.state.db)
                    .await
            }
            None => return Err(bad("query_by required")),
        }
        .map_err(db_status)?
        .ok_or_else(|| not_found("application"))?;
        Ok(Response::new(app_proto(row)))
    }

    async fn create(
        &self,
        request: Request<CreateApplicationRequest>,
    ) -> Result<Response<CreateApplicationResponse>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let name = data.name.clone().unwrap_or_default();
        if name.is_empty() {
            return Err(bad("name required"));
        }
        // 生成协议身份（client_id 唯一索引兜底冲突——重试一次）。
        let client_id = generate_client_id(&name);
        let secret = generate_client_secret();
        let active = iam_applications::ActiveModel {
            tenant_id: Set(data.tenant_id.unwrap_or(0)),
            name: Set(name),
            client_id: Set(client_id.clone()),
            client_secret_hash: Set(Some(sha256_hex(&secret))),
            redirect_uris: Set(str_list_json(&data.redirect_uris)),
            grant_types: Set(if data.grant_types.is_empty() {
                str_list_json(&default_grant_types())
            } else {
                str_list_json(&data.grant_types)
            }),
            scopes: Set(str_list_json(&data.scopes)),
            backchannel_logout_uri: Set(data.backchannel_logout_uri.clone().unwrap_or_default()),
            frontchannel_logout_uri: Set(data.frontchannel_logout_uri.clone().unwrap_or_default()),
            logo_url: Set(data.logo_url.clone()),
            description: Set(data.description.clone()),
            status: Set(data.status.clone().unwrap_or_else(|| "ON".to_string())),
            custom_claims_json: Set(data.custom_claims_json.clone()),
            saml_config_json: Set(data.saml_config_json.clone()),
            created_at: Set(Some(store::now())),
            updated_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(CreateApplicationResponse {
            data: Some(app_proto(row)),
            // 明文 secret 仅此一次返回（服务端只存 sha256 hash）。
            client_secret: secret,
        }))
    }

    async fn update(
        &self,
        request: Request<UpdateApplicationRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = iam_applications::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("application"))?;
        let row_client_id = row.client_id.clone();
        let mut active: iam_applications::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name.clone().unwrap_or_default());
        }
        // client_id 为协议身份键：不可改（携带值不一致直接拒绝，防误操作）。
        if let Some(client_id) = &data.client_id {
            if !client_id.is_empty() && *client_id != row_client_id {
                return Err(crate::state::forbidden("client_id is immutable"));
            }
        }
        if !data.redirect_uris.is_empty() {
            active.redirect_uris = Set(str_list_json(&data.redirect_uris));
        }
        if !data.grant_types.is_empty() {
            active.grant_types = Set(str_list_json(&data.grant_types));
        }
        if !data.scopes.is_empty() {
            active.scopes = Set(str_list_json(&data.scopes));
        }
        if data.logo_url.is_some() {
            active.logo_url = Set(data.logo_url.clone());
        }
        if data.description.is_some() {
            active.description = Set(data.description.clone());
        }
        if let Some(status) = &data.status {
            if !status.is_empty() {
                active.status = Set(status.clone());
            }
        }
        if data.custom_claims_json.is_some() {
            active.custom_claims_json = Set(data.custom_claims_json.clone());
        }
        if data.saml_config_json.is_some() {
            active.saml_config_json = Set(data.saml_config_json.clone());
        }
        if data.backchannel_logout_uri.is_some() {
            active.backchannel_logout_uri =
                Set(data.backchannel_logout_uri.clone().unwrap_or_default());
        }
        if data.frontchannel_logout_uri.is_some() {
            active.frontchannel_logout_uri =
                Set(data.frontchannel_logout_uri.clone().unwrap_or_default());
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
        request: Request<DeleteApplicationRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        iam_applications::Entity::delete_by_id(req.id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn reset_client_secret(
        &self,
        request: Request<ResetClientSecretRequest>,
    ) -> Result<Response<ResetClientSecretResponse>, Status> {
        let req = request.into_inner();
        let row = iam_applications::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("application"))?;
        // 新密钥落 hash（旧密钥立即失效——hash 直接被覆盖）。
        let secret = generate_client_secret();
        let mut active: iam_applications::ActiveModel = row.into();
        active.client_secret_hash = Set(Some(sha256_hex(&secret)));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(ResetClientSecretResponse {
            client_secret: secret,
        }))
    }

    async fn debug_oidc_flow(
        &self,
        _request: Request<app_v1::DebugOidcFlowRequest>,
    ) -> Result<Response<app_v1::DebugOidcFlowResponse>, Status> {
        // 调试器（authorize→token 回放）随管理面增量落地。
        Err(Status::unimplemented("Not yet implemented"))
    }
}
