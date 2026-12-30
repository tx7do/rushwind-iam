//! The admin REST route pack — mounts the full admin BFF route surface
//! behind the service implementations (thin gRPC proxies to the core
//! domain service), splits the auth-free public subtree from the gated
//! one (the auth-free set), composes the per-route layer stack, and
//! hands the router to the lifecycle assembler — whose edge block (the
//! CORS policy and the request budget from the server document) wraps
//! the whole thing.
//!
//! Per-route layer composition: the framework bind layer — body and
//! query binding — outermost on EVERY route, and the auth gate (the
//! auth crate) composed INSIDE it on gated routes only. That order is
//! the wire contract: codec/binding failures answer 400 ahead of any
//! 401.
//!
//! Service mounts land domain by domain (the generated null
//! placeholders behind the not-yet-landed ones); the (path, method)
//! RBAC authorization layer and the audit-write layer wire beside the
//! gate as their modules land.

use std::sync::Arc;

use crate::services::proxies;
use crate::state::AppState;
use auth::auth_gate;
use proto::pool;
use rushwind_http_binding::bindgate::bind_run;
use rushwind_http_binding::wire::RouteWire;

/// The deployment's registered codec subtypes — the packages
/// its binary imports (the compatibility spec §2.1 register).
const REGISTERED_SUBTYPES: &[&str] = &["json", "proto", "x-www-form-urlencoded"];

/// The owning BFF package — the error tables' anchor for the gate's
/// envelope.
const PACKAGE: &str = "admin.service.v1";

/// The adapter wiring the core service's ValidateToken RPC into the
/// auth gate's server-side check stage (the reference's TokenChecker
/// dials core the same way).
struct CoreTokenChecker(std::sync::Arc<crate::state::AppState>);

#[async_trait::async_trait]
impl auth::AccessTokenChecker for CoreTokenChecker {
    async fn is_valid_access_token(&self, _uid: i64, _jti: &str, token: &str) -> bool {
        let mut core = self.0.core.clone();
        let Ok(resp) = core
            .validate_token(tonic::Request::new(
                proto::proto::authentication::service::v1::ValidateTokenRequest {
                    token: token.to_string(),
                    client_type: 0,
                    token_category: proto::proto::authentication::service::v1::TokenCategory::Access
                        as i32,
                    ..Default::default()
                },
            ))
            .await
        else {
            return false;
        };
        resp.into_inner().is_valid
    }
    async fn is_blocked_access_token(&self, _jti: &str) -> bool {
        // The whitelist check subsumes the blacklist (core returns a
        // single validity verdict over both families).
        false
    }
}

/// The admin route pack: the mounted router (see the module docs).
pub fn pack(
    state: Arc<AppState>,
) -> impl Fn(
    serde_json::Value,
    rushwind_bootstrap::RouteInput,
) -> Result<rushwind_bootstrap::RouteSurface, rushwind_bootstrap::BootstrapError>
       + Send
       + Sync
       + 'static {
    move |_settings, _input| {
        Ok(rushwind_bootstrap::RouteSurface::new(build_router(
            Arc::clone(&state),
        )))
    }
}

