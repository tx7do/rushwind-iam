//! The (path, method) RBAC policy gate — the reference's OPA engine
//! position (AGENTS §8), reimplemented as a plain matcher (the policy
//! model is (resource pattern, action) pairs per subject; the rego
//! evaluator's semantics reduce to segment matching over the api
//! registry templates).
//!
//! 语义钉（改动前必读）：
//! - 快照自 core 的 `RoleService.ListRoleApiEndpointPolicies` 拉取
//!   （启动装载一次；`sync_apis`/角色变更后热更）；
//! - **fail-closed**：快照未装载/装载失败 = 全量拒绝（Go 同款）；
//! - 绑定存 (path, method) **模板**（api registry 形态），请求路径按
//!   段匹配：模板段 `{param}`/`*` 通配单段；
//! - 免鉴权面（AUTH_FREE）不走本门。

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// 进程内策略快照。装载计数为 0 = 未装载（全量拒绝）。
#[derive(Default)]
pub struct PolicySnapshot {
    inner: std::sync::RwLock<HashMap<String, HashSet<(String, String)>>>,
    loaded_rules: AtomicUsize,
}

impl PolicySnapshot {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// 装载（覆盖式）。空快照同样计入（角色无绑定 = 合法空集）。
    pub fn load(&self, policies: Vec<(String, Vec<(String, String)>)>) {
        let mut map: HashMap<String, HashSet<(String, String)>> = HashMap::new();
        let mut count = 0usize;
        for (role_code, endpoints) in policies {
            let set = map.entry(role_code).or_default();
            for ep in endpoints {
                if set.insert(ep) {
                    count += 1;
                }
            }
        }
        *self.inner.write().expect("policy lock") = map;
        self.loaded_rules.store(count, Ordering::Relaxed);
        tracing::info!(rules = count, "reloaded policy rules");
    }

    pub fn loaded_rules(&self) -> usize {
        self.loaded_rules.load(Ordering::Relaxed)
    }

    /// 授权判定：任一角色命中 (method, path) 即放行。
    pub fn authorize(&self, roles: &[String], method: &str, path: &str) -> bool {
        if roles.is_empty() {
            return false;
        }
        let map = self.inner.read().expect("policy lock");
        for role in roles {
            let Some(set) = map.get(role) else {
                continue;
            };
            for (bound_method, bound_path) in set {
                if method_eq(bound_method, method) && path_match(bound_path, path) {
                    return true;
                }
            }
        }
        false
    }
}

/// method 大小写不敏感（api registry 存大写，HTTP 线上是大写；宽容对齐）。
fn method_eq(bound: &str, actual: &str) -> bool {
    bound.eq_ignore_ascii_case(actual)
}

/// 段匹配：模板段 `{param}`/`*` 通配单段；其余字面相等。
pub fn path_match(template: &str, path: &str) -> bool {
    let t: Vec<&str> = template.split('/').filter(|s| !s.is_empty()).collect();
    let p: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if t.len() != p.len() {
        return false;
    }
    t.iter()
        .zip(p.iter())
        .all(|(ts, ps)| *ts == *ps || ts.starts_with('{') || *ts == "*")
}

/// 从 core 拉取快照并装载（startup / sync_apis 后）。
pub async fn reload_from_core(state: &Arc<AppState>) -> Result<usize, String> {
    let mut core =
        proto::proto::permission::service::v1::role_service_client::RoleServiceClient::new(
            state.core_channel.clone(),
        );
    let resp = core
        .list_role_api_endpoint_policies(tonic::Request::new(
            proto::proto::permission::service::v1::ListRoleApiEndpointPoliciesRequest {},
        ))
        .await
        .map_err(|e| format!("list policies: {e}"))?
        .into_inner();
    let policies: Vec<(String, Vec<(String, String)>)> = resp
        .items
        .into_iter()
        .map(|p| {
            (
                p.role_code,
                p.endpoints
                    .into_iter()
                    .map(|e| (e.method.to_uppercase(), e.path))
                    .collect(),
            )
        })
        .collect();
    let total: usize = policies.iter().map(|(_, eps)| eps.len()).sum();
    state.policies.load(policies);
    Ok(total)
}

use crate::state::AppState;

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> PolicySnapshot {
        let s = PolicySnapshot::default();
        s.load(vec![(
            "platform:admin".to_string(),
            vec![
                ("GET".to_string(), "/admin/v1/users/{id}".to_string()),
                ("GET".to_string(), "/admin/v1/users".to_string()),
                ("POST".to_string(), "/admin/v1/roles".to_string()),
            ],
        )]);
        s
    }

    #[test]
    fn empty_roles_deny_fail_closed() {
        assert!(!snapshot().authorize(&[], "GET", "/admin/v1/users"));
    }

    #[test]
    fn unloaded_snapshot_denies_everyone() {
        let s = PolicySnapshot::default();
        assert!(!s.authorize(&["platform:admin".to_string()], "GET", "/x"));
    }

    #[test]
    fn template_segments_match_params() {
        let s = snapshot();
        assert!(s.authorize(&["platform:admin".into()], "GET", "/admin/v1/users/42"));
        assert!(s.authorize(&["platform:admin".into()], "GET", "/admin/v1/users"));
        assert!(!s.authorize(&["platform:admin".into()], "GET", "/admin/v1/tenants"));
        assert!(!s.authorize(&["platform:admin".into()], "POST", "/admin/v1/users"));
    }

    #[test]
    fn segment_count_mismatch_refuses() {
        let s = snapshot();
        assert!(!s.authorize(
            &["platform:admin".into()],
            "GET",
            "/admin/v1/users/42/extra"
        ));
    }
}
