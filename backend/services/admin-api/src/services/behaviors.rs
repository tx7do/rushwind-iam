//! The BFF hand behaviors — the admin face methods whose bodies are
//! BFF-side aggregates (the reference's rest_server.go/export_http.go
//! position):
//!
//! * [`sync_apis`] — the route-corpus convergence: this binary's
//!   generated `ROUTES` table is the api registry's source of truth;
//!   pushing it to core's `SyncApis` converges the registry AND the
//!   template-permission endpoint bindings, then the (path, method)
//!   policy snapshot hot-reloads (AGENTS §8 的装载时序：sync → 收敛 →
//!   装载)。

use std::sync::Arc;

use proto::gen_admin::routes::ROUTES;
use proto::proto::authentication::service::v1 as auth_v1;
use proto::proto::identity::service::v1 as id_v1;
use proto::proto::monitor::service::v1 as mon_v1;
use proto::proto::monitor::service::v1 as monitor_v1;
use proto::proto::resource::service::v1 as resource_v1;
use rushwind_http_binding::ctx::RequestContext as Ctx;

use crate::services::map_status;
use crate::state::{status_error, AppState, StatusError};

/// 契约扫描语料 → core SyncApis（语料序去重；影子绑定不注册）。
pub fn corpus_apis() -> Vec<resource_v1::Api> {
    let mut seen = std::collections::BTreeSet::new();
    let mut apis = Vec::new();
    for route in ROUTES {
        if route.shadowed {
            continue;
        }
        let key = (route.method, route.path);
        if !seen.insert(key) {
            continue;
        }
        // operation id（gen-http 的 operation_id 即 rpc 全名尾段）。
        let module = route.service_fq.split('.').next().unwrap_or("admin");
        apis.push(resource_v1::Api {
            operation: Some(route.operation_id.to_string()),
            path: Some(route.path.to_string()),
            method: Some(route.method.to_string()),
            module: Some(module.to_string()),
            module_description: None,
            description: None,
            scope: Some(if route.path.starts_with("/admin/") {
                1
            } else {
                2
            }),
            status: Some(1),
            ..Default::default()
        });
    }
    apis
}

/// BFF 启动/sync 语料的推送 + 策略热更（wiring 装载时序的落点）。
pub async fn sync_and_reload(state: &Arc<AppState>) -> Result<usize, String> {
    let apis = corpus_apis();
    let mut core = proto::proto::resource::service::v1::api_service_client::ApiServiceClient::new(
        state.core_channel.clone(),
    );
    let count = apis.len();
    core.sync_apis(tonic::Request::new(resource_v1::SyncApisRequest { apis }))
        .await
        .map_err(|e| format!("sync apis: {e}"))?;
    let rules = crate::policy::reload_from_core(state).await?;
    tracing::info!(apis = count, rules, "api corpus synced; policies reloaded");
    Ok(rules)
}