/// Builds the mounted router. `state` carries the verification engine
/// and the server-side session store.
pub fn build_router(state: Arc<AppState>) -> axum::Router {
    let descriptor_pool = pool();
    let authenticator = Arc::clone(&state.authenticator);
    let checker = Arc::new(CoreTokenChecker(Arc::clone(&state)))
        as Arc<dyn auth::AccessTokenChecker + 'static>;

    // The per-route layer composition (see the module docs): bind layer
    // outermost always, auth gate inside it on gated routes.
    let wrap = |mr: axum::routing::MethodRouter,
                wire: &RouteWire,
                gated: bool|
     -> axum::routing::MethodRouter {
        let mut out = mr;
        if gated {
            // (path, method) RBAC 门（鉴权门内层——读它注入的 claims）：
            // 快照未装载/角色无绑定/段匹配失败一律 403 fail-closed。
            let policies = Arc::clone(&state.policies);
            let policy_layer = axum::middleware::from_fn(move |req, next| {
                let policies = Arc::clone(&policies);
                async move { policy_gate(policies, req, next).await }
            });
            out = out.layer(policy_layer);
            let auth = Arc::clone(&authenticator);
            let checker = Arc::clone(&checker);
            let gate = axum::middleware::from_fn(move |req, next| {
                let auth = Arc::clone(&auth);
                let checker = Arc::clone(&checker);
                async move { auth_gate(auth, checker, PACKAGE, req, next).await }
            });
            out = out.layer(gate);
        }
        let input_fq = wire.input_fq;
        let body_star = wire.body_star;
        let bind = axum::middleware::from_fn(move |req, next| {
            let (fq, body) = (input_fq, body_star);
            async move { bind_run(descriptor_pool, fq, body, REGISTERED_SUBTYPES, req, next).await }
        });
        out = out.layer(bind);
        out
    };

    // The full mounted surface — services land domain by domain; the
    // generator's mount functions thread both routers, its auth-free
    // table classifying each route binding.
    let mut router_pub = axum::Router::new();
    let mut router_gate = axum::Router::new();
    /// The uniform service mount: every service follows the same
    /// router-threading, service-construction, and wrap handshake.
    macro_rules! mount_services {
    ($($mount:ident => $ctor:expr),* $(,)?) => {
        $(
            (router_pub, router_gate) = proto::gen_admin::mounts::$mount(
                router_pub,
                router_gate,
                $ctor,
                &wrap,
            );
        )*
    };
}

    mount_services!(
        mount_admin_portal_service => Arc::new(
            crate::services::admin_portal::AdminPortalService {
                state: Arc::clone(&state),
            },
        ),
        mount_api_audit_log_service => Arc::new(proxies::ApiAuditLogProxy {
            state: Arc::clone(&state),
        }),
        mount_api_service => Arc::new(proxies::ApiProxy { state: Arc::clone(&state) }),
        mount_application_service => Arc::new(proxies::ApplicationProxy {
            state: Arc::clone(&state),
        }),
        mount_authentication_service => Arc::new(
            crate::services::authentication::AuthenticationService {
                state: Arc::clone(&state),
            },
        ),
        mount_data_access_audit_log_service => Arc::new(proxies::DataAccessAuditLogProxy {
            state: Arc::clone(&state),
        }),
        mount_dict_entry_service => Arc::new(proxies::DictEntryProxy { state: Arc::clone(&state) }),
        mount_dict_type_service => Arc::new(proxies::DictTypeProxy { state: Arc::clone(&state) }),
        mount_language_service => Arc::new(proxies::LanguageProxy { state: Arc::clone(&state) }),
        mount_login_audit_log_service => Arc::new(proxies::LoginAuditLogProxy {
            state: Arc::clone(&state),
        }),
        mount_menu_service => Arc::new(proxies::MenuProxy { state: Arc::clone(&state) }),
        mount_mfa_service => Arc::new(proxies::MfaProxy { state: Arc::clone(&state) }),
        mount_task_service => Arc::new(proxies::TaskProxy { state: Arc::clone(&state) }),
        mount_api_token_service => Arc::new(proxies::ApiTokenProxy { state: Arc::clone(&state) }),
        mount_login_policy_service => Arc::new(proxies::LoginPolicyProxy { state: Arc::clone(&state) }),
        mount_session_service => Arc::new(proxies::SessionProxy {
            state: Arc::clone(&state),
        }),
        mount_internal_message_service => Arc::new(proxies::InternalMessageProxy {
            state: Arc::clone(&state),
        }),
        mount_internal_message_category_service => Arc::new(proxies::InternalMessageCategoryProxy {
            state: Arc::clone(&state),
        }),
        mount_internal_message_recipient_service => Arc::new(
            proxies::InternalMessageRecipientProxy { state: Arc::clone(&state) },
        ),
        mount_notification_channel_service => Arc::new(proxies::NotificationChannelProxy {
            state: Arc::clone(&state),
        }),
        mount_notification_rule_service => Arc::new(proxies::NotificationRuleProxy {
            state: Arc::clone(&state),
        }),
        mount_notification_template_service => Arc::new(proxies::NotificationTemplateProxy {
            state: Arc::clone(&state),
        }),
        mount_notification_preference_service => Arc::new(proxies::NotificationPreferenceProxy {
            state: Arc::clone(&state),
        }),
        mount_notification_service => Arc::new(proxies::NotificationProxy {
            state: Arc::clone(&state),
        }),
        mount_recycle_bin_service => Arc::new(proxies::RecycleBinProxy {
            state: Arc::clone(&state),
        }),
        mount_operation_audit_log_service => Arc::new(proxies::OperationAuditLogProxy {
            state: Arc::clone(&state),
        }),
        mount_org_unit_service => Arc::new(proxies::OrgUnitProxy { state: Arc::clone(&state) }),
        mount_permission_audit_log_service => Arc::new(proxies::PermissionAuditLogProxy {
            state: Arc::clone(&state),
        }),
        mount_permission_group_service => Arc::new(proxies::PermissionGroupProxy {
            state: Arc::clone(&state),
        }),
        mount_permission_service => Arc::new(proxies::PermissionProxy {
            state: Arc::clone(&state),
        }),
        mount_policy_evaluation_log_service => Arc::new(proxies::PolicyEvaluationLogProxy {
            state: Arc::clone(&state),
        }),
        mount_position_service => Arc::new(proxies::PositionProxy { state: Arc::clone(&state) }),
        mount_role_service => Arc::new(proxies::RoleProxy { state: Arc::clone(&state) }),
        mount_tenant_service => Arc::new(proxies::TenantProxy { state: Arc::clone(&state) }),
        mount_user_service => Arc::new(proxies::UserProxy { state: Arc::clone(&state) }),
        mount_user_profile_service => Arc::new(proxies::UserProfileProxy { state: Arc::clone(&state) }),
        mount_tenant_config_service => Arc::new(proxies::TenantConfigProxy { state: Arc::clone(&state) }),
        mount_permission_policy_service => Arc::new(proxies::PermissionPolicyProxy { state: Arc::clone(&state) }),
        mount_dynamic_group_service => Arc::new(proxies::DynamicGroupProxy { state: Arc::clone(&state) }),
        mount_privilege_elevation_service => Arc::new(proxies::PrivilegeElevationProxy { state: Arc::clone(&state) }),
        mount_relation_tuple_service => Arc::new(proxies::RelationTupleProxy { state: Arc::clone(&state) }),
        mount_risk_event_service => Arc::new(proxies::RiskEventProxy { state: Arc::clone(&state) }),
        mount_scim_token_service => Arc::new(proxies::ScimTokenProxy { state: Arc::clone(&state) }),
        mount_federation_service => Arc::new(proxies::FederationProxy { state: Arc::clone(&state) }),
        mount_directory_sync_service => Arc::new(proxies::DirectorySyncProxy { state: Arc::clone(&state) }),
        mount_monitor_alert_rule_service => Arc::new(proxies::MonitorAlertRuleProxy { state: Arc::clone(&state) }),
        mount_hook_service => Arc::new(crate::services::hand_faces::HookProxy { state: Arc::clone(&state) }),
        mount_invitation_service => Arc::new(crate::services::hand_faces::InvitationProxy { state: Arc::clone(&state) }),
        mount_password_policy_service => Arc::new(crate::services::hand_faces::PasswordPolicyProxy { state: Arc::clone(&state) }),
        mount_risk_policy_service => Arc::new(crate::services::hand_faces::RiskPolicyProxy { state: Arc::clone(&state) }),
        mount_periodic_task_service => Arc::new(crate::services::hand_faces::PeriodicProxy { state: Arc::clone(&state) }),
    );

    // 装载时序（AGENTS §8）：启动即推送契约语料（sync → 模板收敛）→
    // 拉取策略快照。core 未就绪时后台重试；期间 fail-closed。
    {
        let boot_state = Arc::clone(&state);
        tokio::spawn(async move {
            for attempt in 1..=30u32 {
                match crate::services::behaviors::sync_and_reload(&boot_state).await {
                    Ok(rules) => {
                        tracing::info!(rules, attempt, "policy bootstrap complete");
                        return;
                    }
                    Err(e) => {
                        tracing::warn!(attempt, error = %e, "policy bootstrap retry");
                        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    }
                }
            }
            tracing::error!("policy bootstrap exhausted retries — surface stays fail-closed");
        });
    }

    let app = router_pub.merge(router_gate);

    // 审计写入层（api + operation 日志，fire-and-forget）：最外层，
    // 见最终状态。login/captcha/refresh 豁免操作日志。
    let audit_state = Arc::clone(&state);
    app.layer(axum::middleware::from_fn(
        move |req: axum::extract::Request, next: axum::middleware::Next| {
            let audit_state = Arc::clone(&audit_state);
            async move { crate::audit::layer(axum::extract::State(audit_state), req, next).await }
        },
    ))
}

/// (path, method) RBAC 门体：claims → 角色绑定 → 段匹配；fail-closed。
async fn policy_gate(
    policies: Arc<crate::policy::PolicySnapshot>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let roles: Vec<String> = req
        .extensions()
        .get::<auth::AuthClaims>()
        .and_then(|c| crate::token::UserTokenPayload::from_claims(&c.0))
        .map(|p| p.roles)
        .unwrap_or_default();
    let method = req.method().as_str().to_string();
    let path = req.uri().path().to_string();
    if !policies.authorize(&roles, &method, &path) {
        let err =
            crate::state::status_error("FORBIDDEN", "insufficient authority for this endpoint");
        return rushwind_http_binding::envelope::error_response(err);
    }
    next.run(req).await
}
