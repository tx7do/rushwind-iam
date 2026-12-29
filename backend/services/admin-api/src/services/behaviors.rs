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
    _state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: pbjson_types::Empty,
) -> Result<admin_v1::ListConsentsResponse, StatusError> {
    Ok(Default::default())
}

pub async fn revoke_my_consent(
    _state: &Arc<AppState>,
    _ctx: &Ctx,
    _req: admin_v1::RevokeConsentRequest,
) -> Result<pbjson_types::Empty, StatusError> {
    Ok(pbjson_types::Empty {})
}

