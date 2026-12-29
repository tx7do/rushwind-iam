//! The OIDC protocol orchestration (the reference's oidc_service.go
//! P2 face): authorize validation (redirect 白名单精确匹配 + PKCE 强制),
//! the built-in login page verification, the authorization-code /
//! refresh_token / client_credentials grants, the refresh registry
//! (`iam:oidc:rt:`), userinfo, and the browser session store.
//!
//! 安全语义（改动前必读，对齐 Go AGENTS 第 9 节）：
//! - redirect_uri 白名单**精确**匹配；错误回跳只在回调已过白名单
//!   （redirectTrusted）时发生，否则直接 400——open redirect 防线，勿删；
//! - 授权码一次性（used 标记原子消费，重放拒绝）；
//! - PKCE 强制（S256/plain；verifier 语法 43~128）；
//! - 登录门槛与控制台同口径（需 sys:access_backend）；
//! - refresh opaque 32B，服务端 Redis 登记（TTL 8h），旋转即失效、
//!   重用拒绝、范围不放大。

use base64::Engine as _;
use chrono::Utc;
use rand::RngCore as _;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde_json::{json, Value};
use sha2::Digest as _;

use crate::service::oidc_ext::{AuthorizeRequest, OidcError, TokenRequest};
use crate::state::AppState;
use store::entities::{
    iam_applications, iam_authorization_codes, sys_roles, sys_user_credentials, sys_user_roles,
    sys_users,
};

/// 会话 Cookie 名（Go auth_cookies.go 同名）。
pub const SESSION_COOKIE: &str = "iam_session";

/// OIDC 运行时（issuer + 签发器）——协议面装配产物，AppState 持有。
pub struct OidcRuntime {
    pub issuer: String,
    pub issuer_implicit: bool,
    pub issuer_from_env: bool,
    pub token_issuer: oidc::token::TokenIssuer,
}

impl OidcRuntime {
    /// 装配：issuer 缺省 `http://localhost:7790`；签名密钥走
    /// `OIDC_SIGNING_KEY_FILE`，未配置用内置 devkey 并显著告警。
    pub fn assemble(cfg: &crate::config::Config) -> Option<Self> {
        let issuer = if cfg.oidc_issuer.is_empty() {
            "http://localhost:7790".to_string()
        } else {
            cfg.oidc_issuer.clone()
        };
        let (pem, implicit) = load_signing_key(cfg);
        if implicit {
            eprintln!(
                "[core-service] WARNING: OIDC signing key not configured \
                 (OIDC_SIGNING_KEY_FILE) — using the bundled development key; \
                 its private half ships with the source and MUST be overridden \
                 in production"
            );
        }
        let token_issuer = oidc::token::TokenIssuer::new(&pem, "", &issuer).ok()?;
        Some(Self {
            issuer,
            issuer_implicit: implicit,
            issuer_from_env: !cfg.oidc_issuer.is_empty(),
            token_issuer,
        })
    }
}

/// PEM 加载（文件路径优先；隐式 devkey 返回 true）。
fn load_signing_key(cfg: &crate::config::Config) -> (String, bool) {
    for path in [&cfg.oidc_signing_key_file, &cfg.oidc_prev_signing_key_file] {
        if !path.is_empty() {
            if let Ok(pem) = std::fs::read_to_string(path) {
                return (pem, false);
            }
        }
    }
    (oidc::devkey::DEV_SIGNING_KEY_PEM.to_string(), true)
}

// ── jsonb 字符串数组助手 ────────────────────────────────────────────

