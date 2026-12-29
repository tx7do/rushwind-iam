//! The authentication service (authentication domain) — the reference's
//! authentication_service.go login chain:
//!
//! password grant → credential verify (AES unwrap + bcrypt + timing
//! equalizer) → user/tenant status gates → the authority resolution
//! (roles must carry `sys:access_backend`) → JWT pair mint (HS256, the
//! `gwc:` Redis families) → LoginResponse. Refresh grant →
//! verify-and-revoke rotation. The risk/captcha/MFA gates ride Phase 3;
//! this face lands the deterministic spine.

use std::sync::Arc;

use sea_orm::EntityTrait;
use tonic::{Request, Response, Status};

use crate::service::context::bearer_from_metadata;
use crate::state::{bad, db_status, forbidden, not_found, unauthorized, AppState};
use store::auth::{resolve_authority, verify_credential, UserTokenPayload};
use store::entities::sys_users;

use auth_v1::login_request::Identifier;
use auth_v1::{
    GetAccessTokensRequest, GetAccessTokensResponse, LoginRequest, LoginResponse, LogoutRequest,
    ValidateTokenRequest, ValidateTokenResponse, WhoAmIResponse,
};
use proto::proto::authentication::service::v1 as auth_v1;

/// 登录门槛权限码（AGENTS：core 登录链路要求用户角色持有
/// sys:access_backend，否则 403 insufficient authority）。
const REQUIRED_PERMISSION: &str = "sys:access_backend";

pub struct AuthenticationService {
    pub state: Arc<AppState>,
}

impl AuthenticationService {
    /// 密码授权链（doGrantTypePassword 的主干）。返回 (payload, access,
    /// refresh, access_secs, refresh_secs)。
    async fn grant_password(
        &self,
        req: &LoginRequest,
    ) -> Result<(UserTokenPayload, String, Option<String>, i64, i64), Status> {
        // 登录标识：identifier oneof（用户名/邮箱/手机）三选一，回退
        // username 字段。
        let (identifier_type, identifier) = match &req.identifier {
            Some(Identifier::Username(v)) => ("USERNAME", v.clone()),
            Some(Identifier::Email(v)) => ("EMAIL", v.clone()),
            Some(Identifier::Mobile(v)) => ("MOBILE", v.clone()),
            None => ("USERNAME", String::new()),
        };
        if identifier.is_empty() {
            return Err(bad("username required"));
        }
        let Some(password) = req.password.as_deref().filter(|p| !p.is_empty()) else {
            return Err(bad("password required"));
        };
        // AES-128-CBC 信封（前端加密）——tenant 0 扫描 + 跨租户回退。
        let (user_id, tenant_id) =
            verify_credential(&self.state.db, 0, (identifier_type, identifier), password)
                .await
                .map_err(auth_status_err)?;

        // 用户状态闸门：NORMAL 以外一律拒绝（LOCKED/PENDING/EXPIRED/
        // CLOSED/DISABLED 同口径 fail-closed）。
        let user = sys_users::Entity::find_by_id(user_id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user"))?;
        if user.status.as_deref() != Some("NORMAL") {
            return Err(forbidden("user is not active"));
        }

        // 权威解析 + 登录门槛（sys:access_backend）。
        let mut role_codes = Vec::new();
        resolve_authority(
            &self.state.db,
            user_id,
            REQUIRED_PERMISSION,
            &mut role_codes,
        )
        .await
        .map_err(auth_status_err)?;

        let payload = UserTokenPayload {
            user_id,
            tenant_id,
            username: user.username.clone().unwrap_or_default(),
            jti: uuid::Uuid::now_v7().to_string(),
            roles: role_codes,
            ..Default::default()
        };
        let (access, refresh) = self.mint_pair(&payload);
        Ok((
            payload,
            access,
            refresh,
            self.state.cfg.admin_access_secs,
            self.state.cfg.admin_refresh_secs,
        ))
    }

    /// 令牌对铸造：HS256 access + opaque refresh。
    fn mint_pair(&self, payload: &UserTokenPayload) -> (String, Option<String>) {
        use rushwind_authn::Authenticator as _;
        let now = chrono::Utc::now().timestamp();
        let claims = payload.to_access_claims(now, now + self.state.cfg.admin_access_secs);
        let access = self
            .state
            .jwt
            .create_identity(&rushwind_authn::AuthClaims(claims))
            .expect("HS256 mint must not fail");
        let refresh = crate::token::TokenStore::new_refresh_token();
        (access, Some(refresh))
    }
}

/// store::auth 的四字段信封错误 → tonic Status（details 带
/// {status, reason, message}——BFF 的 map_status 原样恢复）。
fn auth_status_err(e: rushwind_http_binding::envelope::StatusError) -> Status {
    let details = serde_json::json!({
        "status": e.status,
        "reason": e.reason,
        "message": e.message,
    });
    let code = match e.status {
        400 => tonic::Code::InvalidArgument,
        401 => tonic::Code::Unauthenticated,
        403 => tonic::Code::PermissionDenied,
        404 => tonic::Code::NotFound,
        409 => tonic::Code::AlreadyExists,
        429 => tonic::Code::Unavailable,
        _ => tonic::Code::Unknown,
    };
    Status::with_details(code, e.message, details.to_string().into())
}

fn login_response(
    _payload: &UserTokenPayload,
    access: String,
    refresh: Option<String>,
    access_secs: i64,
    refresh_secs: i64,
) -> LoginResponse {
    LoginResponse {
        token_type: auth_v1::TokenType::Bearer as i32,
        access_token: access,
        expires_in: access_secs,
        refresh_token: refresh.clone(),
        scope: None,
        refresh_expires_in: Some(refresh_secs),
        // id_token 是 OIDC 面（Phase 2）的产物；控制台登录响应不带。
        id_token: None,
        mfa_operation_id: None,
        session_id: None,
        mfa_enrollment_required: None,
        must_change_password: None,
        device_token: None,
        dpop_jkt: None,
        mtls_x5t_s256: None,
    }
}

#[async_trait::async_trait]
impl auth_v1::authentication_service_server::AuthenticationService for AuthenticationService {
    async fn login(
        &self,
        request: Request<LoginRequest>,
    ) -> Result<Response<LoginResponse>, Status> {
        let req = request.into_inner();
        match auth_v1::GrantType::try_from(req.grant_type) {
            Ok(auth_v1::GrantType::Password) => {
                let (payload, access, refresh, asecs, rsecs) = self.grant_password(&req).await?;
                // Redis 令牌族登记（白名单 + 刷新行）。
                let store = self.state.tokens(crate::token::ClientType::Admin);
                store
                    .add_token_pair(payload.user_id, &payload.jti, &access, refresh.as_deref())
                    .await
                    .map_err(Status::internal)?;
                Ok(Response::new(login_response(
                    &payload, access, refresh, asecs, rsecs,
                )))
            }
            Ok(auth_v1::GrantType::RefreshToken) => self.do_refresh(&req).await,
            _ => Err(bad("grant_type must be password or refresh_token")),
        }
    }

