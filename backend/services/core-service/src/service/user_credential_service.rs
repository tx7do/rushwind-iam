//! The user credential service (authentication domain) — the
//! identity-credential store face: CRUD over `sys_user_credentials`
//! plus the verify / change / reset chain (bcrypt; the incoming
//! credentials ride the AES-128-CBC login envelope unless the caller
//! marks them plain).

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, ts_to_proto, AppState};
use store::crypto::{decrypt_login_credential, hash_password, verify_password};
use store::entities::{sys_user_credentials, sys_users};
use store::paging::fetch_paged;

use cred_v1::user_credential::IdentityType;
use cred_v1::{ChangeCredentialRequest, CountUserCredentialResponse};
use proto::proto::authentication::service::v1 as cred_v1;

fn identity_type_to_str(v: i32) -> &'static str {
    IdentityType::try_from(v)
        .map(|s| s.as_str_name())
        .unwrap_or("USERNAME")
}

fn credential_proto(r: sys_user_credentials::Model) -> cred_v1::UserCredential {
    cred_v1::UserCredential {
        id: r.id,
        user_id: r.user_id,
        tenant_id: r.tenant_id,
        identity_type: r
            .identity_type
            .as_deref()
            .map(identity_type_from_str)
            .or(Some(IdentityType::Username as i32)),
        identifier: r.identifier,
        credential_type: r.credential_type.as_deref().map(|s| match s {
            "PASSWORD" => cred_v1::user_credential::CredentialType::PasswordHash as i32,
            "API_KEY" => cred_v1::user_credential::CredentialType::ApiKey as i32,
            "API_SECRET" => cred_v1::user_credential::CredentialType::ApiSecret as i32,
            "ACCESS_TOKEN" => cred_v1::user_credential::CredentialType::AccessToken as i32,
            _ => cred_v1::user_credential::CredentialType::TypeUnspecified as i32,
        }),
        // 凭据散列不出域（与参考一致：BFF/管理面只见掩码）。
        credential: r.credential.as_ref().map(|_| "******".to_string()),
        is_primary: r.is_primary,
        status: r.status.as_deref().map(|s| match s {
            "ENABLED" | "ACTIVE" => cred_v1::user_credential::Status::Enabled as i32,
            "DISABLED" => cred_v1::user_credential::Status::Disabled as i32,
            "EXPIRED" => cred_v1::user_credential::Status::Expired as i32,
            _ => cred_v1::user_credential::Status::Unverified as i32,
        }),
        extra_info: r.extra_info.as_ref().map(|j| j.to_string()),
        provider: r.provider,
        provider_account_id: r.provider_account_id,
        created_by: None,
        updated_by: None,
        created_at: r.created_at.and_then(ts_to_proto),
        updated_at: r.updated_at.and_then(ts_to_proto),
        deleted_at: r.deleted_at.and_then(ts_to_proto),
    }
}

fn identity_type_from_str(s: &str) -> i32 {
    match s {
        "USERID" => IdentityType::Userid as i32,
        "EMAIL" => IdentityType::Email as i32,
        "PHONE" => IdentityType::Phone as i32,
        "SOCIAL_OAUTH" => IdentityType::SocialOauth as i32,
        _ => IdentityType::Username as i32,
    }
}

pub struct UserCredentialService {
    pub state: Arc<AppState>,
}

impl UserCredentialService {
    /// 按身份类型取凭据行（登录链同源）。
    async fn find_by_identifier(
        &self,
        identity_type: i32,
        identifier: &str,
    ) -> Result<Option<sys_user_credentials::Model>, Status> {
        let mut q = sys_user_credentials::Entity::find()
            .filter(sys_user_credentials::Column::DeletedAt.is_null())
            .filter(sys_user_credentials::Column::Identifier.eq(identifier));
        if identity_type != IdentityType::Userid as i32 {
            q = q.filter(
                sys_user_credentials::Column::IdentityType.eq(identity_type_to_str(identity_type)),
            );
        }
        q.one(&self.state.db).await.map_err(db_status)
    }
}

