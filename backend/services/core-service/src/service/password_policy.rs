//! The password-policy enforcement — the core side reads the same
//! config the admin face writes (the BFF hand face stores it in Redis
//! `iam:config:password_policy`; the reference's core reads the shared
//! authenticator.yaml). Missing config = the defaults (min length 8,
//! no class requirements). Every password-set path routes through
//! [`validate`].

use redis::AsyncCommands;
use tonic::Status;

use crate::state::AppState;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Policy {
    #[serde(default = "default_min_length")]
    pub min_length: i32,
    #[serde(default)]
    pub require_uppercase: bool,
    #[serde(default)]
    pub require_lowercase: bool,
    #[serde(default)]
    pub require_digit: bool,
    #[serde(default)]
    pub require_special: bool,
}

fn default_min_length() -> i32 {
    8
}

impl Default for Policy {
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

pub async fn load(state: &AppState) -> Policy {
    let mut conn = state.redis.clone();
    let raw: Option<String> = conn.get("iam:config:password_policy").await.ok().flatten();
    raw.and_then(|r| serde_json::from_str(&r).ok())
        .unwrap_or_default()
}

/// 密码强度校验（min_length<=0 按 8 处理，对齐参考）。
pub fn check(policy: &Policy, password: &str) -> Result<(), Status> {
    let min = if policy.min_length <= 0 {
        8
    } else {
        policy.min_length
    };
    if (password.len() as i32) < min {
        return Err(Status::invalid_argument(format!(
            "password must be at least {min} characters"
        )));
    }
    if policy.require_uppercase && !password.chars().any(|c| c.is_ascii_uppercase()) {
        return Err(Status::invalid_argument(
            "password must contain an uppercase letter",
        ));
    }
    if policy.require_lowercase && !password.chars().any(|c| c.is_ascii_lowercase()) {
        return Err(Status::invalid_argument(
            "password must contain a lowercase letter",
        ));
    }
    if policy.require_digit && !password.chars().any(|c| c.is_ascii_digit()) {
        return Err(Status::invalid_argument("password must contain a digit"));
    }
    if policy.require_special && !password.chars().any(|c| !c.is_ascii_alphanumeric()) {
        return Err(Status::invalid_argument(
            "password must contain a special character",
        ));
    }
    Ok(())
}

/// 装载 + 校验一步（全部设密路径的入口）。
pub async fn validate(state: &AppState, password: &str) -> Result<(), Status> {
    let policy = load(state).await;
    check(&policy, password)
}