    async fn refresh_token(
        &self,
        request: Request<LoginRequest>,
    ) -> Result<Response<LoginResponse>, Status> {
        let req = request.into_inner();
        self.do_refresh(&req).await
    }

    async fn logout(
        &self,
        request: Request<LogoutRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        // 吊销该用户全部令牌（按 client_type 分族；0=admin 1=client）。
        let uid = req.user_id;
        if uid > 0 {
            let store = self
                .state
                .tokens(crate::token::ClientType::from_i32(req.client_type));
            store
                .revoke_user_tokens(uid)
                .await
                .map_err(Status::internal)?;
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn validate_token(
        &self,
        request: Request<ValidateTokenRequest>,
    ) -> Result<Response<ValidateTokenResponse>, Status> {
        let req = request.into_inner();
        let client = crate::token::ClientType::from_i32(req.client_type);
        let resp = self.validate(&req.token, client);
        Ok(Response::new(resp))
    }

    async fn who_am_i(
        &self,
        request: Request<pbjson_types::Empty>,
    ) -> Result<Response<WhoAmIResponse>, Status> {
        let bearer = bearer_from_metadata(request.metadata())
            .ok_or_else(|| unauthorized("missing bearer token"))?;
        let payload = self.payload_of(&bearer)?;
        Ok(Response::new(WhoAmIResponse {
            user_id: payload.user_id,
            username: payload.username,
        }))
    }

    async fn get_access_tokens(
        &self,
        request: Request<GetAccessTokensRequest>,
    ) -> Result<Response<GetAccessTokensResponse>, Status> {
        let req = request.into_inner();
        let client = crate::token::ClientType::from_i32(req.client_type);
        let tokens = self
            .state
            .tokens(client)
            .access_tokens(req.user_id)
            .await
            .map_err(Status::internal)?;
        Ok(Response::new(GetAccessTokensResponse {
            access_tokens: tokens,
        }))
    }

    // register_user / otp / passkey / impersonate / risk / sessions /
    // trusted-devices / consents / lockout 管理面：随各自批次落地
    //（默认桩 Unimplemented）。
}

impl AuthenticationService {
    /// Refresh 授权（doGrantTypeRefreshToken）：绑定键（uid/jti）随请求
    /// 而来（BFF 自不验签的过期 access 解出），旋转 verify-and-revoke
    /// 后重铸。
    async fn do_refresh(&self, req: &LoginRequest) -> Result<Response<LoginResponse>, Status> {
        let user_id = req.user_id.unwrap_or(0);
        let jti = req.jti.clone().unwrap_or_default();
        let Some(refresh) = req.refresh_token.as_deref().filter(|r| !r.is_empty()) else {
            return Err(unauthorized("invalid refresh token"));
        };
        if user_id == 0 || jti.is_empty() {
            return Err(unauthorized("invalid refresh token"));
        }
        let store = self.state.tokens(crate::token::ClientType::Admin);
        let rotated = store
            .verify_and_revoke_pair(user_id, &jti, refresh)
            .await
            .map_err(Status::internal)?;
        if !rotated {
            return Err(unauthorized("invalid refresh token"));
        }
        let user = sys_users::Entity::find_by_id(user_id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user"))?;
        if user.status.as_deref() != Some("NORMAL") {
            return Err(forbidden("user is not active"));
        }
        let mut role_codes = Vec::new();
        resolve_authority(
            &self.state.db,
            user_id,
            REQUIRED_PERMISSION,
            &mut role_codes,
        )
        .await
        .map_err(auth_status_err)?;
        let new_payload = UserTokenPayload {
            user_id,
            tenant_id: user.tenant_id.unwrap_or(0),
            username: user.username.clone().unwrap_or_default(),
            jti: uuid::Uuid::now_v7().to_string(),
            roles: role_codes,
            ..Default::default()
        };
        let (access, refresh) = self.mint_pair(&new_payload);
        store
            .add_token_pair(user_id, &new_payload.jti, &access, refresh.as_deref())
            .await
            .map_err(Status::internal)?;
        Ok(Response::new(login_response(
            &new_payload,
            access,
            refresh,
            self.state.cfg.admin_access_secs,
            self.state.cfg.admin_refresh_secs,
        )))
    }

    /// 签名验证 + 白名单/黑名单校验（ValidateToken 的核心）。
    fn validate(&self, token: &str, client: crate::token::ClientType) -> ValidateTokenResponse {
        use rushwind_authn::Authenticator as _;
        let invalid = ValidateTokenResponse::default();
        let Ok(rushwind_authn::AuthClaims(claims)) = self.state.jwt.authenticate_token(token)
        else {
            return invalid;
        };
        let Some(payload) = UserTokenPayload::from_claims(&claims) else {
            return invalid;
        };
        let store = self.state.tokens(client);
        // 黑名单先行（logout 后的 blocking 行）。
        let valid = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                if store.is_blocked(&payload.jti).await {
                    return false;
                }
                store
                    .is_valid_access_token(payload.user_id, &payload.jti, token)
                    .await
            })
        });
        if !valid {
            return invalid;
        }
        ValidateTokenResponse {
            payload: Some(auth_v1::UserTokenPayload {
                user_id: payload.user_id,
                tenant_id: Some(payload.tenant_id),
                username: Some(payload.username.clone()),
                roles: payload.roles.clone(),
                org_unit_id: payload.org_unit_id,
                data_scope: None,
                client_id: payload.client_id.clone(),
                device_id: payload.device_id.clone(),
                ..Default::default()
            }),
            is_valid: true,
            is_blocked: false,
        }
    }

    /// bearer → 已验证 payload（who_am_i 等元数据面共用）。
    fn payload_of(&self, token: &str) -> Result<UserTokenPayload, Status> {
        use rushwind_authn::Authenticator as _;
        let rushwind_authn::AuthClaims(claims) = self
            .state
            .jwt
            .authenticate_token(token)
            .map_err(|_| unauthorized("invalid access token"))?;
        UserTokenPayload::from_claims(&claims).ok_or_else(|| unauthorized("invalid access token"))
    }
}
