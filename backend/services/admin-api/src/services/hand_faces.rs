//! The BFF-only hand faces — the admin contract surfaces with no domain
//! proto behind them (the reference hosts them in the admin app over
//! config stores and admin-local Redis; this port keeps the same
//! backing semantics with Redis instead of authenticator.yaml):
//!
//! * [`HookProxy`] — hook overview/config management (configs + the
//!   enable flag in Redis; deliveries/statistics via core);
//! * [`InvitationProxy`] — the invitation ledger (Redis `invite:<token>`,
//!   7-day TTL, GETDEL consumption; accept creates the user via core);
//! * [`PasswordPolicyProxy`] — the password-strength policy config;
//! * [`RiskPolicyProxy`] — the adaptive-risk scoring policy config;
//! * [`PeriodicProxy`] — the periodic task registry with enable flags.

use std::sync::Arc;

use redis::AsyncCommands;
use rushwind_http_binding::ctx::RequestContext as Ctx;
use tonic::Request;

use proto::proto::admin::service::v1 as admin_v1;
use proto::proto::authentication::service::v1 as auth_v1;
use proto::proto::identity::service::v1 as id_v1;

use crate::services::{map_status, with_operator};
use crate::state::{internal_error, status_error, AppState, StatusError};

/// 配置键族（BFF 本地语义；Go 参考写 authenticator.yaml）。
const K_PASSWORD_POLICY: &str = "iam:config:password_policy";
const K_RISK_POLICY: &str = "iam:config:risk_policy";
const K_PERIODIC_ENABLED: &str = "iam:config:periodic_enabled";
const K_HOOKS_ENABLED: &str = "iam:config:hooks_enabled";
const K_HOOK_CONFIGS: &str = "iam:config:hook_configs";
const INVITE_TTL_DAYS: i64 = 7;

#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
struct HookConfigRow {
    name: String,
    event: String,
    url: String,
    #[serde(default)]
    secret: String,
    #[serde(default)]
    headers: std::collections::HashMap<String, String>,
    #[serde(default = "default_timeout_ms")]
    timeout_ms: i32,
}

fn default_timeout_ms() -> i32 {
    10_000
}

impl From<HookConfigRow> for admin_v1::HookConfig {
    fn from(r: HookConfigRow) -> Self {
        admin_v1::HookConfig {
            name: r.name,
            event: r.event,
            url: r.url,
            secret: r.secret,
            headers: r.headers,
            timeout_ms: r.timeout_ms,
        }
    }
}

