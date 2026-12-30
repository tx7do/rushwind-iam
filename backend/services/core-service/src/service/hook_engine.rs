//! The hook dispatch engine — the reference's `pkg/hook.Handler`
//! position. Domain services call [`emit`] on lifecycle events; the
//! engine reads the admin face's config ledger (Redis
//! `iam:config:hook_configs` + `iam:config:hooks_enabled`), fires the
//! matching webhooks fire-and-forget (ureq, blocking in a spawned
//! task) and records every attempt in `sys_hook_deliveries` — the
//! table the admin console's deliveries face reads.

use std::sync::Arc;

use sea_orm::ActiveModelTrait;
use serde::Serialize;

use crate::state::AppState;
use store::entities::sys_hook_deliveries;

#[derive(serde::Deserialize, Clone)]
struct HookConfigRow {
    name: String,
    event: String,
    url: String,
    #[serde(default)]
    secret: String,
    #[serde(default)]
    headers: std::collections::HashMap<String, String>,
    #[serde(default = "default_timeout_ms")]
    timeout_ms: u64,
}

fn default_timeout_ms() -> u64 {
    10_000
}

/// hook 事件负载（对齐参考的 event envelope 形状）。
#[derive(Serialize)]
struct HookPayload<'a> {
    event_type: &'a str,
    tenant_id: i64,
    actor_id: i64,
    subject_id: i64,
    timestamp: String,
}

/// 事件出口：读台账 → 命中配置逐个异步派发。失败不阻断业务
///（fail-open，与参考一致）。
pub fn emit(
    state: &Arc<AppState>,
    event_type: &str,
    tenant_id: i64,
    actor_id: i64,
    subject_id: i64,
) {
    let state = Arc::clone(state);
    let event_type = event_type.to_string();
    tokio::spawn(async move {
        let enabled: Option<bool> = {
            let mut conn = state.redis.clone();
            let raw: Option<String> =
                redis::AsyncCommands::get(&mut conn, "iam:config:hooks_enabled")
                    .await
                    .ok()
                    .flatten();
            raw.and_then(|r| serde_json::from_str(&r).ok())
        };
        if !enabled.unwrap_or(false) {
            return;
        }
        let configs: Vec<HookConfigRow> = {
            let mut conn = state.redis.clone();
            let raw: Option<String> =
                redis::AsyncCommands::get(&mut conn, "iam:config:hook_configs")
                    .await
                    .ok()
                    .flatten();
            raw.and_then(|r| serde_json::from_str(&r).ok())
                .unwrap_or_default()
        };
        let payload = HookPayload {
            event_type: &event_type,
            tenant_id,
            actor_id,
            subject_id,
            timestamp: store::now().to_rfc3339(),
        };
        let body = serde_json::to_string(&payload).unwrap_or_default();
        for cfg in configs.into_iter().filter(|c| c.event == event_type) {
            dispatch(
                &state,
                &event_type,
                &cfg,
                tenant_id,
                actor_id,
                subject_id,
                &body,
            )
            .await;
        }
    });
}

/// 单目标派发：ureq 阻塞式小客户端（独立任务内），落 deliveries。
async fn dispatch(
    state: &AppState,
    event_type: &str,
    cfg: &HookConfigRow,
    tenant_id: i64,
    actor_id: i64,
    subject_id: i64,
    body: &str,
) {
    let started = std::time::Instant::now();
    let url = cfg.url.clone();
    let secret = cfg.secret.clone();
    let headers = cfg.headers.clone();
    let timeout_ms = cfg.timeout_ms;
    let event = event_type.to_string();
    let body = body.to_string();
    // 阻塞 IO 放专用线程池，不占异步 worker。
    let result: Result<Result<(), String>, tokio::task::JoinError> =
        tokio::task::spawn_blocking(move || {
            let agent = ureq::post(&url)
                .timeout(std::time::Duration::from_millis(timeout_ms))
                .set("Content-Type", "application/json")
                .set("X-Hook-Event", &event);
            let agent = if secret.is_empty() {
                agent
            } else {
                // 共享密钥头（参考为 HMAC-SHA256 签名头，通道语义一致；
                // 签名算法随引擎细化）。
                agent.set("X-Hook-Secret", &secret)
            };
            let mut agent = agent;
            for (k, v) in &headers {
                agent = agent.set(k, v);
            }
            agent
                .send_string(&body)
                .map(|_| ())
                .map_err(|e| e.to_string())
        })
        .await;
    let (success, error) = match result {
        Ok(Ok(())) => (true, None),
        Ok(Err(e)) => (false, Some(e)),
        Err(e) => (false, Some(format!("join: {e}"))),
    };
    let active = sys_hook_deliveries::ActiveModel {
        tenant_id: sea_orm::Set((tenant_id > 0).then_some(tenant_id)),
        event_type: sea_orm::Set(Some(event_type.to_string())),
        action: sea_orm::Set(Some(cfg.name.clone())),
        actor_id: sea_orm::Set(Some(actor_id)),
        subject_id: sea_orm::Set(Some(subject_id)),
        success: sea_orm::Set(Some(success)),
        error: sea_orm::Set(error),
        duration_ms: sea_orm::Set(Some(started.elapsed().as_millis() as i64)),
        created_at: sea_orm::Set(Some(store::now())),
        ..Default::default()
    };
    // 台账写失败仅记日志（deliveries 不阻断业务）。
    if let Err(e) = active.insert(&state.db).await {
        tracing::warn!(error = %e, "hook delivery row insert failed");
    }
}