#[async_trait::async_trait]
impl cred_v1::user_credential_service_server::UserCredentialService for UserCredentialService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<cred_v1::ListUserCredentialResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_user_credentials::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(cred_v1::ListUserCredentialResponse {
            items: rows.into_iter().map(credential_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountUserCredentialResponse>, Status> {
        let total = fetch_paged(
            &self.state.db,
            sys_user_credentials::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map(|(_, total)| total)
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(CountUserCredentialResponse {
            count: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<cred_v1::GetUserCredentialRequest>,
    ) -> Result<Response<cred_v1::UserCredential>, Status> {
        let req = request.into_inner();
        let Some(Some(cred_v1::get_user_credential_request::QueryBy::Id(id))) =
            req.query_by.map(Some)
        else {
            return Err(Status::invalid_argument("query_by required"));
        };
        let row = sys_user_credentials::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user credential"))?;
        Ok(Response::new(credential_proto(row)))
    }

    async fn get_by_identifier(
        &self,
        request: Request<cred_v1::GetUserCredentialByIdentifierRequest>,
    ) -> Result<Response<cred_v1::UserCredential>, Status> {
        let req = request.into_inner();
        let row = self
            .find_by_identifier(req.identity_type, &req.identifier)
            .await?
            .ok_or_else(|| not_found("user credential"))?;
        Ok(Response::new(credential_proto(row)))
    }

    async fn create(
        &self,
        request: Request<cred_v1::CreateUserCredentialRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let data = req
            .data
            .ok_or_else(|| Status::invalid_argument("data required"))?;
        let plain = data
            .credential
            .as_deref()
            .map(decrypt_login_credential)
            .transpose()
            .map_err(|e| bad(&e))?
            .unwrap_or_default();
        if !plain.is_empty() {
            crate::service::password_policy::validate(&self.state, &plain).await?;
        }
        let active = sys_user_credentials::ActiveModel {
            tenant_id: Set(data.tenant_id),
            user_id: Set(data.user_id),
            identity_type: Set(data
                .identity_type
                .map(identity_type_to_str)
                .map(str::to_string)),
            identifier: Set(data.identifier),
            credential_type: Set(Some("PASSWORD".to_string())),
            credential: Set(Some(hash_password(&plain).map_err(|e| bad(&e))?)),
            is_primary: Set(data.is_primary.or(Some(true))),
            status: Set(Some("ENABLED".to_string())),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<cred_v1::UpdateUserCredentialRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let data = req
            .data
            .ok_or_else(|| Status::invalid_argument("data required"))?;
        let row = sys_user_credentials::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user credential"))?;
        let mut active: sys_user_credentials::ActiveModel = row.into();
        if let Some(v) = data.identifier {
            active.identifier = Set(Some(v));
        }
        if let Some(plain) = data.credential.filter(|s| !s.is_empty() && s != "******") {
            let unwrapped = decrypt_login_credential(&plain).map_err(|e| bad(&e))?;
            active.credential = Set(Some(hash_password(&unwrapped).map_err(|e| bad(&e))?));
        }
        if let Some(v) = data.status {
            active.status = Set(Some(
                if v == cred_v1::user_credential::Status::Enabled as i32 {
                    "ENABLED"
                } else {
                    "DISABLED"
                }
                .to_string(),
            ));
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<cred_v1::DeleteUserCredentialRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(Some(cred_v1::delete_user_credential_request::QueryBy::Id(id))) =
            req.query_by.map(Some)
        else {
            return Err(Status::invalid_argument("query_by required"));
        };
        let row = sys_user_credentials::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user credential"))?;
        let mut active: sys_user_credentials::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn verify_credential(
        &self,
        request: Request<cred_v1::VerifyCredentialRequest>,
    ) -> Result<Response<cred_v1::VerifyCredentialResponse>, Status> {
        let req = request.into_inner();
        let row = self
            .find_by_identifier(req.identity_type, &req.identifier)
            .await?;
        let stored = row
            .as_ref()
            .and_then(|r| r.credential.as_deref())
            .unwrap_or(store::crypto::DUMMY_PASSWORD_HASH);
        let plain = decrypt_login_credential(&req.credential).map_err(|e| bad(&e))?;
        let ok = verify_password(&plain, stored);
        if row.is_none() {
            store::crypto::dummy_verify();
        }
        Ok(Response::new(cred_v1::VerifyCredentialResponse {
            success: ok,
        }))
    }

    async fn change_credential(
        &self,
        request: Request<ChangeCredentialRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = self
            .find_by_identifier(req.identity_type, &req.identifier)
            .await?
            .ok_or_else(|| not_found("user credential"))?;
        let stored = row.credential.as_deref().unwrap_or("");
        let old_plain = if req.need_decrypt {
            decrypt_login_credential(&req.old_credential).map_err(|e| bad(&e))?
        } else {
            req.old_credential
        };
        if !verify_password(&old_plain, stored) {
            return Err(bad("old credential mismatch"));
        }
        let new_plain = if req.need_decrypt {
            decrypt_login_credential(&req.new_credential).map_err(|e| bad(&e))?
        } else {
            req.new_credential
        };
        crate::service::password_policy::validate(&self.state, &new_plain).await?;
        let owner = row.user_id;
        let mut active: sys_user_credentials::ActiveModel = row.into();
        active.credential = Set(Some(hash_password(&new_plain).map_err(|e| bad(&e))?));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        // 改密即全端踢出。
        if let Some(uid) = owner {
            for ct in [
                crate::token::ClientType::Admin,
                crate::token::ClientType::App,
            ] {
                let _ = self.state.tokens(ct).revoke_user_tokens(uid).await;
            }
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn reset_credential(
        &self,
        request: Request<cred_v1::ResetCredentialRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        // 重置/首次设密：凭据行缺失时按标识符建户凭据（邀请注册语义）。
        let row = match self
            .find_by_identifier(req.identity_type, &req.identifier)
            .await?
        {
            Some(row) => Some(row),
            None => {
                let user = sys_users::Entity::find()
                    .filter(
                        sea_orm::Condition::any()
                            .add(sys_users::Column::Username.eq(&req.identifier))
                            .add(sys_users::Column::Email.eq(&req.identifier)),
                    )
                    .filter(sys_users::Column::DeletedAt.is_null())
                    .one(&self.state.db)
                    .await
                    .map_err(db_status)?;
                let user = user.ok_or_else(|| not_found("user"))?;
                let active = sys_user_credentials::ActiveModel {
                    tenant_id: Set(user.tenant_id),
                    user_id: Set(Some(user.id)),
                    identity_type: Set(Some(identity_type_to_str(req.identity_type).to_string())),
                    identifier: Set(Some(req.identifier.clone())),
                    credential_type: Set(Some("PASSWORD".to_string())),
                    credential: Set(None),
                    is_primary: Set(Some(true)),
                    status: Set(Some("ENABLED".to_string())),
                    created_at: Set(Some(store::now())),
                    ..Default::default()
                };
                Some(active.insert(&self.state.db).await.map_err(db_status)?)
            }
        };
        let row = row.ok_or_else(|| not_found("user credential"))?;
        let plain = if req.need_decrypt {
            decrypt_login_credential(&req.new_credential).map_err(|e| bad(&e))?
        } else {
            req.new_credential
        };
        crate::service::password_policy::validate(&self.state, &plain).await?;
        let owner = row.user_id;
        let mut active: sys_user_credentials::ActiveModel = row.into();
        active.credential = Set(Some(hash_password(&plain).map_err(|e| bad(&e))?));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        if let Some(uid) = owner {
            for ct in [
                crate::token::ClientType::Admin,
                crate::token::ClientType::App,
            ] {
                let _ = self.state.tokens(ct).revoke_user_tokens(uid).await;
            }
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }
}
