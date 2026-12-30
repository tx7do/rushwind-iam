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

use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};
use tonic::{Request, Response, Status};

use crate::service::context::{bearer_from_metadata, operator_of};
use crate::service::{hook_engine, password_policy, verification_code};
use crate::state::{bad, db_status, forbidden, not_found, unauthorized, AppState};
use store::auth::{resolve_authority, verify_credential, UserTokenPayload};
use store::crypto::{decrypt_login_credential, hash_password};
use store::entities::{
    sys_api_tokens, sys_risk_events, sys_roles, sys_tenants, sys_user_credentials, sys_user_roles,
    sys_users,
};
use store::paging::fetch_paged;

use auth_v1::login_request::Identifier;
use auth_v1::{
    BlockTokenRequest, BlockTokenResponse, ConfirmEmailBindRequest, GetAccessTokensRequest,
    GetAccessTokensResponse, GetLoginLockoutRequest, GetLoginLockoutResponse, HookDeliveryItem,
    ImpersonateUserRequest, ListHookDeliveriesRequest, ListHookDeliveriesResponse,
    ListOAuthConsentsRequest, ListOAuthConsentsResponse, ListRiskEventsResponse, LoginByOtpRequest,
    LoginRequest, LoginResponse, LogoutRequest, OAuthConsentItem, RegisterByCodeRequest,
    RegisterUserRequest, RegisterUserResponse, ResetPasswordByCodeRequest,
    RevokeOAuthConsentRequest, RevokeTokenByIdRequest, RiskEvent, SendEmailBindCodeRequest,
    SendInvitationMailRequest, SendLoginOtpCodeRequest, SendVerificationCodeRequest,
    UnblockTokenRequest, UnlockLoginLockoutRequest, ValidateApiTokenRequest,
    ValidateApiTokenResponse, ValidateTokenRequest, ValidateTokenResponse, WhoAmIResponse,
};

/// 登录失败锁定阈值（与 BFF login_rate_limiter 对齐）。
const LOGIN_FAIL_THRESHOLD: i64 = 5;
use proto::proto::authentication::service::v1 as auth_v1;

fn risk_event_proto(r: store::entities::sys_risk_events::Model) -> RiskEvent {
    RiskEvent {
        id: r.id,
        tenant_id: r.tenant_id.unwrap_or(0),
        user_id: r.user_id.unwrap_or(0),
        username: r.username.unwrap_or_default(),
        ip: r.ip.unwrap_or_default(),
        user_agent: r.user_agent.unwrap_or_default(),
        device_fingerprint: r.device_fingerprint.unwrap_or_default(),
        level: r.level.unwrap_or_default(),
        score: r.score.unwrap_or(0),
        reason: r.reason.unwrap_or_default(),
        deny: r.deny.unwrap_or(false),
        require_mfa: r.require_mfa.unwrap_or(false),
        observe_only: r.observe_only.unwrap_or(false),
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
    }
}

fn hook_delivery_proto(r: store::entities::sys_hook_deliveries::Model) -> HookDeliveryItem {
    HookDeliveryItem {
        id: r.id,
        event_type: r.event_type.unwrap_or_default(),
        action: r.action.unwrap_or_default(),
        tenant_id: r.tenant_id.unwrap_or(0),
        actor_id: r.actor_id.unwrap_or(0),
        subject_id: r.subject_id.unwrap_or(0),
        success: r.success.unwrap_or(false),
        error: r.error.unwrap_or_default(),
        duration_ms: r.duration_ms.unwrap_or(0),
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
    }
}

/// 登录门槛权限码（AGENTS：core 登录链路要求用户角色持有
/// sys:access_backend，否则 403 insufficient authority）。
const REQUIRED_PERMISSION: &str = "sys:access_backend";

pub struct AuthenticationService {
    pub state: Arc<AppState>,
}