pub fn json_str_list(v: &serde_json::Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn contains_exact(list: &[String], item: &str) -> bool {
    list.iter().any(|x| x == item)
}

pub fn sha256_hex(s: &str) -> String {
    let digest = sha2::Sha256::digest(s.as_bytes());
    hex::encode(digest)
}

pub fn random_token_32() -> String {
    let mut b = [0u8; 32];
    rand::rng().fill_bytes(&mut b);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

// ── 应用查询 ────────────────────────────────────────────────────────

pub async fn application_by_client_id(
    state: &AppState,
    client_id: &str,
) -> Result<Option<iam_applications::Model>, sea_orm::DbErr> {
    iam_applications::Entity::find()
        .filter(iam_applications::Column::ClientId.eq(client_id))
        .one(&state.db)
        .await
}

fn app_redirect_uris(app: &iam_applications::Model) -> Vec<String> {
    json_str_list(&app.redirect_uris)
}

fn app_grant_types(app: &iam_applications::Model) -> Vec<String> {
    json_str_list(&app.grant_types)
}

fn app_scopes(app: &iam_applications::Model) -> Vec<String> {
    let s = json_str_list(&app.scopes);
    if s.is_empty() {
        oidc::supported_scopes()
            .into_iter()
            .map(str::to_string)
            .collect()
    } else {
        s
    }
}

// ── authorize 校验（open redirect 防线的落点）───────────────────────

pub async fn validate_authorize(
    state: &AppState,
    req: &AuthorizeRequest,
) -> Result<bool, OidcError> {
    if req.client_id.is_empty() || req.redirect_uri.is_empty() {
        return Err(OidcError::invalid_request(
            "client_id and redirect_uri are required",
        ));
    }
    let app = application_by_client_id(state, &req.client_id)
        .await
        .map_err(|_| OidcError::server_error("query client failed"))?
        .ok_or_else(|| OidcError::new(oidc::errors::INVALID_CLIENT, "unknown client", 401))?;
    if app.status != "ON" {
        return Err(OidcError::new(
            oidc::errors::UNAUTHORIZED_CLIENT,
            "client is disabled",
            401,
        ));
    }
    // redirect_uri 精确匹配白名单（RFC 6749 §3.1.2.3；前缀/通配是攻击面）。
    if !contains_exact(&app_redirect_uris(&app), &req.redirect_uri) {
        return Err(OidcError::invalid_request("redirect_uri is not registered"));
    }
    let redirect_trusted = true;

    if req.response_type != oidc::RESPONSE_TYPE_CODE {
        return Err(OidcError::new(
            oidc::errors::UNSUPPORTED_RESPONSE_TYPE,
            "only response_type=code is supported",
            400,
        ));
    }
    if !contains_exact(&app_grant_types(&app), oidc::GRANT_TYPE_AUTHORIZATION_CODE) {
        return Err(OidcError::new(
            oidc::errors::UNAUTHORIZED_CLIENT,
            "authorization_code grant is not allowed for this client",
            401,
        ));
    }
    let allowed = app_scopes(&app);
    let allowed_refs: Vec<&str> = allowed.iter().map(String::as_str).collect();
    if !oidc::valid_scope(&req.scope, &allowed_refs) {
        return Err(OidcError::invalid_request("invalid scope"));
    }
    // PKCE：社区版授权码流强制（OAuth 2.1 方向）。
    if req.code_challenge.is_empty() {
        return Err(OidcError::invalid_request(
            "code_challenge (PKCE) is required",
        ));
    }
    let method = if req.code_challenge_method.is_empty() {
        oidc::pkce::PLAIN_METHOD
    } else {
        req.code_challenge_method.as_str()
    };
    if !oidc::supported_code_challenge_methods().contains(&method) {
        return Err(OidcError::invalid_request(
            "unsupported code_challenge_method",
        ));
    }
    // S256 challenge = base64url(32B sha256) = 43 字符；长度校验防注入。
    let len = req.code_challenge.len();
    if !(43..=128).contains(&len) {
        return Err(OidcError::invalid_request("invalid code_challenge length"));
    }
    Ok(redirect_trusted)
}

// ── 授权码签发（一次性语义落库）────────────────────────────────────

pub async fn issue_authorization_code(
    state: &AppState,
    req: &AuthorizeRequest,
    user_id: i64,
    session_id: Option<&str>,
) -> Result<String, OidcError> {
    let code = random_token_32();
    let rec = iam_authorization_codes::ActiveModel {
        code: Set(code.clone()),
        client_id: Set(req.client_id.clone()),
        user_id: Set(user_id),
        redirect_uri: Set(req.redirect_uri.clone()),
        scope: Set(req.scope.clone()),
        code_challenge: Set(Some(req.code_challenge.clone()).filter(|s| !s.is_empty())),
        code_challenge_method: Set(
            Some(req.code_challenge_method.clone()).filter(|s| !s.is_empty())
        ),
        nonce: Set(Some(req.nonce.clone()).filter(|s| !s.is_empty())),
        expires_at: Set(
            store::now() + chrono::Duration::seconds(oidc::token::AUTHORIZATION_CODE_TTL)
        ),
        used: Set(false),
        created_at: Set(Some(store::now())),
        ..Default::default()
    };
    rec.insert(&state.db)
        .await
        .map_err(|_| OidcError::new(oidc::errors::SERVER_ERROR, "store code", 500))?;
    // 码 → 会话映射（码 TTL 即可，兑换时读一次）。
    if let Some(sid) = session_id.filter(|s| !s.is_empty()) {
        let conn = state.redis.clone();
        let _: Result<String, _> = redis::AsyncCommands::set_ex(
            &mut conn.clone(),
            code_session_key(&code),
            sid,
            (oidc::token::AUTHORIZATION_CODE_TTL + 30) as u64,
        )
        .await;
    }
    Ok(code)
}

fn code_session_key(code: &str) -> String {
    format!("iam:oidc:codesess:{code}")
}

// ── 内置登录页验证（明文直连；HTTPS 部署）───────────────────────────

/// 返回 (user_id, mfa_required)。密码错误/账号不可用统一语义防枚举。
/// TOTP 二段式随 Phase 3 接线（mfa_required 恒 false）。
pub async fn verify_login_form(
    state: &AppState,
    username: &str,
    password: &str,
    _mfa_code: &str,
) -> Result<(i64, bool), OidcError> {
    if username.is_empty() || password.is_empty() {
        return Err(OidcError::invalid_request(
            "username and password are required",
        ));
    }
    let cred = sys_user_credentials::Entity::find()
        .filter(
            sea_orm::Condition::all()
                .add(sys_user_credentials::Column::IdentityType.eq("USERNAME"))
                .add(sys_user_credentials::Column::Identifier.eq(username)),
        )
        .one(&state.db)
        .await
        .map_err(|_| OidcError::server_error("query credential failed"))?;
    let Some(cred) = cred else {
        store::crypto::dummy_verify();
        return Err(OidcError::new(
            oidc::errors::ACCESS_DENIED,
            "invalid username or password",
            401,
        ));
    };
    if cred.status.as_deref() != Some("ENABLED") {
        store::crypto::dummy_verify();
        return Err(OidcError::new(
            oidc::errors::ACCESS_DENIED,
            "invalid username or password",
            401,
        ));
    }
    let stored = cred.credential.unwrap_or_default();
    if !store::crypto::verify_password(password, &stored) {
        return Err(OidcError::new(
            oidc::errors::ACCESS_DENIED,
            "invalid username or password",
            401,
        ));
    }
    let user_id = cred.user_id.unwrap_or(0);
    let user = sys_users::Entity::find_by_id(user_id)
        .one(&state.db)
        .await
        .map_err(|_| OidcError::server_error("query user failed"))?;
    let Some(user) = user else {
        return Err(OidcError::new(
            oidc::errors::ACCESS_DENIED,
            "invalid username or password",
            401,
        ));
    };
    if user.status.as_deref() != Some("NORMAL") {
        return Err(OidcError::new(
            oidc::errors::ACCESS_DENIED,
            "invalid username or password",
            401,
        ));
    }
    // 登录门槛与控制台同口径。
    if !has_backend_access(state, user_id).await {
        return Err(OidcError::new(
            oidc::errors::ACCESS_DENIED,
            "insufficient authority",
            403,
        ));
    }
    Ok((user_id, false))
}

/// 登录门槛：用户角色的权限绑定须持 sys:access_backend（与控制台同口径）。
pub async fn has_backend_access(state: &AppState, user_id: i64) -> bool {
    use store::entities::{sys_permissions, sys_role_permissions};
    let bindings = sys_user_roles::Entity::find()
        .filter(sys_user_roles::Column::UserId.eq(user_id))
        .all(&state.db)
        .await
        .unwrap_or_default();
    let role_ids: Vec<i64> = bindings.iter().map(|b| b.role_id).collect();
    if role_ids.is_empty() {
        return false;
    }
    let permission_ids: Vec<i64> = sys_role_permissions::Entity::find()
        .filter(
            sea_orm::Condition::all()
                .add(sys_role_permissions::Column::RoleId.is_in(role_ids))
                .add(sys_role_permissions::Column::Status.eq("ON")),
        )
        .all(&state.db)
        .await
        .unwrap_or_default()
        .iter()
        .map(|b| b.permission_id)
        .collect();
    if permission_ids.is_empty() {
        return false;
    }
    let codes: Vec<String> = sys_permissions::Entity::find()
        .filter(sys_permissions::Column::Id.is_in(permission_ids))
        .all(&state.db)
        .await
        .unwrap_or_default()
        .iter()
        .map(|p| p.code.clone())
        .collect();
    codes.iter().any(|c| c == "sys:access_backend")
}

/// 会话建档用的 (username, tenant_id)。
pub async fn session_user_name(state: &AppState, user_id: i64) -> Option<(String, i64)> {
    let user = sys_users::Entity::find_by_id(user_id)
        .one(&state.db)
        .await
        .ok()??;
    Some((
        user.username.clone().unwrap_or_default(),
        user.tenant_id.unwrap_or(0),
    ))
}

pub async fn role_codes_of(state: &AppState, user_id: i64) -> Vec<String> {
    let bindings = sys_user_roles::Entity::find()
        .filter(sys_user_roles::Column::UserId.eq(user_id))
        .all(&state.db)
        .await
        .unwrap_or_default();
    let role_ids: Vec<i64> = bindings.iter().map(|b| b.role_id).collect();
    if role_ids.is_empty() {
        return Vec::new();
    }
    let roles = sys_roles::Entity::find()
        .filter(sys_roles::Column::Id.is_in(role_ids))
        .all(&state.db)
        .await
        .unwrap_or_default();
    roles.iter().filter_map(|r| r.code.clone()).collect()
}

// ── 令牌签发 ────────────────────────────────────────────────────────

async fn user_claims_of(
    state: &AppState,
    user_id: i64,
    session_id: &str,
) -> Result<(sys_users::Model, Vec<String>), OidcError> {
    let user = sys_users::Entity::find_by_id(user_id)
        .one(&state.db)
        .await
        .map_err(|_| OidcError::server_error("query user failed"))?
        .ok_or_else(|| OidcError::new(oidc::errors::INVALID_GRANT, "user unavailable", 400))?;
    let role_codes = role_codes_of(state, user_id).await;
    let _ = session_id;
    Ok((user, role_codes))
}

/// authorization_code grant（client 认证 → 码校验 → PKCE → 原子消费 →
/// 签发 + refresh 登记）。
pub async fn grant_authorization_code(
    state: &AppState,
    rt: &OidcRuntime,
    req: &TokenRequest,
) -> Result<oidc::token::TokenResponse, OidcError> {
    if req.code.is_empty() {
        return Err(OidcError::invalid_request("code is required"));
    }
    let app = authenticate_client(state, &req.client_id, &req.client_secret).await?;
    let rec = iam_authorization_codes::Entity::find()
        .filter(iam_authorization_codes::Column::Code.eq(&req.code))
        .one(&state.db)
        .await
        .map_err(|_| OidcError::server_error("query code failed"))?
        .ok_or_else(|| {
            OidcError::new(
                oidc::errors::INVALID_GRANT,
                "invalid authorization code",
                400,
            )
        })?;
    if rec.used {
        return Err(OidcError::new(
            oidc::errors::INVALID_GRANT,
            "authorization code already used",
            400,
        ));
    }
    if Utc::now().timestamp() > rec.expires_at.timestamp() {
        return Err(OidcError::new(
            oidc::errors::INVALID_GRANT,
            "authorization code expired",
            400,
        ));
    }
    if rec.client_id != app.client_id {
        return Err(OidcError::new(
            oidc::errors::INVALID_GRANT,
            "code was issued to another client",
            400,
        ));
    }
    if req.redirect_uri.is_empty() || req.redirect_uri != rec.redirect_uri {
        return Err(OidcError::new(
            oidc::errors::INVALID_GRANT,
            "redirect_uri mismatch",
            400,
        ));
    }
    if !oidc::pkce::verify(
        &rec.code_challenge.clone().unwrap_or_default(),
        &rec.code_challenge_method.clone().unwrap_or_default(),
        &req.code_verifier,
    ) {
        return Err(OidcError::new(
            oidc::errors::INVALID_GRANT,
            "PKCE verification failed",
            400,
        ));
    }
    // 一次性：原子消费（Where used=false 守卫关闭并发窗口）。
    let won = consume_code_if_unused(state, &rec.code)
        .await
        .map_err(|_| OidcError::server_error("consume code failed"))?;
    if !won {
        return Err(OidcError::new(
            oidc::errors::INVALID_GRANT,
            "authorization code already used",
            400,
        ));
    }
    let sid = code_session_of(state, &rec.code).await.unwrap_or_default();
    let (user, role_codes) = user_claims_of(state, rec.user_id, &sid).await?;
    let claims = oidc::token::UserClaims {
        user_id: user.id,
        tenant_id: user.tenant_id.unwrap_or(0),
        username: user.username.clone().unwrap_or_default(),
        realname: user.realname.clone().unwrap_or_default(),
        nickname: user.nickname.clone().unwrap_or_default(),
        email: user.email.clone().unwrap_or_default(),
        mobile: user.mobile.clone().unwrap_or_default(),
        role_codes,
        session_id: sid.clone(),
        ..Default::default()
    };
    let resp = rt
        .token_issuer
        .issue_tokens(
            &app.client_id,
            &rec.scope,
            &rec.nonce.clone().unwrap_or_default(),
            &claims,
            Utc::now(),
        )
        .map_err(|_| OidcError::server_error("issue tokens failed"))?;
    if let Some(refresh) = &resp.refresh_token {
        store_refresh_token(
            state,
            refresh,
            &app.client_id,
            rec.user_id,
            &rec.scope,
            &sid,
        )
        .await;
    }
    Ok(resp)
}

/// refresh_token grant：登记反查 → 原子消费（旋转）→ 重签（scope 不放大）。
pub async fn grant_refresh_token(
    state: &AppState,
    rt: &OidcRuntime,
    req: &TokenRequest,
) -> Result<oidc::token::TokenResponse, OidcError> {
    if req.refresh_token.is_empty() {
        return Err(OidcError::invalid_request("refresh_token is required"));
    }
    let app = authenticate_client(state, &req.client_id, &req.client_secret).await?;
    let Some(rec) = get_refresh_record(state, &req.refresh_token).await else {
        return Err(OidcError::new(
            oidc::errors::INVALID_GRANT,
            "invalid refresh token",
            400,
        ));
    };
    if rec.cid != app.client_id {
        return Err(OidcError::new(
            oidc::errors::INVALID_GRANT,
            "refresh token was issued to another client",
            400,
        ));
    }
    // 旋转：先删旧登记（重放拒绝的落点），成功后才签发。
    revoke_refresh_token(state, &req.refresh_token).await;
    // scope 不放大：请求 scope 必须是原授权范围的子集。
    let scope = if req.scope.is_empty() {
        rec.scope.clone()
    } else {
        let granted: Vec<&str> = rec.scope.split_whitespace().collect();
        if req.scope.split_whitespace().any(|s| !granted.contains(&s)) {
            return Err(OidcError::invalid_request("scope exceeds original grant"));
        }
        req.scope.clone()
    };
    let (user, role_codes) = user_claims_of(state, rec.uid, &rec.sid).await?;
    let claims = oidc::token::UserClaims {
        user_id: user.id,
        tenant_id: user.tenant_id.unwrap_or(0),
        username: user.username.clone().unwrap_or_default(),
        realname: user.realname.clone().unwrap_or_default(),
        nickname: user.nickname.clone().unwrap_or_default(),
        email: user.email.clone().unwrap_or_default(),
        mobile: user.mobile.clone().unwrap_or_default(),
        role_codes,
        session_id: rec.sid.clone(),
        ..Default::default()
    };
    let resp = rt
        .token_issuer
        .issue_tokens(&app.client_id, &scope, "", &claims, Utc::now())
        .map_err(|_| OidcError::server_error("issue tokens failed"))?;
    if let Some(new_rt) = &resp.refresh_token {
        store_refresh_token(state, new_rt, &app.client_id, rec.uid, &scope, &rec.sid).await;
    }
    Ok(resp)
}

/// client_credentials grant（M2M；scope 按应用白名单收窄）。
pub async fn grant_client_credentials(
    state: &AppState,
    rt: &OidcRuntime,
    req: &TokenRequest,
) -> Result<oidc::token::TokenResponse, OidcError> {
    let app = authenticate_client(state, &req.client_id, &req.client_secret).await?;
    let allowed = app_scopes(&app);
    let allowed_refs: Vec<&str> = allowed.iter().map(String::as_str).collect();
    let scope = if req.scope.is_empty() {
        String::new()
    } else {
        let granted: Vec<&str> = req.scope.split_whitespace().collect();
        let narrowed: Vec<&str> = granted
            .into_iter()
            .filter(|s| allowed_refs.contains(s))
            .collect();
        narrowed.join(" ")
    };
    rt.token_issuer
        .issue_client_credentials_token(&app.client_id, app.tenant_id, &scope, Utc::now())
        .map_err(|_| OidcError::server_error("issue tokens failed"))
}

/// client 认证：client_id + client_secret（sha256 hash constant-time 比对）。
pub async fn authenticate_client(
    state: &AppState,
    client_id: &str,
    client_secret: &str,
) -> Result<iam_applications::Model, OidcError> {
    if client_id.is_empty() || client_secret.is_empty() {
        return Err(OidcError::new(
            oidc::errors::INVALID_CLIENT,
            "client authentication required",
            401,
        ));
    }
    let app = application_by_client_id(state, client_id)
        .await
        .map_err(|_| OidcError::server_error("query client failed"))?
        .ok_or_else(|| OidcError::new(oidc::errors::INVALID_CLIENT, "unknown client", 401))?;
    let hash = app.client_secret_hash.clone().unwrap_or_default();
    if hash.is_empty() {
        return Err(OidcError::new(
            oidc::errors::INVALID_CLIENT,
            "client secret not configured",
            401,
        ));
    }
    // constant-time：sha256 摘要比较（hex 常量时间近似——长度固定 64）。
    if !constant_time_eq(sha256_hex(client_secret).as_bytes(), hash.as_bytes()) {
        return Err(OidcError::new(
            oidc::errors::INVALID_CLIENT,
            "invalid client credentials",
            401,
        ));
    }
    Ok(app)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

// ── refresh 登记（iam:oidc:rt:）────────────────────────────────────

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct StoredRefresh {
    pub cid: String,
    pub uid: i64,
    pub scope: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sid: String,
}

pub fn refresh_key(token: &str) -> String {
    format!("iam:oidc:rt:{token}")
}

pub async fn store_refresh_token(
    state: &AppState,
    token: &str,
    client_id: &str,
    user_id: i64,
    scope: &str,
    session_id: &str,
) {
    let rec = StoredRefresh {
        cid: client_id.to_string(),
        uid: user_id,
        scope: scope.to_string(),
        sid: session_id.to_string(),
    };
    let Ok(raw) = serde_json::to_string(&rec) else {
        return;
    };
    let mut conn = state.redis.clone();
    let _: Result<(), _> = redis::AsyncCommands::set_ex(
        &mut conn,
        refresh_key(token),
        raw,
        oidc::token::REFRESH_TOKEN_TTL as u64,
    )
    .await;
}

async fn get_refresh_record(state: &AppState, token: &str) -> Option<StoredRefresh> {
    let mut conn = state.redis.clone();
    let raw: Option<String> = redis::AsyncCommands::get(&mut conn, refresh_key(token))
        .await
        .ok()?;
    serde_json::from_str(raw.as_deref()?).ok()
}

pub async fn revoke_refresh_token(state: &AppState, token: &str) {
    if token.is_empty() {
        return;
    }
    let mut conn = state.redis.clone();
    let _: Result<i64, _> = redis::AsyncCommands::del(&mut conn, refresh_key(token)).await;
}

async fn code_session_of(state: &AppState, code: &str) -> Option<String> {
    let mut conn = state.redis.clone();
    redis::AsyncCommands::get(&mut conn, code_session_key(code))
        .await
        .ok()
}

/// 码原子消费：UPDATE … SET used=true WHERE code=? AND used=false 语义
/// （受影响行数 = 消费权）。
async fn consume_code_if_unused(state: &AppState, code: &str) -> Result<bool, sea_orm::DbErr> {
    let result = iam_authorization_codes::Entity::update_many()
        .col_expr(
            iam_authorization_codes::Column::Used,
            sea_orm::sea_query::Expr::value(true),
        )
        .filter(
            sea_orm::Condition::all()
                .add(iam_authorization_codes::Column::Code.eq(code))
                .add(iam_authorization_codes::Column::Used.eq(false)),
        )
        .exec(&state.db)
        .await?;
    Ok(result.rows_affected == 1)
}

// ── userinfo（Bearer access_token，scope 裁剪）─────────────────────

pub async fn userinfo_by_access_token(
    state: &AppState,
    rt: &OidcRuntime,
    bearer: &str,
) -> Result<serde_json::Map<String, Value>, OidcError> {
    let claims = rt
        .token_issuer
        .parse_access_token(bearer)
        .map_err(|_| OidcError::new(oidc::errors::INVALID_GRANT, "invalid access token", 401))?;
    let sub = claims
        .get("sub")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let user_id: i64 = sub
        .parse()
        .map_err(|_| OidcError::new(oidc::errors::INVALID_GRANT, "invalid subject", 401))?;
    let user = sys_users::Entity::find_by_id(user_id)
        .one(&state.db)
        .await
        .map_err(|_| OidcError::server_error("query user failed"))?
        .ok_or_else(|| OidcError::new(oidc::errors::INVALID_GRANT, "user unavailable", 401))?;
    let scope = claims
        .get("scope")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut info = serde_json::Map::new();
    info.insert("sub".into(), sub.into());
    info.insert(
        "preferred_username".into(),
        user.username.clone().unwrap_or_default().into(),
    );
    if oidc::token::has_scope(scope, "profile") {
        let nickname = user.nickname.clone().unwrap_or_default();
        if !nickname.is_empty() {
            info.insert("nickname".into(), nickname.into());
        }
        let realname = user.realname.clone().unwrap_or_default();
        if !realname.is_empty() {
            info.insert("name".into(), realname.into());
        }
    }
    let email = user.email.clone().unwrap_or_default();
    if oidc::token::has_scope(scope, "email") && !email.is_empty() {
        info.insert("email".into(), email.into());
        info.insert("email_verified".into(), true.into());
    }
    Ok(info)
}

// ── 浏览器会话（iam:oidc:session:）────────────────────────────────

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct OidcSession {
    pub user_id: i64,
    pub tenant_id: i64,
    pub username: String,
    pub created_at: i64,
    pub authorized_clients: Vec<String>,
}

pub fn session_key(id: &str) -> String {
    format!("iam:oidc:session:{id}")
}

pub async fn create_session(
    state: &AppState,
    user_id: i64,
    tenant_id: i64,
    username: &str,
) -> Option<String> {
    let id = random_token_32();
    let sess = OidcSession {
        user_id,
        tenant_id,
        username: username.to_string(),
        created_at: Utc::now().timestamp(),
        authorized_clients: Vec::new(),
    };
    let raw = serde_json::to_string(&sess).ok()?;
    let mut conn = state.redis.clone();
    let _: Result<(), _> =
        redis::AsyncCommands::set_ex(&mut conn, session_key(&id), raw, 8 * 3600).await;
    Some(id)
}

pub async fn get_session(state: &AppState, id: &str) -> Option<OidcSession> {
    if id.is_empty() {
        return None;
    }
    let mut conn = state.redis.clone();
    let raw: Option<String> = redis::AsyncCommands::get(&mut conn, session_key(id))
        .await
        .ok()?;
    serde_json::from_str(raw.as_deref()?).ok()
}

pub async fn delete_session(state: &AppState, id: &str) {
    if id.is_empty() {
        return;
    }
    let mut conn = state.redis.clone();
    let _: Result<i64, _> = redis::AsyncCommands::del(&mut conn, session_key(id)).await;
    // 会话名下全部 refresh 登记连带吊销（back-channel logout 的撤销面）。
    revoke_session_refresh_tokens(state, id).await;
}

/// 会话 → 登记的 client 记账（authorize 发码时）。
pub async fn record_client_authorized(state: &AppState, session_id: &str, client_id: &str) {
    let Some(mut sess) = get_session(state, session_id).await else {
        return;
    };
    if !sess.authorized_clients.contains(&client_id.to_string()) {
        sess.authorized_clients.push(client_id.to_string());
        if let Ok(raw) = serde_json::to_string(&sess) {
            let mut conn = state.redis.clone();
            let _: Result<(), _> =
                redis::AsyncCommands::set_ex(&mut conn, session_key(session_id), raw, 8 * 3600)
                    .await;
        }
    }
}

/// 会话名下全部 refresh 登记：SCAN + DEL（无 SCAN 索引时退化为按会话
/// 前缀登记集合——这里直接 SCAN，键量 = 活跃授权链数量级）。
async fn revoke_session_refresh_tokens(state: &AppState, session_id: &str) {
    if session_id.is_empty() {
        return;
    }
    let mut conn = state.redis.clone();
    let pattern = "iam:oidc:rt:*".to_string();
    let mut cursor: u64 = 0;
    let mut victims: Vec<String> = Vec::new();
    loop {
        let (next, batch): (u64, Vec<String>) = match redis::cmd("SCAN")
            .arg(cursor)
            .arg("MATCH")
            .arg(&pattern)
            .arg("COUNT")
            .arg(100)
            .query_async(&mut conn)
            .await
        {
            Ok(v) => v,
            Err(_) => break,
        };
        for key in &batch {
            if let Ok(Some(raw)) =
                redis::AsyncCommands::get::<_, Option<String>>(&mut conn, key).await
            {
                if let Ok(rec) = serde_json::from_str::<StoredRefresh>(&raw) {
                    if rec.sid == session_id {
                        victims.push(key.clone());
                    }
                }
            }
        }
        cursor = next;
        if cursor == 0 {
            break;
        }
    }
    if !victims.is_empty() {
        let _: Result<i64, _> = redis::AsyncCommands::del(&mut conn, victims.clone()).await;
    }
}

/// back-channel logout：向会话授权过的 client 的
/// backchannel_logout_uri POST logout_token（fire-and-forget，失败仅日志）。
pub async fn notify_backchannel_logout(state: &AppState, rt: &OidcRuntime, session_id: &str) {
    let Some(sess) = get_session(state, session_id).await else {
        return;
    };
    if sess.authorized_clients.is_empty() {
        return;
    }
    for client_id in &sess.authorized_clients {
        let Ok(Some(app)) = application_by_client_id(state, client_id).await else {
            continue;
        };
        let uri = app.backchannel_logout_uri.clone();
        if uri.is_empty() {
            continue;
        }
        let Ok(token) = rt
            .token_issuer
            .sign_logout_token(client_id, sess.user_id, Utc::now())
        else {
            continue;
        };
        // 规范 logout_token POST（application/x-www-form-urlencoded）。
        let body = format!(
            "logout_token={}",
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(token.as_bytes())
        );
        let _ = token;
        let uri_owned = uri.clone();
        tokio::spawn(async move {
            let _ = ureq::post(&uri_owned)
                .timeout(std::time::Duration::from_secs(5))
                .send_string(&body);
        });
    }
}

// ── 内置登录页（服务端 HTML）───────────────────────────────────────

/// 登录页 HTML（隐藏字段接力 authorize 上下文；Go 内置页对齐）。
/// `req` 携带全部隐藏字段；`error` 渲染错误条。
pub fn login_page_html(
    issuer: &str,
    req: &crate::service::oidc_ext::AuthorizeRequest,
    error: Option<&str>,
) -> String {
    let client_id = &req.client_id;
    let redirect_uri = &req.redirect_uri;
    let scope = &req.scope;
    let state_param = &req.state;
    let code_challenge = &req.code_challenge;
    let code_challenge_method = &req.code_challenge_method;
    let nonce = &req.nonce;
    let error_block = error
        .map(|e| format!(r#"<p class="error">{}</p>"#, html_escape(e)))
        .unwrap_or_default();
    format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head><meta charset="utf-8"><title>登录 · 统一认证</title>
<style>
body {{ font-family: system-ui, sans-serif; background: #f4f5f7; display: flex;
       align-items: center; justify-content: center; height: 100vh; margin: 0; }}
.card {{ background: #fff; border-radius: 8px; padding: 32px; width: 320px;
        box-shadow: 0 2px 8px rgba(0,0,0,.1); }}
h1 {{ font-size: 18px; margin: 0 0 16px; }}
label {{ display: block; font-size: 13px; margin: 12px 0 4px; }}
input {{ width: 100%; box-sizing: border-box; padding: 8px; border: 1px solid #ddd;
        border-radius: 4px; }}
button {{ width: 100%; margin-top: 16px; padding: 10px; background: #2563eb;
         color: #fff; border: 0; border-radius: 4px; cursor: pointer; }}
.error {{ color: #dc2626; font-size: 13px; }}
.hidden {{ display: none; }}
</style></head>
<body><div class="card"><h1>登录 · 统一认证</h1>
<p style="font-size:13px;color:#666">第三方应用 <code>{client}</code> 请求授权</p>
{error_block}
<form method="post" action="{issuer}/oauth2/v2/login">
  <input class="hidden" name="client_id" value="{client}">
  <input class="hidden" name="redirect_uri" value="{redirect}">
  <input class="hidden" name="scope" value="{scope}">
  <input class="hidden" name="state" value="{state}">
  <input class="hidden" name="code_challenge" value="{challenge}">
  <input class="hidden" name="code_challenge_method" value="{method}">
  <input class="hidden" name="nonce" value="{nonce}">
  <label for="username">用户名</label>
  <input id="username" name="username" autocomplete="username" required>
  <label for="password">密码</label>
  <input id="password" name="password" type="password" autocomplete="current-password" required>
  <button type="submit">登录并授权</button>
</form></div></body></html>"#,
        issuer = html_escape(issuer),
        client = html_escape(client_id),
        redirect = html_escape(redirect_uri),
        scope = html_escape(scope),
        state = html_escape(state_param),
        challenge = html_escape(code_challenge),
        method = html_escape(code_challenge_method),
        nonce = html_escape(nonce),
        error_block = error_block,
    )
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// ── 调试面数据（admin applications debug-oidc 的支撑）─────────────

pub fn app_summary(app: &iam_applications::Model) -> serde_json::Value {
    json!({
        "clientId": app.client_id,
        "redirectUris": app_redirect_uris(app),
        "grantTypes": app_grant_types(app),
        "scopes": app_scopes(app),
        "status": app.status,
    })
}
