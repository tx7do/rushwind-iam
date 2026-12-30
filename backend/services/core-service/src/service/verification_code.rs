//! The verification-code cache — a faithful port of the reference's
//! `verification_code_cache.go`: scene-scoped 6-digit codes with a
//! 10-minute TTL, a per-target resend throttle (60s), a per-IP hourly
//! send cap (20), and a per-code attempt counter that invalidates the
//! code after 5 mismatches. The delivery channel (mail/SMS) is the
//! external seam — codes are logged, not sent.

use redis::AsyncCommands;
use tonic::Status;

use crate::state::AppState;

pub const SCENE_REGISTER: &str = "register";
pub const SCENE_RESET_PASSWORD: &str = "reset_password";
pub const SCENE_EMAIL_BIND: &str = "email_bind";
pub const SCENE_LOGIN_OTP: &str = "login_otp";

const CODE_TTL_SECS: u64 = 10 * 60;
const MAX_ATTEMPTS: i64 = 5;
const RESEND_INTERVAL_SECS: u64 = 60;
const IP_HOURLY_LIMIT: i64 = 20;

fn code_key(scene: &str, target: &str) -> String {
    format!("verify:code:{scene}:{target}")
}

fn attempt_key(scene: &str, target: &str) -> String {
    format!("verify:attempt:{scene}:{target}")
}

fn resend_key(scene: &str, target: &str) -> String {
    format!("verify:resend:{scene}:{target}")
}

fn ip_key(scene: &str, ip: &str) -> String {
    format!("verify:ip:{scene}:{ip}")
}

/// 签发验证码（重发节流 + IP 频控；通道接缝——码走 tracing 日志）。
pub async fn issue(state: &AppState, scene: &str, target: &str, ip: &str) -> Result<(), Status> {
    let mut conn = state.redis.clone();
    // IP 小时频控先行（对齐参考次序：频控命中不烧重发窗口）。
    let ipk = ip_key(scene, ip);
    let count: i64 = conn.incr(&ipk, 1i64).await.unwrap_or(0);
    if count == 1 {
        let _: Result<i64, _> = conn.expire(&ipk, 3600i64).await;
    }
    if count > IP_HOURLY_LIMIT {
        return Err(Status::resource_exhausted(
            "verification code hourly limit exceeded",
        ));
    }
    // 重发节流：SET NX EX 60
    let fresh: Option<String> = redis::cmd("SET")
        .arg(resend_key(scene, target))
        .arg("1")
        .arg("NX")
        .arg("EX")
        .arg(RESEND_INTERVAL_SECS)
        .query_async(&mut conn)
        .await
        .map_err(|e| Status::internal(e.to_string()))?;
    if fresh.is_none() {
        return Err(Status::resource_exhausted(
            "verification code requested too frequently",
        ));
    }
    // 6 位数字码（crypto 随机）
    let code = new_code();
    let _: Result<String, _> = conn
        .set_ex(code_key(scene, target), &code, CODE_TTL_SECS)
        .await;
    let _: Result<i64, _> = conn.del(attempt_key(scene, target)).await;
    // 邮件/短信通道为外部接缝——码落 tracing（开发态自取）。
    tracing::info!(target: "verification_code", scene, target, code, "verification code issued (delivery seam)");
    Ok(())
}

/// 校验验证码：不匹配计数（5 次作废），成功即消费。
pub async fn verify(state: &AppState, scene: &str, target: &str, code: &str) -> Result<(), Status> {
    let mut conn = state.redis.clone();
    let key = code_key(scene, target);
    let stored: Option<String> = conn
        .get(&key)
        .await
        .map_err(|e| Status::internal(e.to_string()))?;
    let Some(stored) = stored else {
        return Err(Status::invalid_argument(
            "verification code invalid or expired",
        ));
    };
    if stored != code {
        let attempts: i64 = conn
            .incr(attempt_key(scene, target), 1i64)
            .await
            .unwrap_or(0);
        if attempts == 1 {
            let _: Result<i64, _> = conn
                .expire(attempt_key(scene, target), CODE_TTL_SECS as i64)
                .await;
        }
        if attempts >= MAX_ATTEMPTS {
            let _: Result<i64, _> = conn.del(vec![key, attempt_key(scene, target)]).await;
            return Err(Status::invalid_argument(
                "verification code invalid or expired",
            ));
        }
        return Err(Status::invalid_argument("verification code mismatch"));
    }
    let _: Result<i64, _> = conn.del(vec![key, attempt_key(scene, target)]).await;
    Ok(())
}

/// 6 位数字码。
fn new_code() -> String {
    use rand::Rng;
    let mut rng = rand::rng();
    format!("{:06}", rng.random_range(0..1_000_000))
}