impl AuthenticationService {
    /// 密码授权链（doGrantTypePassword 的主干）。已注册 MFA 时返回
    /// [`PasswordGrant::Challenge`]（仅 mfa_operation_id 的登录响应），
    /// 否则 [`PasswordGrant::Tokens`]。
    async fn grant_password(&self, req: &LoginRequest, ip: &str) -> Result<PasswordGrant, Status> {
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
        let ident_for_risk = identifier.clone();
        let (user_id, tenant_id) =
            match verify_credential(&self.state.db, 0, (identifier_type, identifier), password)
                .await
            {
                Ok(v) => v,
                Err(e) => {
                    // 风险观测台账（fail-open）：凭据失败即记事件。
                    self.write_risk_event(
                        0,
                        &ident_for_risk,
                        ip,
                        "HIGH",
                        "credential verify failed",
                    )
                    .await;
                    return Err(auth_status_err(e));
                }
            };

        // 用户状态闸门：NORMAL 以外一律拒绝（LOCKED/PENDING/EXPIRED/
        // CLOSED/DISABLED 同口径 fail-closed）。
        let user = sys_users::Entity::find_by_id(user_id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user"))?;
        if user.status.as_deref() != Some("NORMAL") {
            self.write_risk_event(
                user_id,
                &ident_for_risk,
                ip,
                "MEDIUM",
                "inactive user login attempt",
            )
            .await;
            return Err(forbidden("user is not active"));
        }

        // MFA 登录闸：已注册 ENABLED TOTP → 不发令牌，落挑战上下文，
        // 前端持 mfa_operation_id 走 VerifyMfaChallenge 兑换真令牌。
        let mfa_enrolled = store::entities::sys_user_mfa_factors::Entity::find()
            .filter(
                sea_orm::Condition::all()
                    .add(store::entities::sys_user_mfa_factors::Column::UserId.eq(user_id))
                    .add(store::entities::sys_user_mfa_factors::Column::Method.eq("TOTP"))
                    .add(store::entities::sys_user_mfa_factors::Column::Status.eq("ENABLED")),
            )
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .is_some();
        if mfa_enrolled {
            let resp =
                issue_mfa_challenge(&self.state, user_id, tenant_id, &ident_for_risk).await?;
            return Ok(PasswordGrant::Challenge(resp));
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
        Ok(PasswordGrant::Tokens {
            payload,
            access,
            refresh,
            access_secs: self.state.cfg.admin_access_secs,
            refresh_secs: self.state.cfg.admin_refresh_secs,
        })
    }

    /// 令牌对铸造：HS256 access + opaque refresh。
    fn mint_pair(&self, payload: &UserTokenPayload) -> (String, Option<String>) {
        mint_pair_for(&self.state, payload)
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

/// 密码授权的结果：直发令牌，或 MFA 挑战（仅 mfa_operation_id）。
pub(crate) enum PasswordGrant {
    Tokens {
        payload: UserTokenPayload,
        access: String,
        refresh: Option<String>,
        access_secs: i64,
        refresh_secs: i64,
    },
    Challenge(LoginResponse),
}

/// 令牌对铸造（authentication / mfa 两处共用）。
pub(crate) fn mint_pair_for(
    state: &AppState,
    payload: &UserTokenPayload,
) -> (String, Option<String>) {
    use rushwind_authn::Authenticator as _;
    let now = chrono::Utc::now().timestamp();
    let claims = payload.to_access_claims(now, now + state.cfg.admin_access_secs);
    let access = state
        .jwt
        .create_identity(&rushwind_authn::AuthClaims(claims))
        .expect("HS256 mint must not fail");
    let refresh = crate::token::TokenStore::new_refresh_token();
    (access, Some(refresh))
}

/// 登录 MFA 挑战上下文（`mfa:login:<op_id>`，5 分钟）——密码通过后的
/// 最小主体；角色在挑战兑现时重解析（窗口内授权变更不放大）。
#[derive(serde::Serialize, serde::Deserialize)]
pub struct MfaLoginChallenge {
    pub user_id: i64,
    pub tenant_id: i64,
    pub username: String,
}

/// 写登录挑战并返回只带 mfa_operation_id 的登录响应（对齐参考
/// issueMfaChallenge：真 token 由前端跳动态码页走 VerifyMfaChallenge 兑换）。
async fn issue_mfa_challenge(
    state: &AppState,
    user_id: i64,
    tenant_id: i64,
    username: &str,
) -> Result<LoginResponse, Status> {
    let op_id = format!("mfa-login-{}", uuid::Uuid::now_v7().simple());
    let ctx = MfaLoginChallenge {
        user_id,
        tenant_id,
        username: username.to_string(),
    };
    let raw = serde_json::to_string(&ctx).map_err(|e| Status::internal(e.to_string()))?;
    let mut conn = state.redis.clone();
    let _: Result<(), _> =
        redis::AsyncCommands::set_ex(&mut conn, format!("mfa:login:{op_id}"), raw, 300u64)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;
    Ok(LoginResponse {
        token_type: auth_v1::TokenType::Bearer as i32,
        access_token: String::new(),
        expires_in: 0,
        refresh_token: None,
        scope: None,
        refresh_expires_in: None,
        id_token: None,
        mfa_operation_id: Some(op_id),
        session_id: None,
        mfa_enrollment_required: None,
        must_change_password: None,
        device_token: None,
        dpop_jkt: None,
        mtls_x5t_s256: None,
    })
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
        let ip = client_ip(request.metadata()).to_string();
        let req = request.into_inner();
        let ip = ip.as_str();
        match auth_v1::GrantType::try_from(req.grant_type) {
            Ok(auth_v1::GrantType::Password) => match self.grant_password(&req, ip).await? {
                PasswordGrant::Challenge(resp) => Ok(Response::new(resp)),
                PasswordGrant::Tokens {
                    payload,
                    access,
                    refresh,
                    access_secs,
                    refresh_secs,
                } => {
                    // Redis 令牌族登记（白名单 + 刷新行）。
                    let store = self.state.tokens(crate::token::ClientType::Admin);
                    store
                        .add_token_pair(payload.user_id, &payload.jti, &access, refresh.as_deref())
                        .await
                        .map_err(Status::internal)?;
                    Ok(Response::new(login_response(
                        &payload,
                        access,
                        refresh,
                        access_secs,
                        refresh_secs,
                    )))
                }
            },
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

    async fn list_risk_events(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListRiskEventsResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            store::entities::sys_risk_events::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListRiskEventsResponse {
            total: total as u32,
            items: rows.into_iter().map(risk_event_proto).collect(),
        }))
    }

    async fn list_hook_deliveries(
        &self,
        request: Request<ListHookDeliveriesRequest>,
    ) -> Result<Response<ListHookDeliveriesResponse>, Status> {
        let req = request.into_inner();
        let mut q = store::entities::sys_hook_deliveries::Entity::find();
        if !req.event_type.is_empty() {
            q = q.filter(
                store::entities::sys_hook_deliveries::Column::EventType.eq(&req.event_type),
            );
        }
        let page = i64::from(req.page.max(1));
        let size = i64::from(req.page_size.clamp(1, 200));
        let total = q.clone().count(&self.state.db).await.map_err(db_status)?;
        let rows = q
            .order_by_desc(store::entities::sys_hook_deliveries::Column::Id)
            .offset(Some(((page - 1) * size) as u64))
            .limit(Some(size as u64))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(ListHookDeliveriesResponse {
            total: total as i64,
            items: rows.into_iter().map(hook_delivery_proto).collect(),
        }))
    }

    async fn list_o_auth_consents(
        &self,
        request: Request<ListOAuthConsentsRequest>,
    ) -> Result<Response<ListOAuthConsentsResponse>, Status> {
        let req = request.into_inner();
        let rows = store::entities::sys_oauth_consents::Entity::find()
            .filter(store::entities::sys_oauth_consents::Column::UserId.eq(req.user_id))
            .filter(store::entities::sys_oauth_consents::Column::RevokedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        // 展示名取应用库（client_id → name/logo）。
        let apps = store::entities::iam_applications::Entity::find()
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let names: std::collections::HashMap<String, &store::entities::iam_applications::Model> =
            apps.iter().map(|a| (a.client_id.clone(), a)).collect();
        let items = rows
            .into_iter()
            .map(|c| {
                let app = names.get(&c.client_id);
                let fallback = c.client_id.clone();
                OAuthConsentItem {
                    client_id: c.client_id,
                    client_name: app.map(|a| a.name.clone()).unwrap_or(fallback),
                    scope: c.scope.unwrap_or_default(),
                    granted_at: c.granted_at.and_then(crate::state::ts_to_proto),
                }
            })
            .collect();
        Ok(Response::new(ListOAuthConsentsResponse { items }))
    }

    async fn revoke_o_auth_consent(
        &self,
        request: Request<RevokeOAuthConsentRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let rows = store::entities::sys_oauth_consents::Entity::find()
            .filter(store::entities::sys_oauth_consents::Column::UserId.eq(req.user_id))
            .filter(store::entities::sys_oauth_consents::Column::ClientId.eq(&req.client_id))
            .filter(store::entities::sys_oauth_consents::Column::RevokedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        for row in rows {
            let mut active: store::entities::sys_oauth_consents::ActiveModel = row.into();
            active.revoked_at = Set(Some(store::now()));
            active.update(&self.state.db).await.map_err(db_status)?;
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn send_invitation_mail(
        &self,
        _request: Request<SendInvitationMailRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        // 邮件通道为外部集成接缝（SMTP 未移植）——邀请 token 由 BFF 返回
        // 给调用方自行转发；此处记录后直接应答成功。
        tracing::info!(target: "invitation", "invitation mail requested (mail channel seam)");
        Ok(Response::new(pbjson_types::Empty {}))
    }

    // ── 注册自助链（验证码场景缓存见 verification_code.rs；邮件/
    //    短信通道为外部接缝——码走 tracing 日志，流程本身完整可用）──

    async fn send_register_code(
        &self,
        request: Request<SendVerificationCodeRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let ip = client_ip(request.metadata()).to_string();
        let req = request.into_inner();
        let email = normalize_email(&req.email);
        if email.is_empty() {
            return Err(bad("email is required"));
        }
        // 邮箱已被占用 → 拒绝（发码阶段即拦，缩短反馈回路）。
        let taken = sys_users::Entity::find()
            .filter(sys_users::Column::Email.eq(&email))
            .filter(sys_users::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?;
        if taken.is_some() {
            return Err(bad("email already registered"));
        }
        verification_code::issue(&self.state, verification_code::SCENE_REGISTER, &email, &ip)
            .await?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn register_by_code(
        &self,
        request: Request<RegisterByCodeRequest>,
    ) -> Result<Response<RegisterUserResponse>, Status> {
        let req = request.into_inner();
        let email = normalize_email(&req.email);
        if email.is_empty() {
            return Err(bad("email is required"));
        }
        let password = req.password.clone();
        if password.is_empty() {
            return Err(bad("password is required"));
        }
        let taken = sys_users::Entity::find()
            .filter(sys_users::Column::Email.eq(&email))
            .filter(sys_users::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?;
        if taken.is_some() {
            return Err(bad("email already registered"));
        }
        // 校验验证码（失败不消耗，允许改错）。
        verification_code::verify(
            &self.state,
            verification_code::SCENE_REGISTER,
            &email,
            &req.code,
        )
        .await?;
        let plain = decrypt_login_credential(&password).map_err(|e| bad(&e))?;
        password_policy::validate(&self.state, &plain).await?;
        let user_id = self
            .create_registered_user(
                &req.tenant_code.unwrap_or_default(),
                req.username.as_deref().unwrap_or(""),
                &email,
                &plain,
            )
            .await?;
        Ok(Response::new(RegisterUserResponse { user_id }))
    }

    async fn register_user(
        &self,
        request: Request<RegisterUserRequest>,
    ) -> Result<Response<RegisterUserResponse>, Status> {
        let req = request.into_inner();
        let username = req.username.trim().to_string();
        if username.is_empty() {
            return Err(bad("username required"));
        }
        let password = req.password.clone();
        if password.is_empty() {
            return Err(bad("password required"));
        }
        let email = req.email.clone().unwrap_or_default();
        let plain = decrypt_login_credential(&password).map_err(|e| bad(&e))?;
        password_policy::validate(&self.state, &plain).await?;
        if !email.is_empty() {
            let taken = sys_users::Entity::find()
                .filter(sys_users::Column::Email.eq(&email))
                .filter(sys_users::Column::DeletedAt.is_null())
                .one(&self.state.db)
                .await
                .map_err(db_status)?;
            if taken.is_some() {
                return Err(bad("email already registered"));
            }
        }
        let user_id = self
            .create_registered_user(&req.tenant_code, &username, &email, &plain)
            .await?;
        Ok(Response::new(RegisterUserResponse { user_id }))
    }

    async fn send_password_reset_code(
        &self,
        request: Request<SendVerificationCodeRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let ip = client_ip(request.metadata()).to_string();
        let req = request.into_inner();
        let email = normalize_email(&req.email);
        if email.is_empty() {
            return Err(bad("email is required"));
        }
        verification_code::issue(
            &self.state,
            verification_code::SCENE_RESET_PASSWORD,
            &email,
            &ip,
        )
        .await?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn reset_password_by_code(
        &self,
        request: Request<ResetPasswordByCodeRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let email = normalize_email(&req.email);
        verification_code::verify(
            &self.state,
            verification_code::SCENE_RESET_PASSWORD,
            &email,
            &req.code,
        )
        .await?;
        let plain = decrypt_login_credential(&req.new_password).map_err(|e| bad(&e))?;
        password_policy::validate(&self.state, &plain).await?;
        let hash = hash_password(&plain).map_err(|e| bad(&e))?;
        // 凭据行定位：EMAIL 标识行优先；管理员建户用户（只有 USERNAME
        // 行）按邮箱反查用户后取其任一凭据行。
        let by_email = sys_user_credentials::Entity::find()
            .filter(sys_user_credentials::Column::DeletedAt.is_null())
            .filter(sys_user_credentials::Column::Identifier.eq(&email))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let row = match by_email
            .into_iter()
            .find(|r| r.identity_type.as_deref() == Some("EMAIL"))
        {
            Some(row) => Some(row),
            None => {
                let user = sys_users::Entity::find()
                    .filter(sys_users::Column::Email.eq(&email))
                    .filter(sys_users::Column::DeletedAt.is_null())
                    .one(&self.state.db)
                    .await
                    .map_err(db_status)?;
                match user.map(|u| u.id) {
                    Some(uid) => sys_user_credentials::Entity::find()
                        .filter(sys_user_credentials::Column::DeletedAt.is_null())
                        .filter(sys_user_credentials::Column::UserId.eq(uid))
                        .one(&self.state.db)
                        .await
                        .map_err(db_status)?,
                    None => None,
                }
            }
        };
        let Some(row) = row else {
            return Err(not_found("user credential"));
        };
        let revoked_user = row.user_id;
        let mut active: sys_user_credentials::ActiveModel = row.into();
        active.credential = Set(Some(hash));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        // 密码重置即全端踢出（旧令牌族吊销）。
        if let Some(uid) = revoked_user {
            let _ = self
                .state
                .tokens(crate::token::ClientType::Admin)
                .revoke_user_tokens(uid)
                .await;
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn send_email_bind_code(
        &self,
        request: Request<SendEmailBindCodeRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let ip = client_ip(request.metadata()).to_string();
        let req = request.into_inner();
        let email = normalize_email(&req.email);
        if email.is_empty() {
            return Err(bad("email is required"));
        }
        verification_code::issue(
            &self.state,
            verification_code::SCENE_EMAIL_BIND,
            &email,
            &ip,
        )
        .await?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn confirm_email_bind(
        &self,
        request: Request<ConfirmEmailBindRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let uid = operator_of(request.metadata());
        let req = request.into_inner();
        let email = normalize_email(&req.email);
        verification_code::verify(
            &self.state,
            verification_code::SCENE_EMAIL_BIND,
            &email,
            &req.code,
        )
        .await?;
        if uid <= 0 {
            return Err(unauthorized("operator required"));
        }
        let row = sys_users::Entity::find_by_id(uid)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user"))?;
        let mut active: sys_users::ActiveModel = row.into();
        active.email = Set(Some(email));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    // ── OTP 登录（login_otp 场景收码 → 账号定位 → 登录链）────────────

    async fn send_login_otp_code(
        &self,
        request: Request<SendLoginOtpCodeRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let ip = client_ip(request.metadata()).to_string();
        let req = request.into_inner();
        let user = self.find_user_by_account(&req.account).await?;
        let target = user
            .email
            .clone()
            .or(user.mobile.clone())
            .filter(|t| !t.is_empty())
            .ok_or_else(|| bad("account has no email/mobile for code delivery"))?;
        verification_code::issue(
            &self.state,
            verification_code::SCENE_LOGIN_OTP,
            &target,
            &ip,
        )
        .await?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn login_by_otp(
        &self,
        request: Request<LoginByOtpRequest>,
    ) -> Result<Response<LoginResponse>, Status> {
        let req = request.into_inner();
        let user = self.find_user_by_account(&req.account).await?;
        let target = user
            .email
            .clone()
            .or(user.mobile.clone())
            .filter(|t| !t.is_empty())
            .ok_or_else(|| bad("account has no email/mobile for code delivery"))?;
        verification_code::verify(
            &self.state,
            verification_code::SCENE_LOGIN_OTP,
            &target,
            &req.code,
        )
        .await?;
        if user.status.as_deref() != Some("NORMAL") {
            return Err(forbidden("user is not active"));
        }
        let mut role_codes = Vec::new();
        resolve_authority(
            &self.state.db,
            user.id,
            REQUIRED_PERMISSION,
            &mut role_codes,
        )
        .await
        .map_err(auth_status_err)?;
        let payload = UserTokenPayload {
            user_id: user.id,
            tenant_id: user.tenant_id.unwrap_or(0),
            username: user.username.clone().unwrap_or_default(),
            jti: uuid::Uuid::now_v7().to_string(),
            roles: role_codes,
            ..Default::default()
        };
        let (access, refresh) = self.mint_pair(&payload);
        let store = self.state.tokens(crate::token::ClientType::Admin);
        store
            .add_token_pair(payload.user_id, &payload.jti, &access, refresh.as_deref())
            .await
            .map_err(Status::internal)?;
        Ok(Response::new(login_response(
            &payload,
            access,
            refresh,
            self.state.cfg.admin_access_secs,
            self.state.cfg.admin_refresh_secs,
        )))
    }

    // ── 管理面：impersonate / token 管理 / 锁定查询 ─────────────────

    async fn impersonate_user(
        &self,
        request: Request<ImpersonateUserRequest>,
    ) -> Result<Response<LoginResponse>, Status> {
        // 操作者须已登录（宿主管理台的"以该用户身份进入"）。
        let operator = operator_of(request.metadata());
        if operator <= 0 {
            return Err(unauthorized("operator required"));
        }
        let req = request.into_inner();
        let user = sys_users::Entity::find_by_id(req.user_id)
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
            user.id,
            REQUIRED_PERMISSION,
            &mut role_codes,
        )
        .await
        .map_err(auth_status_err)?;
        let payload = UserTokenPayload {
            user_id: user.id,
            tenant_id: user.tenant_id.unwrap_or(0),
            username: user.username.clone().unwrap_or_default(),
            jti: uuid::Uuid::now_v7().to_string(),
            roles: role_codes,
            ..Default::default()
        };
        let (access, refresh) = self.mint_pair(&payload);
        let store = self.state.tokens(crate::token::ClientType::Admin);
        store
            .add_token_pair(payload.user_id, &payload.jti, &access, refresh.as_deref())
            .await
            .map_err(Status::internal)?;
        tracing::info!(operator, target = req.user_id, reason = %req.reason, "impersonation session minted");
        Ok(Response::new(login_response(
            &payload,
            access,
            refresh,
            self.state.cfg.admin_access_secs,
            self.state.cfg.admin_refresh_secs,
        )))
    }

    async fn block_token(
        &self,
        request: Request<BlockTokenRequest>,
    ) -> Result<Response<BlockTokenResponse>, Status> {
        let req = request.into_inner();
        let jti = match req.target {
            Some(auth_v1::block_token_request::Target::Jti(j)) => j,
            Some(auth_v1::block_token_request::Target::Token(t)) => t,
            None => return Err(bad("target required")),
        };
        let ttl = req.duration.as_ref().map(|d| d.seconds.max(0) as u64);
        let store = self
            .state
            .tokens(crate::token::ClientType::from_i32(req.client_type));
        store
            .block_token(&jti, &req.reason, ttl)
            .await
            .map_err(Status::internal)?;
        let blocked_until = ttl.map(|secs| pbjson_types::Timestamp {
            seconds: store::now().timestamp() + secs as i64,
            nanos: 0,
        });
        Ok(Response::new(BlockTokenResponse { blocked_until }))
    }

    async fn unblock_token(
        &self,
        request: Request<UnblockTokenRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let jti = match req.target {
            Some(auth_v1::unblock_token_request::Target::Jti(j)) => j,
            Some(auth_v1::unblock_token_request::Target::Token(t)) => t,
            None => return Err(bad("target required")),
        };
        let store = self
            .state
            .tokens(crate::token::ClientType::from_i32(req.client_type));
        store.unblock_token(&jti).await.map_err(Status::internal)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn revoke_token_by_id(
        &self,
        request: Request<RevokeTokenByIdRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let store = self.state.tokens(crate::token::ClientType::from_i32(
            req.client_type.unwrap_or(0),
        ));
        store
            .revoke_by_jti(req.user_id.unwrap_or(0), &req.jti)
            .await
            .map_err(Status::internal)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn validate_api_token(
        &self,
        request: Request<ValidateApiTokenRequest>,
    ) -> Result<Response<ValidateApiTokenResponse>, Status> {
        let req = request.into_inner();
        let hash = crate::service::oidc_service::sha256_hex(&req.token);
        let row = sys_api_tokens::Entity::find()
            .filter(sys_api_tokens::Column::TokenHash.eq(hash))
            .filter(sys_api_tokens::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?;
        let now = store::now();
        let hit = row.filter(|r| {
            r.status.as_deref().unwrap_or("ENABLED") == "ENABLED"
                && r.expires_at.map(|e| e > now).unwrap_or(true)
        });
        Ok(Response::new(ValidateApiTokenResponse {
            valid: hit.is_some(),
            payload: None,
            scopes: hit
                .and_then(|r| serde_json::from_value::<Vec<String>>(r.scopes).ok())
                .unwrap_or_default(),
        }))
    }

    async fn get_login_lockout(
        &self,
        request: Request<GetLoginLockoutRequest>,
    ) -> Result<Response<GetLoginLockoutResponse>, Status> {
        let req = request.into_inner();
        let username = req.username;
        let ip = req.ip;
        // 与 BFF login_rate_limiter 同键族（cms:login:fail:*）。
        let mut conn = self.state.redis.clone();
        let user_cnt: i64 =
            redis::AsyncCommands::get(&mut conn, format!("cms:login:fail:user:{}", username))
                .await
                .unwrap_or(None)
                .unwrap_or(0);
        let ip_cnt: i64 = redis::AsyncCommands::get(&mut conn, format!("cms:login:fail:ip:{}", ip))
            .await
            .unwrap_or(None)
            .unwrap_or(0);
        let failures = user_cnt.max(ip_cnt);
        let locked = failures >= LOGIN_FAIL_THRESHOLD;
        let mut remaining_seconds = 0i32;
        if locked {
            let ttl: i64 = redis::AsyncCommands::ttl(
                &mut self.state.redis.clone(),
                format!("cms:login:fail:user:{}", username),
            )
            .await
            .unwrap_or(0);
            remaining_seconds = ttl.max(0) as i32;
        }
        Ok(Response::new(GetLoginLockoutResponse {
            locked,
            remaining_seconds,
            failure_count: failures as i32,
        }))
    }

    async fn unlock_login_lockout(
        &self,
        request: Request<UnlockLoginLockoutRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let mut conn = self.state.redis.clone();
        let _: Result<i64, _> = redis::AsyncCommands::del(
            &mut conn,
            vec![
                format!("cms:login:fail:user:{}", req.username),
                format!("cms:login:fail:ip:{}", req.ip),
            ],
        )
        .await;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    // register_user / otp / passkey / sessions /
    // trusted-devices / lockout 管理面：随各自批次落地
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

/// 操作者来源 IP（BFF 登录面经 x-forwarded-for 透传；缺省空串）。
fn client_ip(metadata: &tonic::metadata::MetadataMap) -> &str {
    metadata
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
}

fn normalize_email(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}

impl AuthenticationService {
    /// 账号三定位（邮箱/手机/用户名，fail-closed 空账号）。
    async fn find_user_by_account(&self, account: &str) -> Result<sys_users::Model, Status> {
        let account = account.trim();
        if account.is_empty() {
            return Err(bad("account required"));
        }
        sys_users::Entity::find()
            .filter(sys_users::Column::DeletedAt.is_null())
            .filter(
                Condition::any()
                    .add(sys_users::Column::Email.eq(account))
                    .add(sys_users::Column::Mobile.eq(account))
                    .add(sys_users::Column::Username.eq(account)),
            )
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user"))
    }

    /// 注册落户：租户码解析 → 唯一用户名 → NORMAL 用户 + 默认角色
    /// （REGISTER_DEFAULT_ROLE_CODES 环境变量，缺省 federation:user）
    /// + USERNAME/EMAIL 凭据行。
    async fn create_registered_user(
        &self,
        tenant_code: &str,
        username: &str,
        email: &str,
        plain_password: &str,
    ) -> Result<i64, Status> {
        let tenant_id = if tenant_code.is_empty() {
            0
        } else {
            sys_tenants::Entity::find()
                .filter(sys_tenants::Column::Code.eq(tenant_code))
                .filter(sys_tenants::Column::DeletedAt.is_null())
                .one(&self.state.db)
                .await
                .map_err(db_status)?
                .map(|t| t.id)
                .unwrap_or(0)
        };
        let username = self.unique_username(username).await?;
        let role_codes: Vec<String> = std::env::var("REGISTER_DEFAULT_ROLE_CODES")
            .unwrap_or_else(|_| "federation:user".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let mut role_ids = Vec::new();
        for code in &role_codes {
            if let Some(r) = sys_roles::Entity::find()
                .filter(sys_roles::Column::Code.eq(code))
                .filter(sys_roles::Column::DeletedAt.is_null())
                .one(&self.state.db)
                .await
                .map_err(db_status)?
            {
                role_ids.push(r.id);
            }
        }
        let user = sys_users::ActiveModel {
            tenant_id: Set(Some(tenant_id)),
            username: Set(Some(username.clone())),
            nickname: Set(Some(username.clone())),
            email: Set((!email.is_empty()).then(|| email.to_string())),
            status: Set(Some("NORMAL".to_string())),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = user.insert(&self.state.db).await.map_err(db_status)?;
        let cred_hash = hash_password(plain_password).map_err(|e| bad(&e))?;
        let cred = sys_user_credentials::ActiveModel {
            tenant_id: Set(Some(tenant_id)),
            user_id: Set(Some(row.id)),
            identity_type: Set(Some("USERNAME".to_string())),
            identifier: Set(Some(username.clone())),
            credential_type: Set(Some("PASSWORD".to_string())),
            credential: Set(Some(cred_hash.clone())),
            is_primary: Set(Some(true)),
            status: Set(Some("ENABLED".to_string())),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        cred.insert(&self.state.db).await.map_err(db_status)?;
        if !email.is_empty() {
            let cred = sys_user_credentials::ActiveModel {
                tenant_id: Set(Some(tenant_id)),
                user_id: Set(Some(row.id)),
                identity_type: Set(Some("EMAIL".to_string())),
                identifier: Set(Some(email.to_string())),
                credential_type: Set(Some("PASSWORD".to_string())),
                credential: Set(Some(cred_hash)),
                is_primary: Set(Some(false)),
                status: Set(Some("ENABLED".to_string())),
                created_at: Set(Some(store::now())),
                ..Default::default()
            };
            cred.insert(&self.state.db).await.map_err(db_status)?;
        }
        for rid in role_ids {
            let binding = sys_user_roles::ActiveModel {
                tenant_id: Set((tenant_id > 0).then_some(tenant_id)),
                user_id: Set(row.id),
                role_id: Set(rid),
                status: Set("ACTIVE".to_string()),
                source: Set("MANUAL".to_string()),
                is_primary: Set(false),
                assigned_at: Set(Some(store::now())),
                ..Default::default()
            };
            binding.insert(&self.state.db).await.map_err(db_status)?;
        }
        hook_engine::emit(&self.state, "user.created", tenant_id, 0, row.id);
        Ok(row.id)
    }

    /// 用户名唯一化（撞名追加序号，对齐参考 uniqueUsername）。
    async fn unique_username(&self, base: &str) -> Result<String, Status> {
        let mut candidate = base.to_string();
        let mut n = 1;
        loop {
            let taken = sys_users::Entity::find()
                .filter(sys_users::Column::Username.eq(&candidate))
                .filter(sys_users::Column::DeletedAt.is_null())
                .one(&self.state.db)
                .await
                .map_err(db_status)?;
            if taken.is_none() {
                return Ok(candidate);
            }
            n += 1;
            candidate = format!("{base}{n}");
        }
    }

    /// 风险观测台账写入（fail-open：任何失败只记日志）。
    async fn write_risk_event(
        &self,
        user_id: i64,
        username: &str,
        ip: &str,
        level: &str,
        reason: &str,
    ) {
        let active = sys_risk_events::ActiveModel {
            tenant_id: Set(None),
            user_id: Set((user_id > 0).then_some(user_id)),
            username: Set(Some(username.to_string())),
            ip: Set(Some(ip.to_string())),
            user_agent: Set(None),
            device_fingerprint: Set(None),
            level: Set(Some(level.to_string())),
            score: Set(Some(15)),
            reason: Set(Some(reason.to_string())),
            deny: Set(Some(false)),
            require_mfa: Set(Some(false)),
            observe_only: Set(Some(true)),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        if let Err(e) = active.insert(&self.state.db).await {
            tracing::warn!(error = %e, "risk event insert failed");
        }
    }
}