impl From<admin_v1::HookConfig> for HookConfigRow {
    fn from(c: admin_v1::HookConfig) -> Self {
        Self {
            name: c.name,
            event: c.event,
            url: c.url,
            secret: c.secret,
            headers: c.headers,
            timeout_ms: c.timeout_ms,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct RiskPolicyRow {
    enabled: bool,
    threshold_mfa: i32,
    threshold_deny: i32,
    fail_weight: i32,
    fail_cap: i32,
    distinct_ip_weight: i32,
    new_device_weight: i32,
    new_ip_weight: i32,
    observe_only: bool,
}

async fn redis_get_json<T: serde::de::DeserializeOwned>(
    state: &AppState,
    key: &str,
) -> Result<Option<T>, StatusError> {
    let mut conn = state.redis.clone();
    let raw: Option<String> = conn
        .get(key)
        .await
        .map_err(|e| internal_error(format!("redis: {e}")))?;
    Ok(raw.and_then(|raw| serde_json::from_str(&raw).ok()))
}

async fn redis_set_json<T: serde::Serialize>(
    state: &AppState,
    key: &str,
    value: &T,
) -> Result<(), StatusError> {
    let mut conn = state.redis.clone();
    let raw = serde_json::to_string(value).map_err(|e| internal_error(e.to_string()))?;
    conn.set::<_, _, ()>(key, raw)
        .await
        .map_err(|e| internal_error(format!("redis: {e}")))?;
    Ok(())
}

// ── Hook ────────────────────────────────────────────────────────────

pub struct HookProxy {
    pub state: Arc<AppState>,
}

/// 内置 hook 事件目录（hook 引擎本身是接缝——统计为空）。
const HOOK_ACTIONS: &[&str] = &[
    "user.created",
    "user.updated",
    "user.deleted",
    "role.assigned",
    "role.revoked",
    "tenant.created",
    "dynamic_group.reconciled",
    "elevation.approved",
    "elevation.revoked",
    "elevation.expired",
];

#[async_trait::async_trait]
impl proto::gen_admin::services::HookServiceHandlers for HookProxy {
    async fn list(
        &self,
        ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::HookOverviewResponse, StatusError> {
        let _ = ctx;
        let enabled: Option<bool> = redis_get_json(&self.state, K_HOOKS_ENABLED).await?;
        let configs: Option<Vec<HookConfigRow>> =
            redis_get_json(&self.state, K_HOOK_CONFIGS).await?;
        Ok(admin_v1::HookOverviewResponse {
            enabled: enabled.unwrap_or(false),
            actions: HOOK_ACTIONS.iter().map(|s| s.to_string()).collect(),
            dispatched: 0,
            succeeded: 0,
            failed: 0,
            config_count: configs.as_ref().map(|c| c.len() as i32).unwrap_or(0),
            config_editable: true,
        })
    }

    async fn stats(
        &self,
        ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::HookStatsResponse, StatusError> {
        let _ = (ctx, _req);
        // hook 引擎接缝：进程内统计随引擎落地。
        Ok(admin_v1::HookStatsResponse::default())
    }

    async fn history(
        &self,
        ctx: Ctx,
        req: admin_v1::GetHookHistoryRequest,
    ) -> Result<admin_v1::HookHistoryResponse, StatusError> {
        let _ = (ctx, req);
        Ok(admin_v1::HookHistoryResponse::default())
    }

    async fn list_deliveries(
        &self,
        ctx: Ctx,
        req: admin_v1::ListHookDeliveriesRequest,
    ) -> Result<admin_v1::HookDeliveriesResponse, StatusError> {
        let mut core = auth_v1::authentication_service_client::AuthenticationServiceClient::new(
            self.state.core_channel.clone(),
        );
        let resp = core
            .list_hook_deliveries(with_operator(
                &ctx,
                auth_v1::ListHookDeliveriesRequest {
                    event_type: req.event_type,
                    page: req.page,
                    page_size: req.page_size,
                },
            ))
            .await
            .map_err(map_status)?
            .into_inner();
        Ok(admin_v1::HookDeliveriesResponse {
            total: resp.total,
            items: resp
                .items
                .into_iter()
                .map(|d| admin_v1::HookDeliveryItem {
                    id: d.id,
                    event_type: d.event_type,
                    action: d.action,
                    tenant_id: d.tenant_id,
                    actor_id: d.actor_id,
                    subject_id: d.subject_id,
                    success: d.success,
                    error: d.error,
                    duration_ms: d.duration_ms,
                    created_at: d.created_at,
                })
                .collect(),
        })
    }

    async fn list_configs(
        &self,
        ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::ListHookConfigsResponse, StatusError> {
        let _ = ctx;
        let enabled: Option<bool> = redis_get_json(&self.state, K_HOOKS_ENABLED).await?;
        let configs: Vec<HookConfigRow> = redis_get_json(&self.state, K_HOOK_CONFIGS)
            .await?
            .unwrap_or_default();
        Ok(admin_v1::ListHookConfigsResponse {
            items: configs.into_iter().map(Into::into).collect(),
            enabled: enabled.unwrap_or(false),
            editable: true,
        })
    }

    async fn create_config(
        &self,
        ctx: Ctx,
        req: admin_v1::CreateHookConfigRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let _ = ctx;
        let Some(config) = req.config else {
            return Err(status_error("INVALID_ARGUMENT", "config required"));
        };
        let mut configs: Vec<HookConfigRow> = redis_get_json(&self.state, K_HOOK_CONFIGS)
            .await?
            .unwrap_or_default();
        if configs.iter().any(|c| c.name == config.name) {
            return Err(status_error(
                "INVALID_ARGUMENT",
                "hook config already exists",
            ));
        }
        configs.push(config.into());
        redis_set_json(&self.state, K_HOOK_CONFIGS, &configs).await?;
        Ok(pbjson_types::Empty {})
    }

    async fn update_config(
        &self,
        ctx: Ctx,
        req: admin_v1::UpdateHookConfigRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let _ = ctx;
        let Some(config) = req.config else {
            return Err(status_error("INVALID_ARGUMENT", "config required"));
        };
        let mut configs: Vec<HookConfigRow> = redis_get_json(&self.state, K_HOOK_CONFIGS)
            .await?
            .unwrap_or_default();
        let Some(slot) = configs.iter_mut().find(|c| c.name == req.name) else {
            return Err(status_error("NOT_FOUND", "hook config"));
        };
        *slot = config.into();
        redis_set_json(&self.state, K_HOOK_CONFIGS, &configs).await?;
        Ok(pbjson_types::Empty {})
    }

    async fn delete_config(
        &self,
        ctx: Ctx,
        req: admin_v1::DeleteHookConfigRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let _ = ctx;
        let mut configs: Vec<HookConfigRow> = redis_get_json(&self.state, K_HOOK_CONFIGS)
            .await?
            .unwrap_or_default();
        let before = configs.len();
        configs.retain(|c| c.name != req.name);
        if configs.len() == before {
            return Err(status_error("NOT_FOUND", "hook config"));
        }
        redis_set_json(&self.state, K_HOOK_CONFIGS, &configs).await?;
        Ok(pbjson_types::Empty {})
    }

    async fn toggle(
        &self,
        ctx: Ctx,
        req: admin_v1::ToggleHooksRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let _ = ctx;
        redis_set_json(&self.state, K_HOOKS_ENABLED, &req.enabled).await?;
        Ok(pbjson_types::Empty {})
    }
}

// ── Invitation ──────────────────────────────────────────────────────

/// Redis 邀请台账行（`invite:<token>`，7 天 TTL，GETDEL 一次性消费）。
#[derive(serde::Serialize, serde::Deserialize)]
struct InviteRow {
    tenant_id: i64,
    email: String,
    inviter_name: String,
    #[serde(default)]
    role_ids: Vec<i64>,
    #[serde(default)]
    org_unit_ids: Vec<i64>,
    invite_url: String,
}

pub struct InvitationProxy {
    pub state: Arc<AppState>,
}

impl InvitationProxy {
    async fn load(&self, token: &str) -> Result<InviteRow, StatusError> {
        let mut conn = self.state.redis.clone();
        let raw: Option<String> = conn
            .get(format!("invite:{token}"))
            .await
            .map_err(|e| internal_error(format!("redis: {e}")))?;
        let raw = raw.ok_or_else(|| status_error("NOT_FOUND", "invitation"))?;
        serde_json::from_str(&raw).map_err(|e| internal_error(format!("corrupt invitation: {e}")))
    }
}

#[async_trait::async_trait]
impl proto::gen_admin::services::InvitationServiceHandlers for InvitationProxy {
    async fn create_invitation(
        &self,
        ctx: Ctx,
        req: id_v1::CreateInvitationRequest,
    ) -> Result<id_v1::CreateInvitationResponse, StatusError> {
        // token：32 hex（对齐参考的随机台账键）。
        use rand::RngCore;
        let mut bytes = [0u8; 16];
        rand::rng().fill_bytes(&mut bytes);
        let token = hex::encode(bytes);
        let base = if req.invite_base_url.is_empty() {
            "/register".to_string()
        } else {
            req.invite_base_url.clone()
        };
        let invite_url = format!("{base}?token={token}");
        let expires_at = store_now_proto(INVITE_TTL_DAYS * 24 * 3600);
        let row = InviteRow {
            tenant_id: req.tenant_id,
            email: req.email.clone(),
            inviter_name: ctx
                .claims
                .as_ref()
                .and_then(|c| c.get("sub"))
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string(),
            role_ids: req.role_ids,
            org_unit_ids: req.org_unit_ids,
            invite_url: invite_url.clone(),
        };
        let mut conn = self.state.redis.clone();
        conn.set_ex::<_, _, ()>(
            format!("invite:{token}"),
            serde_json::to_string(&row).map_err(|e| internal_error(e.to_string()))?,
            (INVITE_TTL_DAYS * 24 * 3600) as u64,
        )
        .await
        .map_err(|e| internal_error(format!("redis: {e}")))?;
        // 邮件通道为外部接缝：send_email 时记审计日志即可（core 侧已登记）。
        if req.send_email {
            let mut core = auth_v1::authentication_service_client::AuthenticationServiceClient::new(
                self.state.core_channel.clone(),
            );
            let _ = core
                .send_invitation_mail(with_operator(
                    &ctx,
                    auth_v1::SendInvitationMailRequest {
                        email: req.email,
                        inviter_name: row.inviter_name.clone(),
                        invite_url: invite_url.clone(),
                    },
                ))
                .await;
        }
        Ok(id_v1::CreateInvitationResponse {
            token,
            invite_url,
            expires_at,
        })
    }

    async fn get_invitation(
        &self,
        _ctx: Ctx,
        req: id_v1::GetInvitationRequest,
    ) -> Result<id_v1::Invitation, StatusError> {
        let row = self.load(&req.token).await?;
        // 租户名随台账行缺省为空（落地页以 tenant_id 呈现）。
        Ok(id_v1::Invitation {
            token: req.token,
            tenant_id: row.tenant_id,
            tenant_name: String::new(),
            email: row.email,
            inviter_name: row.inviter_name,
            expires_at: store_now_proto(INVITE_TTL_DAYS * 24 * 3600),
        })
    }

    async fn accept_invitation(
        &self,
        ctx: Ctx,
        req: id_v1::AcceptInvitationRequest,
    ) -> Result<id_v1::AcceptInvitationResponse, StatusError> {
        // GETDEL：一次性消费（对齐参考）。
        let mut conn = self.state.redis.clone();
        let raw: Option<String> = redis::cmd("GETDEL")
            .arg(format!("invite:{}", req.token))
            .query_async(&mut conn)
            .await
            .map_err(|e| internal_error(format!("redis: {e}")))?;
        let raw = raw.ok_or_else(|| status_error("NOT_FOUND", "invitation"))?;
        let row: InviteRow = serde_json::from_str(&raw)
            .map_err(|e| internal_error(format!("corrupt invitation: {e}")))?;
        // 受邀人自助注册：core 建户 + 凭据落库（明文直设）。
        let username = row.email.split('@').next().unwrap_or("invited").to_string();
        let mut users =
            id_v1::user_service_client::UserServiceClient::new(self.state.core_channel.clone());
        let created = users
            .create(with_operator(
                &ctx,
                id_v1::CreateUserRequest {
                    data: Some(id_v1::User {
                        username: Some(username.clone()),
                        nickname: (!req.nickname.is_empty()).then_some(req.nickname.clone()),
                        realname: (!req.realname.is_empty()).then_some(req.realname.clone()),
                        email: Some(row.email.clone()),
                        tenant_id: Some(row.tenant_id),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            ))
            .await
            .map_err(map_status)?
            .into_inner();
        let user_id = created.id.unwrap_or(0);
        if !req.password.is_empty() {
            let mut creds =
                auth_v1::user_credential_service_client::UserCredentialServiceClient::new(
                    self.state.core_channel.clone(),
                );
            creds
                .reset_credential(with_operator(
                    &ctx,
                    auth_v1::ResetCredentialRequest {
                        identity_type: auth_v1::user_credential::IdentityType::Username as i32,
                        identifier: username,
                        new_credential: req.password,
                        need_decrypt: false,
                    },
                ))
                .await
                .map_err(map_status)?;
        }
        Ok(id_v1::AcceptInvitationResponse {
            user_id,
            tenant_id: row.tenant_id,
        })
    }

    async fn revoke_invitation(
        &self,
        _ctx: Ctx,
        req: id_v1::RevokeInvitationRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let mut conn = self.state.redis.clone();
        let deleted: i64 = conn
            .del(format!("invite:{}", req.token))
            .await
            .map_err(|e| internal_error(format!("redis: {e}")))?;
        if deleted == 0 {
            return Err(status_error("NOT_FOUND", "invitation"));
        }
        Ok(pbjson_types::Empty {})
    }
}

/// 现在 + offset 秒的 proto Timestamp（邀请过期展示）。
fn store_now_proto(offset_secs: i64) -> Option<pbjson_types::Timestamp> {
    let now = store::now() + chrono::Duration::seconds(offset_secs);
    Some(pbjson_types::Timestamp {
        seconds: now.timestamp(),
        nanos: now.timestamp_subsec_nanos() as i32,
    })
}

// ── PasswordPolicy ──────────────────────────────────────────────────

#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct PasswordPolicyConfig {
    #[serde(default = "default_min_length")]
    min_length: i32,
    #[serde(default)]
    require_uppercase: bool,
    #[serde(default)]
    require_lowercase: bool,
    #[serde(default)]
    require_digit: bool,
    #[serde(default)]
    require_special: bool,
}

fn default_min_length() -> i32 {
    8
}

impl Default for PasswordPolicyConfig {
    fn default() -> Self {
        Self {
            min_length: 8,
            require_uppercase: false,
            require_lowercase: false,
            require_digit: false,
            require_special: false,
        }
    }
}

pub struct PasswordPolicyProxy {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl proto::gen_admin::services::PasswordPolicyServiceHandlers for PasswordPolicyProxy {
    async fn get(
        &self,
        _ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::GetPasswordPolicyResponse, StatusError> {
        let policy: PasswordPolicyConfig = redis_get_json(&self.state, K_PASSWORD_POLICY)
            .await?
            .unwrap_or_default();
        Ok(admin_v1::GetPasswordPolicyResponse {
            policy: Some(admin_v1::PasswordPolicy {
                min_length: policy.min_length,
                require_uppercase: policy.require_uppercase,
                require_lowercase: policy.require_lowercase,
                require_digit: policy.require_digit,
                require_special: policy.require_special,
            }),
            editable: true,
        })
    }

    async fn update(
        &self,
        _ctx: Ctx,
        req: admin_v1::UpdatePasswordPolicyRequest,
    ) -> Result<admin_v1::GetPasswordPolicyResponse, StatusError> {
        let Some(policy) = req.policy else {
            return Err(status_error("INVALID_ARGUMENT", "policy required"));
        };
        // 校验（对齐参考：min_length<=0 视为 8）。
        let min_length = if policy.min_length <= 0 {
            8
        } else {
            policy.min_length
        };
        let config = PasswordPolicyConfig {
            min_length,
            require_uppercase: policy.require_uppercase,
            require_lowercase: policy.require_lowercase,
            require_digit: policy.require_digit,
            require_special: policy.require_special,
        };
        redis_set_json(&self.state, K_PASSWORD_POLICY, &config).await?;
        Ok(admin_v1::GetPasswordPolicyResponse {
            policy: Some(policy),
            editable: true,
        })
    }
}

// ── RiskPolicy ──────────────────────────────────────────────────────

pub struct RiskPolicyProxy {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl proto::gen_admin::services::RiskPolicyServiceHandlers for RiskPolicyProxy {
    async fn get(
        &self,
        _ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::GetRiskPolicyResponse, StatusError> {
        // 缺省策略（对齐参考 pkg/risk 默认评分参数）。
        let stored: Option<pbjson_types::Empty> = None;
        let _ = stored;
        let stored: Option<RiskPolicyRow> = redis_get_json(&self.state, K_RISK_POLICY)
            .await
            .unwrap_or(None);
        let policy = stored
            .map(|r| admin_v1::RiskPolicy {
                enabled: r.enabled,
                threshold_mfa: r.threshold_mfa,
                threshold_deny: r.threshold_deny,
                fail_weight: r.fail_weight,
                fail_cap: r.fail_cap,
                distinct_ip_weight: r.distinct_ip_weight,
                new_device_weight: r.new_device_weight,
                new_ip_weight: r.new_ip_weight,
                observe_only: r.observe_only,
                tenant_overrides: Default::default(),
            })
            .unwrap_or(admin_v1::RiskPolicy {
                enabled: false,
                threshold_mfa: 60,
                threshold_deny: 90,
                fail_weight: 15,
                fail_cap: 3,
                distinct_ip_weight: 10,
                new_device_weight: 10,
                new_ip_weight: 5,
                observe_only: true,
                tenant_overrides: Default::default(),
            });
        Ok(admin_v1::GetRiskPolicyResponse {
            policy: Some(policy),
            editable: true,
        })
    }

    async fn update(
        &self,
        _ctx: Ctx,
        req: admin_v1::UpdateRiskPolicyRequest,
    ) -> Result<admin_v1::GetRiskPolicyResponse, StatusError> {
        let Some(policy) = req.policy else {
            return Err(status_error("INVALID_ARGUMENT", "policy required"));
        };
        // 非法取值 400（对齐参考的校验语义）。
        if policy.threshold_mfa < 0
            || policy.threshold_deny < 0
            || policy.fail_weight < 0
            || policy.fail_cap < 0
            || policy.distinct_ip_weight < 0
            || policy.new_device_weight < 0
            || policy.new_ip_weight < 0
        {
            return Err(status_error("INVALID_ARGUMENT", "negative policy values"));
        }
        let row = RiskPolicyRow {
            enabled: policy.enabled,
            threshold_mfa: policy.threshold_mfa,
            threshold_deny: policy.threshold_deny,
            fail_weight: policy.fail_weight,
            fail_cap: policy.fail_cap,
            distinct_ip_weight: policy.distinct_ip_weight,
            new_device_weight: policy.new_device_weight,
            new_ip_weight: policy.new_ip_weight,
            observe_only: policy.observe_only,
        };
        redis_set_json(&self.state, K_RISK_POLICY, &row).await?;
        Ok(admin_v1::GetRiskPolicyResponse {
            policy: Some(policy),
            editable: true,
        })
    }
}

// ── PeriodicTask ────────────────────────────────────────────────────

/// 内置周期任务目录（对齐参考 PeriodicTaskDefs；执行引擎见 core 的
/// periodic_tasks——每 tick 前回读本开关）。
const PERIODIC_TASKS: &[(&str, &str, &str, &str, bool)] = &[
    (
        "notification_delivery_sweep",
        "builtin",
        "*/5 * * * *",
        "通知投递台账清扫",
        false,
    ),
    (
        "dynamic_group_reconcile",
        "builtin",
        "*/10 * * * *",
        "动态组成员重算",
        true,
    ),
    (
        "privilege_elevation_expire",
        "builtin",
        "*/2 * * * *",
        "JIT 特权到期回收",
        true,
    ),
    (
        "directory_sync",
        "builtin",
        "0 * * * *",
        "目录同步（LDAP/AD）",
        false,
    ),
    (
        "replay_retention",
        "builtin",
        "0 3 * * *",
        "审计回放留存清理",
        false,
    ),
];

pub struct PeriodicProxy {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl proto::gen_admin::services::PeriodicTaskServiceHandlers for PeriodicProxy {
    async fn list(
        &self,
        _ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::ListPeriodicTasksResponse, StatusError> {
        let flags: std::collections::HashMap<String, bool> =
            redis_get_json(&self.state, K_PERIODIC_ENABLED)
                .await?
                .unwrap_or_default();
        let items = PERIODIC_TASKS
            .iter()
            .map(
                |(name, ty, cron, desc, default_on)| admin_v1::PeriodicTask {
                    name: name.to_string(),
                    r#type: ty.to_string(),
                    cron: cron.to_string(),
                    enabled: flags.get(*name).copied().unwrap_or(*default_on),
                    description: desc.to_string(),
                    cron_editable: false,
                },
            )
            .collect();
        Ok(admin_v1::ListPeriodicTasksResponse {
            items,
            editable: true,
        })
    }

    async fn set_enabled(
        &self,
        _ctx: Ctx,
        req: admin_v1::SetPeriodicTaskEnabledRequest,
    ) -> Result<admin_v1::ListPeriodicTasksResponse, StatusError> {
        if !PERIODIC_TASKS.iter().any(|(name, ..)| *name == req.name) {
            return Err(status_error("INVALID_ARGUMENT", "unknown task"));
        }
        let mut flags: std::collections::HashMap<String, bool> =
            redis_get_json(&self.state, K_PERIODIC_ENABLED)
                .await?
                .unwrap_or_default();
        flags.insert(req.name, req.enabled);
        redis_set_json(&self.state, K_PERIODIC_ENABLED, &flags).await?;
        let items = PERIODIC_TASKS
            .iter()
            .map(
                |(name, ty, cron, desc, default_on)| admin_v1::PeriodicTask {
                    name: name.to_string(),
                    r#type: ty.to_string(),
                    cron: cron.to_string(),
                    enabled: flags.get(*name).copied().unwrap_or(*default_on),
                    description: desc.to_string(),
                    cron_editable: false,
                },
            )
            .collect();
        Ok(admin_v1::ListPeriodicTasksResponse {
            items,
            editable: true,
        })
    }
}

/// gRPC 元数据透传占位（手写面不直接消费 tonic::Request——
/// RequestContext 即上下文载体；保留导入一致性）。
#[allow(unused)]
fn _request_marker(_: Request<pbjson_types::Empty>) {}
