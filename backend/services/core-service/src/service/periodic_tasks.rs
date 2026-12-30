//! The periodic tasks skeleton (the reference's asynq_server.go
//! position, replaced by tokio intervals + the `sys_tasks` registry):
//!
//! * startup seeds the registry (`sys_tasks`) with the built-in entries
//!   (idempotent by type_name); the console's periodic-task face
//!   toggles `enable` — the loop re-reads the registry each tick so
//!   toggles take effect without a restart;
//! * built-in faces (the ones the community build actually needs):
//!   - `oidc:auth-code-cleanup` — expired authorization codes purge
//!   - `audit:token-cleanup` — expired refresh-token registrations
//! - the cron_spec column is informational this phase (the loop ticks
//!   at a fixed interval); per-task cron parsing lands with the first
//!   consumer that needs staggered schedules.

use std::sync::Arc;

use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, Set};
use store::entities::{iam_authorization_codes, sys_tasks};

use crate::state::AppState;

use proto::proto::permission::service::v1 as perm_v1;

const TICK_SECS: u64 = 300; // 5 分钟（对齐 notification_delivery_sweep 的 cron）

/// 内置任务注册（幂等：按 type_name 收敛）。
pub async fn seed_registry(db: &sea_orm::DatabaseConnection) -> Result<(), sea_orm::DbErr> {
    use sea_orm::ActiveModelTrait;
    let builtins = [
        ("oidc:auth-code-cleanup", "授权码过期清理"),
        ("audit:token-cleanup", "刷新令牌登记清理"),
        ("dynamic_group_reconcile", "动态组成员重算"),
        ("privilege_elevation_expire", "JIT 特权到期回收"),
    ];
    for (type_name, remark) in builtins {
        let existing = sys_tasks::Entity::find()
            .filter(sys_tasks::Column::TypeName.eq(type_name))
            .one(db)
            .await?;
        if existing.is_none() {
            let row = sys_tasks::ActiveModel {
                tenant_id: Set(Some(0)),
                r#type: Set(Some("periodic".to_string())),
                type_name: Set(Some(type_name.to_string())),
                cron_spec: Set(Some("*/5 * * * *".to_string())),
                enable: Set(Some(true)),
                remark: Set(Some(remark.to_string())),
                created_at: Set(Some(store::now())),
                updated_at: Set(Some(store::now())),
                ..Default::default()
            };
            row.insert(db).await?;
        }
    }
    Ok(())
}

/// 读启用的任务名集合。
async fn enabled_tasks(state: &AppState) -> Vec<String> {
    let rows = sys_tasks::Entity::find()
        .filter(sys_tasks::Column::Enable.eq(true))
        .all(&state.db)
        .await
        .unwrap_or_default();
    // BFF periodic 面的开关台账（iam:config:periodic_enabled）为显式
    // 覆写：任务名命中 false 时不跑（对齐参考的 yaml 开关热读语义）。
    let overrides: std::collections::HashMap<String, bool> = {
        use redis::AsyncCommands;
        let mut conn = state.redis.clone();
        let raw: Option<String> = conn.get("iam:config:periodic_enabled").await.ok().flatten();
        raw.and_then(|r| serde_json::from_str(&r).ok())
            .unwrap_or_default()
    };
    rows.into_iter()
        .filter_map(|t| t.type_name)
        .filter(|name| overrides.get(name).copied().unwrap_or(true))
        .collect()
}

/// 内置任务面。
async fn run_task(state: std::sync::Arc<AppState>, type_name: &str) -> Option<String> {
    match type_name {
        "dynamic_group_reconcile" => {
            let svc = crate::service::permission_domain_services::DynamicGroupService {
                state: std::sync::Arc::clone(&state),
            };
            let req = tonic::Request::new(perm_v1::ReconcileAllDynamicGroupsRequest {
                prune: Some(true),
            });
            match <crate::service::permission_domain_services::DynamicGroupService as perm_v1::dynamic_group_service_server::DynamicGroupService>::reconcile_all(
                &svc, req,
            )
            .await
            {
                Ok(r) => Some(format!("reconciled {} groups", r.into_inner().results.len())),
                Err(_) => None,
            }
        }
        "privilege_elevation_expire" => {
            let svc = crate::service::permission_domain_services::PrivilegeElevationService {
                state: std::sync::Arc::clone(&state),
            };
            let req = tonic::Request::new(perm_v1::ExpirePrivilegeElevationsRequest { user_id: 0 });
            match <crate::service::permission_domain_services::PrivilegeElevationService as perm_v1::privilege_elevation_service_server::PrivilegeElevationService>::expire(
                &svc, req,
            )
            .await
            {
                Ok(r) => Some(format!("expired {} elevations", r.into_inner().expired)),
                Err(_) => None,
            }
        }
        "oidc:auth-code-cleanup" => {
            let result = iam_authorization_codes::Entity::delete_many()
                .filter(iam_authorization_codes::Column::ExpiresAt.lt(store::now()))
                .filter(iam_authorization_codes::Column::Used.eq(true))
                .exec(&state.db)
                .await;
            match result {
                Ok(r) if r.rows_affected > 0 => {
                    Some(format!("purged {} expired codes", r.rows_affected))
                }
                _ => None,
            }
        }
        "audit:token-cleanup" => {
            // 刷新令牌登记（Redis TTL 自管）——本面清 DB 侧过期消费码残留。
            let result = iam_authorization_codes::Entity::delete_many()
                .filter(
                    iam_authorization_codes::Column::ExpiresAt
                        .lt(store::now() - chrono::Duration::hours(1)),
                )
                .exec(&state.db)
                .await;
            match result {
                Ok(r) if r.rows_affected > 0 => {
                    Some(format!("purged {} stale codes", r.rows_affected))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// 启动周期循环（main 装配处 spawn）。
pub async fn run(state: Arc<AppState>) {
    // 注册表种子。
    if let Err(e) = seed_registry(&state.db).await {
        tracing::warn!(error = %e, "task registry seed failed");
    }
    tracing::info!(interval_secs = TICK_SECS, "periodic tasks started");
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(TICK_SECS));
    loop {
        interval.tick().await;
        let enabled = enabled_tasks(&state).await;
        for name in &enabled {
            if let Some(detail) = run_task(std::sync::Arc::clone(&state), name).await {
                tracing::info!(task = name, detail, "periodic task ran");
            }
        }
    }
}