/// ApiServiceHandlers::sync_apis 的手写形态（gen-proxies BEHAVIOR 指向）。
pub async fn sync_apis(
    state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<pbjson_types::Empty, StatusError> {
    sync_and_reload(state)
        .await
        .map_err(|e| status_error("INTERNAL_SERVER_ERROR", e))?;
    Ok(pbjson_types::Empty {})
}

/// walk-route 调试面（影子绑定 hand 挂载）：语料原样回显。
pub async fn walk_route_data(
    state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<resource_v1::ListApiResponse, StatusError> {
    let _ = state;
    let items: Vec<resource_v1::Api> = corpus_apis();
    let total = items.len() as i64;
    Ok(resource_v1::ListApiResponse { items, total })
}

/// map_status 借位（保持与 proxies 相同的错误面）。
pub fn status_of(e: tonic::Status) -> StatusError {
    map_status(e)
}

/// ── 回收站（BFF list 收 admin 包的请求消息 ↔ 域收 monitor 包的）───
///
/// list 把 PagingRequest 转成 ListRecycleBinRequest（keyword 语料透传
/// 不可靠——paging 的 query 字段带模糊语义；这里只传 limit，keyword 过滤
/// 由域侧 ILIKE 承担），响应 RecycleBinItem 同型透传。
pub async fn recycle_list(
    state: &Arc<AppState>,
    _ctx: &Ctx,
    req: proto::proto::admin::service::v1::ListRecycleBinRequest,
) -> Result<proto::proto::admin::service::v1::ListRecycleBinResponse, StatusError> {
    let mut core = monitor_v1::recycle_bin_service_client::RecycleBinServiceClient::new(
        state.core_channel.clone(),
    );
    let resp = core
        .list_recycle_bin(crate::services::with_operator(
            _ctx,
            proto::proto::monitor::service::v1::ListRecycleBinRequest {
                entity_type: req.entity_type,
                keyword: req.keyword,
                limit: req.limit,
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(proto::proto::admin::service::v1::ListRecycleBinResponse {
        total: resp.total,
        items: resp.items,
    })
}

pub async fn recycle_restore(
    state: &Arc<AppState>,
    _ctx: &Ctx,
    req: proto::proto::admin::service::v1::RestoreRecycleBinItemRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = monitor_v1::recycle_bin_service_client::RecycleBinServiceClient::new(
        state.core_channel.clone(),
    );
    // admin 包与 monitor 包同名不同型——字段搬运。
    let domain_req = monitor_v1::RestoreRecycleBinItemRequest {
        entity_type: req.entity_type,
        id: req.id,
    };
    core.restore_recycle_bin_item(crate::services::with_operator(_ctx, domain_req))
        .await
        .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

pub async fn recycle_purge(
    state: &Arc<AppState>,
    _ctx: &Ctx,
    req: proto::proto::admin::service::v1::PurgeRecycleBinItemRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = monitor_v1::recycle_bin_service_client::RecycleBinServiceClient::new(
        state.core_channel.clone(),
    );
    let domain_req = monitor_v1::PurgeRecycleBinItemRequest {
        entity_type: req.entity_type,
        id: req.id,
    };
    core.purge_recycle_bin_item(crate::services::with_operator(_ctx, domain_req))
        .await
        .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

/// ── 会话管理（token 族即会话——Redis `gwc:at/rt:<ct>:<uid>:<jti>`）───
///
/// BFF 直读 Redis 令牌族（同一 Redis 命名空间；会话视图从 jti/uid 装配，
/// ua/ip 未在签发时落族留空）。可信任设备/consent：本移植未接注册面——
/// 空列表即正确语义（无可列项）。
use proto::proto::admin::service::v1 as admin_v1;

fn scan_session_jtis(
    redis: &redis::aio::ConnectionManager,
    ct: u32,
    uid: i64,
) -> impl std::future::Future<Output = Vec<String>> + Send + '_ {
    let mut conn = redis.clone();
    async move {
        let pattern = format!("gwc:at:{ct}:{uid}:*");
        let mut cursor: u64 = 0;
        let mut out = Vec::new();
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
            out.extend(batch);
            cursor = next;
            if cursor == 0 {
                break;
            }
        }
        out.iter()
            .filter_map(|k| k.rsplit(':').next().map(str::to_owned))
            .collect()
    }
}

async fn revoke_jti(redis: &redis::aio::ConnectionManager, ct: u32, uid: i64, jti: &str) {
    let mut conn = redis.clone();
    let keys: Vec<String> = ["at", "rt"]
        .iter()
        .map(|f| format!("gwc:{f}:{ct}:{uid}:{jti}"))
        .collect();
    let _: Result<i64, _> = redis::AsyncCommands::del(&mut conn, keys).await;
}

async fn revoke_all_jtis(
    redis: &redis::aio::ConnectionManager,
    ct: u32,
    uid: i64,
    keep_jti: Option<&str>,
) -> i32 {
    let jtis = scan_session_jtis(redis, ct, uid).await;
    let mut revoked = 0i32;
    for jti in jtis {
        if keep_jti == Some(jti.as_str()) {
            continue;
        }
        revoke_jti(redis, ct, uid, &jti).await;
        revoked += 1;
    }
    revoked
}

fn sessions_of(
    uid: i64,
    username: &str,
    jtis: &[String],
    current_jti: &str,
) -> Vec<admin_v1::Session> {
    jtis.iter()
        .map(|jti| admin_v1::Session {
            session_id: jti.clone(),
            user_id: uid,
            username: username.to_string(),
            current: jti == current_jti,
            ..Default::default()
        })
        .collect()
}

fn operator_or_deny(ctx: &Ctx) -> Result<crate::token::UserTokenPayload, StatusError> {
    ctx.claims
        .as_ref()
        .and_then(crate::token::UserTokenPayload::from_claims)
        .ok_or_else(|| crate::state::status_error("UNAUTHORIZED", "missing identity"))
}

pub async fn list_my_sessions(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListSessionsResponse, StatusError> {
    let op = operator_or_deny(ctx)?;
    let jtis = scan_session_jtis(&state.redis, 0, op.user_id).await;
    Ok(admin_v1::ListSessionsResponse {
        items: sessions_of(op.user_id, &op.username, &jtis, &op.jti),
    })
}

pub async fn revoke_my_session(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::RevokeSessionRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let op = operator_or_deny(ctx)?;
    revoke_jti(&state.redis, 0, op.user_id, &req.id).await;
    Ok(pbjson_types::Empty {})
}

pub async fn revoke_other_sessions(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::RevokeSessionsResponse, StatusError> {
    let op = operator_or_deny(ctx)?;
    let revoked = revoke_all_jtis(&state.redis, 0, op.user_id, Some(&op.jti)).await;
    Ok(admin_v1::RevokeSessionsResponse { revoked })
}

pub async fn list_all_sessions(
    state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListSessionsResponse, StatusError> {
    // 管理面：SCAN 全平台 token 族（ct=0）并按 uid 去重。
    let mut conn = state.redis.clone();
    let mut cursor: u64 = 0;
    let mut seen: std::collections::BTreeMap<i64, (String, Vec<String>)> = Default::default();
    loop {
        let (next, batch): (u64, Vec<String>) = match redis::cmd("SCAN")
            .arg(cursor)
            .arg("MATCH")
            .arg("gwc:at:0:*")
            .arg("COUNT")
            .arg(100)
            .query_async(&mut conn)
            .await
        {
            Ok(v) => v,
            Err(_) => break,
        };
        for key in batch {
            // gwc:at:0:<uid>:<jti>
            let parts: Vec<&str> = key.split(':').collect();
            if parts.len() == 5 {
                if let Ok(uid) = parts[3].parse::<i64>() {
                    let jti = parts[4].to_string();
                    seen.entry(uid).or_default().1.push(jti);
                }
            }
        }
        cursor = next;
        if cursor == 0 {
            break;
        }
    }
    let items = seen
        .into_iter()
        .flat_map(|(uid, (username, jtis))| sessions_of(uid, &username, &jtis, ""))
        .collect();
    Ok(admin_v1::ListSessionsResponse { items })
}

pub async fn revoke_any_session(
    state: &Arc<AppState>,
    _ctx: &Ctx,
    req: admin_v1::RevokeAnySessionRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    revoke_jti(&state.redis, 0, req.user_id, &req.session_id).await;
    Ok(pbjson_types::Empty {})
}

pub async fn list_user_sessions(
    state: &Arc<AppState>,
    _ctx: &Ctx,
    req: admin_v1::ListUserSessionsRequest,
) -> Result<admin_v1::ListSessionsResponse, StatusError> {
    let jtis = scan_session_jtis(&state.redis, 0, req.id).await;
    Ok(admin_v1::ListSessionsResponse {
        items: sessions_of(req.id, "", &jtis, ""),
    })
}

pub async fn revoke_user_sessions(
    state: &Arc<AppState>,
    _ctx: &Ctx,
    req: admin_v1::RevokeUserSessionsRequest,
) -> Result<admin_v1::RevokeSessionsResponse, StatusError> {
    let revoked = revoke_all_jtis(&state.redis, 0, req.id, None).await;
    Ok(admin_v1::RevokeSessionsResponse { revoked })
}

// 可信任设备/consent：注册面未接（空列表 = 无可列项）。
pub async fn list_my_trusted_devices(
    _state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListTrustedDevicesResponse, StatusError> {
    Ok(Default::default())
}

pub async fn revoke_my_trusted_device(
    _state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: admin_v1::RevokeMyTrustedDeviceRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    // 可信任设备注册面未接——无可吊销项。
    Ok(pbjson_types::Empty {})
}

pub async fn revoke_all_my_trusted_devices(
    _state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::RevokeTrustedDevicesResponse, StatusError> {
    Ok(Default::default())
}

pub async fn list_user_trusted_devices(
    _state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: admin_v1::ListUserTrustedDevicesRequest,
) -> Result<admin_v1::ListTrustedDevicesResponse, StatusError> {
    Ok(Default::default())
}

pub async fn revoke_user_trusted_devices(
    _state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: admin_v1::RevokeUserTrustedDevicesRequest,
) -> Result<admin_v1::RevokeTrustedDevicesResponse, StatusError> {
    Ok(Default::default())
}

pub async fn list_my_consents(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListConsentsResponse, StatusError> {
    let mut core = auth_v1::authentication_service_client::AuthenticationServiceClient::new(
        state.core_channel.clone(),
    );
    let resp = core
        .list_o_auth_consents(crate::services::with_operator(
            ctx,
            auth_v1::ListOAuthConsentsRequest {
                user_id: operator_uid(ctx),
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::ListConsentsResponse {
        items: resp
            .items
            .into_iter()
            .map(|c| admin_v1::Consent {
                client_id: c.client_id,
                client_name: c.client_name,
                scope: c.scope,
                granted_at: c.granted_at,
            })
            .collect(),
    })
}

pub async fn revoke_my_consent(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::RevokeConsentRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = auth_v1::authentication_service_client::AuthenticationServiceClient::new(
        state.core_channel.clone(),
    );
    core.revoke_o_auth_consent(crate::services::with_operator(
        ctx,
        auth_v1::RevokeOAuthConsentRequest {
            user_id: operator_uid(ctx),
            client_id: req.id,
        },
    ))
    .await
    .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

// ── 操作者元数据助手 ────────────────────────────────────────────────

/// ctx claims 里的操作者 uid（0 = 系统）。
pub fn operator_uid(ctx: &Ctx) -> i64 {
    ctx.claims
        .as_ref()
        .and_then(|c| c.get("uid"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0)
}

fn operator_tenant(ctx: &Ctx) -> i64 {
    ctx.claims
        .as_ref()
        .and_then(|c| c.get("tid"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0)
}

// ── UserProfile 手写面（域 UserCredential/Consent/UserService 组合）──

pub async fn profile_list_my_authorized_apps(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<mon_v1::ListMyAuthorizedAppsResponse, StatusError> {
    let mut core =
        mon_v1::consent_service_client::ConsentServiceClient::new(state.core_channel.clone());
    let resp = core
        .list_my_authorized_apps(crate::services::with_operator(ctx, pbjson_types::Empty {}))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(resp)
}

pub async fn profile_revoke_my_authorized_app(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: mon_v1::RevokeMyAuthorizedAppRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core =
        mon_v1::consent_service_client::ConsentServiceClient::new(state.core_channel.clone());
    core.revoke_my_authorized_app(crate::services::with_operator(ctx, req))
        .await
        .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

pub async fn profile_close_account(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: id_v1::CloseAccountRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = id_v1::user_service_client::UserServiceClient::new(state.core_channel.clone());
    core.close_account(crate::services::with_operator(
        ctx,
        id_v1::CloseAccountRequest {
            user_id: operator_uid(ctx),
            remark: None,
        },
    ))
    .await
    .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

pub async fn profile_change_password(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: id_v1::ChangePasswordRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = auth_v1::user_credential_service_client::UserCredentialServiceClient::new(
        state.core_channel.clone(),
    );
    let identifier = ctx
        .claims
        .as_ref()
        .and_then(|c| c.get("sub"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    core.change_credential(crate::services::with_operator(
        ctx,
        auth_v1::ChangeCredentialRequest {
            identity_type: auth_v1::user_credential::IdentityType::Username as i32,
            identifier,
            old_credential: req.old_password,
            new_credential: req.new_password,
            need_decrypt: true,
        },
    ))
    .await
    .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

/// 头像/联系绑定的外部接缝（对象存储与验证码通道未移植）。
pub async fn profile_seam<Req, Resp>(
    _state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: Req,
) -> Result<Resp, StatusError> {
    Err(crate::state::internal_error(
        "avatar/contact channels require the external integration seam",
    ))
}

// ── ScimToken 手写面（admin ↔ identity 异包搬运）───────────────────

fn scim_token_out(t: id_v1::ScimToken) -> admin_v1::ScimToken {
    admin_v1::ScimToken {
        id: t.id,
        name: t.name,
        token_prefix: t.token_prefix,
        enabled: t.enabled,
        last_used_at: t.last_used_at,
        expires_at: t.expires_at,
        created_at: t.created_at,
    }
}

fn scim_target_out(t: id_v1::ProvisionTarget) -> admin_v1::ProvisionTarget {
    admin_v1::ProvisionTarget {
        id: t.id,
        name: t.name,
        base_url: t.base_url,
        enabled: t.enabled,
        last_synced_at: t.last_synced_at,
        last_error: t.last_error,
        org_unit_id: t.org_unit_id,
        created_at: t.created_at,
    }
}

fn scim_client(
    state: &Arc<AppState>,
) -> id_v1::scim_service_client::ScimServiceClient<tonic::transport::Channel> {
    id_v1::scim_service_client::ScimServiceClient::new(state.core_channel.clone())
}

pub async fn scim_create_token(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::CreateScimTokenRequest,
) -> Result<admin_v1::CreateScimTokenResponse, StatusError> {
    let mut core = scim_client(state);
    let resp = core
        .create_scim_token(crate::services::with_operator(
            ctx,
            id_v1::CreateScimTokenRequest {
                name: req.name,
                expires_at: None,
                tenant_id: operator_tenant(ctx),
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::CreateScimTokenResponse {
        token: resp.token.map(scim_token_out),
        plain_token: resp.plain_token,
    })
}

pub async fn scim_list_tokens(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListScimTokensResponse, StatusError> {
    let mut core = scim_client(state);
    let resp = core
        .list_scim_tokens(crate::services::with_operator(ctx, pbjson_types::Empty {}))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::ListScimTokensResponse {
        items: resp.items.into_iter().map(scim_token_out).collect(),
    })
}

pub async fn scim_delete_token(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::DeleteScimTokenRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = scim_client(state);
    core.delete_scim_token(crate::services::with_operator(
        ctx,
        id_v1::DeleteScimTokenRequest {
            id: req.id,
            tenant_id: operator_tenant(ctx),
        },
    ))
    .await
    .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

pub async fn scim_create_target(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::CreateProvisionTargetRequest,
) -> Result<admin_v1::ProvisionTarget, StatusError> {
    let mut core = scim_client(state);
    let resp = core
        .create_provision_target(crate::services::with_operator(
            ctx,
            id_v1::CreateProvisionTargetRequest {
                tenant_id: operator_tenant(ctx),
                name: req.name,
                base_url: req.base_url,
                token: req.token,
                enabled: req.enabled,
                org_unit_id: req.org_unit_id,
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(scim_target_out(resp))
}

pub async fn scim_list_targets(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListProvisionTargetsResponse, StatusError> {
    let mut core = scim_client(state);
    let resp = core
        .list_provision_targets(crate::services::with_operator(
            ctx,
            id_v1::ListProvisionTargetsRequest::default(),
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::ListProvisionTargetsResponse {
        items: resp.items.into_iter().map(scim_target_out).collect(),
    })
}

pub async fn scim_delete_target(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::DeleteProvisionTargetRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = scim_client(state);
    core.delete_provision_target(crate::services::with_operator(
        ctx,
        id_v1::DeleteProvisionTargetRequest {
            id: req.id,
            tenant_id: operator_tenant(ctx),
        },
    ))
    .await
    .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

pub async fn scim_set_target_enabled(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::SetProvisionTargetEnabledRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = scim_client(state);
    core.set_provision_target_enabled(crate::services::with_operator(
        ctx,
        id_v1::SetProvisionTargetEnabledRequest {
            id: req.id,
            enabled: req.enabled,
            tenant_id: operator_tenant(ctx),
        },
    ))
    .await
    .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

async fn scim_push_out(
    resp: Result<tonic::Response<id_v1::PushProvisionResponse>, tonic::Status>,
) -> Result<admin_v1::PushProvisionResponse, StatusError> {
    let inner = resp.map_err(map_status)?.into_inner();
    Ok(admin_v1::PushProvisionResponse {
        pushed: inner.pushed,
        failed: inner.failed,
        errors: inner.errors,
    })
}

pub async fn scim_push_user(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::PushUserToTargetsRequest,
) -> Result<admin_v1::PushProvisionResponse, StatusError> {
    let mut core = scim_client(state);
    let resp = core
        .push_user_to_targets(crate::services::with_operator(
            ctx,
            id_v1::PushUserToTargetsRequest {
                tenant_id: operator_tenant(ctx),
                user_id: req.user_id,
                target_ids: Vec::new(),
            },
        ))
        .await;
    scim_push_out(resp).await
}

pub async fn scim_push_group(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::PushGroupToTargetsRequest,
) -> Result<admin_v1::PushProvisionResponse, StatusError> {
    let mut core = scim_client(state);
    let resp = core
        .push_group_to_targets(crate::services::with_operator(
            ctx,
            id_v1::PushGroupToTargetsRequest {
                tenant_id: operator_tenant(ctx),
                org_unit_id: req.org_unit_id,
                target_ids: Vec::new(),
            },
        ))
        .await;
    scim_push_out(resp).await
}

pub async fn scim_push_all(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::PushAllToTargetRequest,
) -> Result<admin_v1::PushProvisionResponse, StatusError> {
    let mut core = scim_client(state);
    let resp = core
        .push_all_to_target(crate::services::with_operator(
            ctx,
            id_v1::PushAllToTargetRequest {
                tenant_id: operator_tenant(ctx),
                target_id: req.id,
            },
        ))
        .await;
    scim_push_out(resp).await
}

// ── Federation 手写面（admin ↔ identity 异包搬运）─────────────────

fn fed_provider_out(p: id_v1::IdentityProvider) -> admin_v1::IdentityProvider {
    admin_v1::IdentityProvider {
        id: p.id,
        name: p.name,
        r#type: p.r#type,
        display_name: p.display_name,
        icon_url: p.icon_url,
        config: p.config,
        enabled: p.enabled,
        sort_order: p.sort_order,
        email_domains: p.email_domains,
        created_at: p.created_at,
        updated_at: p.updated_at,
    }
}

fn fed_client(
    state: &Arc<AppState>,
) -> id_v1::federation_service_client::FederationServiceClient<tonic::transport::Channel> {
    id_v1::federation_service_client::FederationServiceClient::new(state.core_channel.clone())
}

pub async fn fed_list_enabled_providers(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListProvidersResponse, StatusError> {
    let mut core = fed_client(state);
    let resp = core
        .list_enabled_providers(crate::services::with_operator(ctx, pbjson_types::Empty {}))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::ListProvidersResponse {
        items: resp.items.into_iter().map(fed_provider_out).collect(),
        total: resp.total,
    })
}

pub async fn fed_list_providers(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListProvidersResponse, StatusError> {
    let mut core = fed_client(state);
    let resp = core
        .list_providers(crate::services::with_operator(ctx, pbjson_types::Empty {}))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::ListProvidersResponse {
        items: resp.items.into_iter().map(fed_provider_out).collect(),
        total: resp.total,
    })
}

pub async fn fed_create_provider(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::CreateProviderRequest,
) -> Result<admin_v1::IdentityProvider, StatusError> {
    let mut core = fed_client(state);
    let resp = core
        .create_provider(crate::services::with_operator(
            ctx,
            id_v1::CreateProviderRequest {
                tenant_id: operator_tenant(ctx),
                name: req.name,
                r#type: req.r#type,
                display_name: req.display_name,
                icon_url: req.icon_url,
                config: req.config,
                enabled: req.enabled,
                sort_order: req.sort_order,
                email_domains: Vec::new(),
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(fed_provider_out(resp))
}

pub async fn fed_update_provider(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::UpdateProviderRequest,
) -> Result<admin_v1::IdentityProvider, StatusError> {
    let mut core = fed_client(state);
    let resp = core
        .update_provider(crate::services::with_operator(
            ctx,
            id_v1::UpdateProviderRequest {
                id: req.id,
                display_name: req.display_name,
                icon_url: req.icon_url,
                config: req.config,
                enabled: req.enabled,
                sort_order: req.sort_order,
                email_domains: Vec::new(),
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(fed_provider_out(resp))
}

pub async fn fed_delete_provider(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::DeleteProviderRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = fed_client(state);
    core.delete_provider(crate::services::with_operator(
        ctx,
        id_v1::DeleteProviderRequest { id: req.id },
    ))
    .await
    .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

pub async fn fed_authorize(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::AuthorizeFederationRequest,
) -> Result<admin_v1::AuthorizeFederationResponse, StatusError> {
    let mut core = fed_client(state);
    let resp = core
        .authorize(crate::services::with_operator(
            ctx,
            id_v1::AuthorizeRequest {
                provider: req.provider,
                tenant_id: operator_tenant(ctx),
                redirect_uri: req.redirect_uri,
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::AuthorizeFederationResponse {
        authorize_url: resp.authorize_url,
        state: resp.state,
    })
}

pub async fn fed_callback(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::FederationCallbackRequest,
) -> Result<admin_v1::FederationCallbackResponse, StatusError> {
    let mut core = fed_client(state);
    let resp = core
        .callback(crate::services::with_operator(
            ctx,
            id_v1::CallbackRequest {
                provider: req.provider.clone(),
                callback_url: req.redirect_uri.clone(),
                tenant_id: operator_tenant(ctx),
                client_type: "admin".to_string(),
                client_id: String::new(),
                device_id: String::new(),
                params: Default::default(),
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::FederationCallbackResponse {
        access_token: resp.access_token,
        refresh_token: resp.refresh_token,
        token_type: resp.token_type,
        expires_in: resp.expires_in,
        refresh_expires_in: resp.refresh_expires_in,
        session_id: resp.session_id,
        user_id: resp.user_id,
        username: resp.username,
        mfa_required: resp.mfa_required,
        mfa_operation_id: resp.mfa_operation_id,
        redirect_uri: resp.redirect_uri,
        user_created: resp.user_created,
    })
}

fn fed_identity_out(i: id_v1::UserIdentity) -> admin_v1::UserIdentity {
    admin_v1::UserIdentity {
        id: i.id,
        user_id: i.user_id,
        provider_id: i.provider_id,
        external_id: i.external_id,
        email: i.email,
        username: i.username,
        display_name: i.display_name,
        avatar: i.avatar,
        linked_at: i.linked_at,
        last_login_at: i.last_login_at,
    }
}

pub async fn fed_list_provider_identities(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::ListProviderIdentitiesRequest,
) -> Result<admin_v1::ListUserIdentitiesResponse, StatusError> {
    let mut core = fed_client(state);
    let resp = core
        .list_provider_identities(crate::services::with_operator(
            ctx,
            id_v1::ListProviderIdentitiesRequest {
                provider_id: req.id,
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::ListUserIdentitiesResponse {
        items: resp.items.into_iter().map(fed_identity_out).collect(),
        total: resp.total,
    })
}

pub async fn fed_list_my_identities(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListUserIdentitiesResponse, StatusError> {
    let mut core = fed_client(state);
    let resp = core
        .list_user_identities(crate::services::with_operator(
            ctx,
            id_v1::ListUserIdentitiesRequest {
                user_id: operator_uid(ctx),
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::ListUserIdentitiesResponse {
        items: resp.items.into_iter().map(fed_identity_out).collect(),
        total: resp.total,
    })
}

pub async fn fed_unlink_my_identity(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::UnlinkIdentityRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = fed_client(state);
    core.unlink_identity(crate::services::with_operator(
        ctx,
        id_v1::UnlinkIdentityRequest { id: req.id },
    ))
    .await
    .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

// ── DirectorySync 手写面（纯转发薄壳）────────────────────────────

fn dir_client(
    state: &Arc<AppState>,
) -> id_v1::directory_sync_service_client::DirectorySyncServiceClient<tonic::transport::Channel> {
    id_v1::directory_sync_service_client::DirectorySyncServiceClient::new(
        state.core_channel.clone(),
    )
}

pub async fn dir_list_connectors(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListDirectoryConnectorsResponse, StatusError> {
    let mut core = dir_client(state);
    let resp = core
        .list_directory_connectors(crate::services::with_operator(ctx, pbjson_types::Empty {}))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::ListDirectoryConnectorsResponse { names: resp.names })
}

pub async fn dir_sync(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::SyncDirectoryRequest,
) -> Result<admin_v1::SyncDirectoryResponse, StatusError> {
    let mut core = dir_client(state);
    let resp = core
        .sync_directory(crate::services::with_operator(
            ctx,
            id_v1::SyncDirectoryRequest {
                tenant_id: operator_tenant(ctx),
                provider_id: req.provider_id,
                full: req.full,
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::SyncDirectoryResponse {
        org_units_created: resp.org_units_created,
        org_units_updated: resp.org_units_updated,
        users_created: resp.users_created,
        users_updated: resp.users_updated,
        users_disabled: resp.users_disabled,
        links_created: resp.links_created,
        errors: resp.errors,
    })
}

// ── MonitorAlertRule 手写面（admin ↔ monitor 同形搬运）────────────

fn alert_rule_out(r: mon_v1::MonitorAlertRule) -> admin_v1::MonitorAlertRule {
    admin_v1::MonitorAlertRule {
        id: r.id,
        name: r.name,
        metric: r.metric,
        comparator: r.comparator,
        threshold: r.threshold,
        window_minutes: r.window_minutes,
        severity: r.severity,
        cooldown_minutes: r.cooldown_minutes,
        last_fired_at: r.last_fired_at,
        recipient_user_id: r.recipient_user_id,
        is_enabled: r.is_enabled,
        remark: r.remark,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn alert_rule_into_domain(r: admin_v1::MonitorAlertRule) -> mon_v1::MonitorAlertRule {
    mon_v1::MonitorAlertRule {
        id: r.id,
        name: r.name,
        metric: r.metric,
        comparator: r.comparator,
        threshold: r.threshold,
        window_minutes: r.window_minutes,
        severity: r.severity,
        cooldown_minutes: r.cooldown_minutes,
        last_fired_at: r.last_fired_at,
        recipient_user_id: r.recipient_user_id,
        is_enabled: r.is_enabled,
        remark: r.remark,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn alert_client(
    state: &Arc<AppState>,
) -> mon_v1::monitor_alert_rule_service_client::MonitorAlertRuleServiceClient<
    tonic::transport::Channel,
> {
    mon_v1::monitor_alert_rule_service_client::MonitorAlertRuleServiceClient::new(
        state.core_channel.clone(),
    )
}

pub async fn alert_list(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: proto::proto::pagination::PagingRequest,
) -> Result<admin_v1::ListMonitorAlertRulesResponse, StatusError> {
    let mut core = alert_client(state);
    let resp = core
        .list_monitor_alert_rules(crate::services::with_operator(ctx, req))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::ListMonitorAlertRulesResponse {
        total: resp.total,
        items: resp.items.into_iter().map(alert_rule_out).collect(),
    })
}

pub async fn alert_create(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::CreateMonitorAlertRuleRequest,
) -> Result<admin_v1::MonitorAlertRule, StatusError> {
    let mut core = alert_client(state);
    let resp = core
        .create_monitor_alert_rule(crate::services::with_operator(
            ctx,
            mon_v1::CreateMonitorAlertRuleRequest {
                data: req.data.map(alert_rule_into_domain),
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(alert_rule_out(resp))
}

pub async fn alert_update(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::UpdateMonitorAlertRuleRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = alert_client(state);
    core.update_monitor_alert_rule(crate::services::with_operator(
        ctx,
        mon_v1::UpdateMonitorAlertRuleRequest {
            id: req.id,
            data: req.data.map(alert_rule_into_domain),
        },
    ))
    .await
    .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

pub async fn alert_delete(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::DeleteMonitorAlertRuleRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    let mut core = alert_client(state);
    core.delete_monitor_alert_rule(crate::services::with_operator(
        ctx,
        mon_v1::DeleteMonitorAlertRuleRequest { id: req.id },
    ))
    .await
    .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}

pub async fn alert_status(
    state: &Arc<AppState>,
    ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::EvaluateMonitorMetricsResponse, StatusError> {
    let mut core = alert_client(state);
    let resp = core
        .evaluate_monitor_metrics(crate::services::with_operator(
            ctx,
            mon_v1::EvaluateMonitorMetricsRequest::default(),
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    Ok(admin_v1::EvaluateMonitorMetricsResponse {
        metrics: resp
            .metrics
            .into_iter()
            .map(|m| admin_v1::MetricValue {
                metric: m.metric,
                value: m.value,
            })
            .collect(),
        rules: resp
            .rules
            .into_iter()
            .map(|r| admin_v1::RuleEvaluation {
                rule_id: r.rule_id,
                rule_name: r.rule_name,
                metric: r.metric,
                current_value: r.current_value,
                breached: r.breached,
            })
            .collect(),
    })
}

// ── 管理员改密（User 面路径参数 ↔ 域凭据重置）────────────────────

pub async fn edit_user_password(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: id_v1::EditUserPasswordRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    // 目标用户用户名（凭据标识）。
    let mut users = id_v1::user_service_client::UserServiceClient::new(state.core_channel.clone());
    let target = users
        .get(crate::services::with_operator(
            ctx,
            id_v1::GetUserRequest {
                query_by: Some(id_v1::get_user_request::QueryBy::Id(req.user_id)),
                view_mask: None,
            },
        ))
        .await
        .map_err(map_status)?
        .into_inner();
    let username = target.username.clone().unwrap_or_default();
    if username.is_empty() {
        return Err(crate::state::status_error(
            "NOT_FOUND",
            "user has no username credential",
        ));
    }
    let mut creds = auth_v1::user_credential_service_client::UserCredentialServiceClient::new(
        state.core_channel.clone(),
    );
    creds
        .reset_credential(crate::services::with_operator(
            ctx,
            auth_v1::ResetCredentialRequest {
                identity_type: auth_v1::user_credential::IdentityType::Username as i32,
                identifier: username,
                new_credential: req.new_password,
                need_decrypt: true,
            },
        ))
        .await
        .map_err(map_status)?;
    Ok(pbjson_types::Empty {})
}


// ── 控制台品牌（租户行品牌字段聚合）────────────────────────────

pub async fn tenant_branding(
    state: &Arc<AppState>,
    ctx: &Ctx,
    req: admin_v1::GetBrandingRequest,
) -> Result<admin_v1::BrandingResponse, StatusError> {
    // code 缺省 = 平台租户（0）；带 code 时按 code 定位。
    let mut tenants =
        id_v1::tenant_service_client::TenantServiceClient::new(state.core_channel.clone());
    // 平台租户行可能不存在（租户按需建档）——查不到时回退内建品牌。
    let row = if req.code.is_empty() {
        match tenants
            .get(crate::services::with_operator(
                ctx,
                id_v1::GetTenantRequest {
                    query_by: Some(id_v1::get_tenant_request::QueryBy::Id(0)),
                    view_mask: None,
                },
            ))
            .await
        {
            Ok(r) => r.into_inner(),
            Err(_) => id_v1::Tenant::default(),
        }
    } else {
        match tenants
            .get(crate::services::with_operator(
                ctx,
                id_v1::GetTenantRequest {
                    query_by: Some(id_v1::get_tenant_request::QueryBy::Code(req.code)),
                    view_mask: None,
                },
            ))
            .await
        {
            Ok(r) => r.into_inner(),
            Err(_) => id_v1::Tenant::default(),
        }
    };
    Ok(admin_v1::BrandingResponse {
        tenant_code: row.code.clone().unwrap_or_default(),
        display_name: row
            .brand_display_name
            .clone()
            .or(row.name)
            .unwrap_or_else(|| "RushWind IAM".to_string()),
        logo_url: row.logo_url.unwrap_or_default(),
        primary_color: row.brand_primary_color.unwrap_or_default(),
        login_domain: row.brand_login_domain.unwrap_or_default(),
        captcha: Some(admin_v1::CaptchaChallengeConfig {
            enabled: false,
            provider: String::new(),
            site_key: String::new(),
        }),
    })
}
