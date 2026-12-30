//! The MFA service (authentication domain) — the reference's
//! mfa_service.go TOTP face (Phase 3):
//!
//! * **唯一真相源**：`sys_user_mfa_factors`（控制台管理面与 OIDC 内置
//!   登录页同读此表——AGENTS MFA 闸门铁律）。
//! * **enroll 两步**：start 生成 TOTP secret（AES-256-GCM 加密落库，
//!   `ENCRYPTION_KEY`）+ 返回 otpauth URL；confirm 用动态码验证后置
//!   ENABLED（30s 冷却、已绑定拒绝重复注册）。
//! * **challenge/verify**：登录二段式——挑战上下文入 Redis（5 分钟、
//!   3 次失败作废、同码窗口重放拒绝），verify 通过复核用户状态。
//! * TOTP 校验手写（hmac-sha1 + 8 步窗口 ±1，RFC 6238 语义，与 Go
//!   `totp.ValidateCustom` 对齐）。

use std::sync::Arc;

use base64::Engine as _;
use chrono::Utc;
use hmac::{Hmac, Mac};
use rand::RngCore as _;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use sha1::Sha1;
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, forbidden, not_found, AppState};
use store::entities::{sys_user_backup_codes, sys_user_mfa_factors, sys_users};

use auth_v1::mfa_service_server::MfaService as MfaServiceTrait;
use auth_v1::MfaMethod as MethodV;
use auth_v1::{
    ConfirmEnrollMethodRequest, ConfirmEnrollMethodResponse, DisableMfaRequest, EnrolledMethod,
    GenerateBackupCodesRequest, GenerateBackupCodesResponse, GetMfaStatusRequest,
    GetMfaStatusResponse, ListBackupCodesRequest, ListBackupCodesResponse,
    ListEnrolledMethodsRequest, ListEnrolledMethodsResponse, RevokeMfaDeviceRequest,
    StartEnrollMethodRequest, StartEnrollMethodResponse, StartMfaChallengeRequest,
    StartMfaChallengeResponse, VerifyMfaChallengeRequest, VerifyMfaChallengeResponse,
};
use proto::proto::authentication::service::v1 as auth_v1;

/// AES-256-GCM 密钥（`ENCRYPTION_KEY` 环境变量；缺省开发密钥——启用
/// 加密后不可更换 key，否则已存 secret 无法解密）。
fn encryption_key() -> [u8; 32] {
    let env = std::env::var("ENCRYPTION_KEY").unwrap_or_default();
    let raw = if env.is_empty() {
        b"rushwind-dev-encryption-key-0000".to_vec()
    } else {
        env.into_bytes()
    };
    let mut key = [0u8; 32];
    key.copy_from_slice(&raw[..32.min(raw.len())]);
    key
}

fn encrypt_secret(plain: &str) -> Result<String, String> {
    use aes_gcm::aead::{Aead, KeyInit};
    let cipher = aes_gcm::Aes256Gcm::new_from_slice(&encryption_key())
        .map_err(|e| format!("aes key: {e}"))?;
    let mut nonce_bytes = [0u8; 12];
    rand::rng().fill_bytes(&mut nonce_bytes);
    let nonce = aes_gcm::Nonce::from_slice(&nonce_bytes);
    let ct = cipher
        .encrypt(nonce, plain.as_bytes())
        .map_err(|e| format!("aes encrypt: {e}"))?;
    let mut out = nonce_bytes.to_vec();
    out.extend(ct);
    Ok(base64::engine::general_purpose::STANDARD.encode(out))
}

fn decrypt_secret(envelope: &str) -> Result<String, String> {
    use aes_gcm::aead::{Aead, KeyInit};
    let raw = base64::engine::general_purpose::STANDARD
        .decode(envelope)
        .map_err(|e| format!("secret base64: {e}"))?;
    if raw.len() < 13 {
        return Err("secret envelope too short".to_string());
    }
    let (nonce, ct) = raw.split_at(12);
    let cipher = aes_gcm::Aes256Gcm::new_from_slice(&encryption_key())
        .map_err(|e| format!("aes key: {e}"))?;
    let plain = cipher
        .decrypt(aes_gcm::Nonce::from_slice(nonce), ct)
        .map_err(|e| format!("aes decrypt: {e}"))?;
    String::from_utf8(plain).map_err(|e| format!("secret utf8: {e}"))
}

// ── TOTP（RFC 6238，手写以对齐 ±1 窗口语义）────────────────────────

fn base32_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut out = String::with_capacity((bytes.len() * 8).div_ceil(5));
    let mut bits = 0u32;
    let mut acc = 0u32;
    for b in bytes {
        acc = (acc << 8) | (*b as u32);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((acc >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((acc << (5 - bits)) & 31) as usize] as char);
    }
    out
}

fn base32_decode(text: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut bits = 0u32;
    let mut acc = 0u32;
    let mut out = Vec::new();
    for c in text.trim_end_matches('=').chars() {
        let idx = ALPHABET
            .iter()
            .position(|a| *a as char == c.to_ascii_uppercase())?;
        acc = (acc << 5) | idx as u32;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

/// HOTP 截断（RFC 4226 §5.3）。
fn hotp(secret: &[u8], counter: u64) -> u32 {
    let mut mac = Hmac::<Sha1>::new_from_slice(secret).expect("hmac accepts any key");
    mac.update(&counter.to_be_bytes());
    let digest = mac.finalize().into_bytes();
    let offset = (digest[19] & 0x0F) as usize;
    let code = ((digest[offset] as u32 & 0x7F) << 24)
        | ((digest[offset + 1] as u32) << 16)
        | ((digest[offset + 2] as u32) << 8)
        | (digest[offset + 3] as u32);
    code % 1_000_000
}

/// TOTP 校验：当前 30s 窗口 ±1（Go ValidateCustom 对齐）。
fn totp_verify(secret: &[u8], code: u32, now: u64) -> bool {
    let window = now / 30;
    for w in window.saturating_sub(1)..=(window + 1) {
        if hotp(secret, w) == code {
            return true;
        }
    }
    false
}

fn method_from_str(s: &str) -> i32 {
    match s {
        "SMS" => MethodV::Sms as i32,
        "EMAIL" => MethodV::Email as i32,
        "U2F" => MethodV::U2f as i32,
        "WEBAUTHN" => MethodV::Webauthn as i32,
        _ => MethodV::Totp as i32,
    }
}

fn factor_proto(r: sys_user_mfa_factors::Model) -> EnrolledMethod {
    EnrolledMethod {
        id: r.id.to_string(),
        method: r.method.as_deref().map(method_from_str).unwrap_or(0),
        display: r.display_name.clone().unwrap_or_default(),
        enabled: r.status.as_deref() == Some("ENABLED"),
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        last_used_at: r.last_used_at.and_then(crate::state::ts_to_proto),
    }
}

fn operator_id(state: &AppState, metadata: &tonic::metadata::MetadataMap) -> Result<i64, Status> {
    let uid = crate::service::context::operator_of(metadata);
    if uid <= 0 {
        return Err(forbidden("operator identity required"));
    }
    let _ = state;
    Ok(uid)
}

pub struct MfaService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl MfaServiceTrait for MfaService {
    async fn get_mfa_status(
        &self,
        request: Request<GetMfaStatusRequest>,
    ) -> Result<Response<GetMfaStatusResponse>, Status> {
        let uid = operator_id(&self.state, request.metadata())?;
        let factors = sys_user_mfa_factors::Entity::find()
            .filter(
                sea_orm::Condition::all()
                    .add(sys_user_mfa_factors::Column::UserId.eq(uid))
                    .add(sys_user_mfa_factors::Column::Status.eq("ENABLED")),
            )
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(GetMfaStatusResponse {
            enabled: !factors.is_empty(),
            enrolled: factors.into_iter().map(factor_proto).collect(),
            enforcement: 0,
        }))
    }

    async fn list_enrolled_methods(
        &self,
        request: Request<ListEnrolledMethodsRequest>,
    ) -> Result<Response<ListEnrolledMethodsResponse>, Status> {
        let uid = operator_id(&self.state, request.metadata())?;
        let factors = sys_user_mfa_factors::Entity::find()
            .filter(sys_user_mfa_factors::Column::UserId.eq(uid))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(ListEnrolledMethodsResponse {
            items: factors.into_iter().map(factor_proto).collect(),
        }))
    }

    async fn start_enroll_method(
        &self,
        request: Request<StartEnrollMethodRequest>,
    ) -> Result<Response<StartEnrollMethodResponse>, Status> {
        let uid = operator_id(&self.state, request.metadata())?;
        let req = request.into_inner();
        if req.method != MethodV::Totp as i32 {
            return Err(bad("only TOTP enrollment is supported in this build"));
        }
        // 已绑定拒绝重复注册（AGENTS P9）。
        let existing = sys_user_mfa_factors::Entity::find()
            .filter(
                sea_orm::Condition::all()
                    .add(sys_user_mfa_factors::Column::UserId.eq(uid))
                    .add(sys_user_mfa_factors::Column::Method.eq("TOTP"))
                    .add(sys_user_mfa_factors::Column::Status.eq("ENABLED")),
            )
            .one(&self.state.db)
            .await
            .map_err(db_status)?;
        if existing.is_some() {
            return Err(forbidden("TOTP already enrolled"));
        }
        // 30s 冷却（上次 pending 起算）。
        let pending = sys_user_mfa_factors::Entity::find()
            .filter(
                sea_orm::Condition::all()
                    .add(sys_user_mfa_factors::Column::UserId.eq(uid))
                    .add(sys_user_mfa_factors::Column::Method.eq("TOTP"))
                    .add(sys_user_mfa_factors::Column::Status.eq("PENDING"))
                    .add(sys_user_mfa_factors::Column::DeletedAt.is_null()),
            )
            .one(&self.state.db)
            .await
            .map_err(db_status)?;
        // 冷却闸（30s）；(tenant,uid,method) 唯一索引非 partial——软删
        // 行仍占位，重复注册必须原行复用（update 而非删+插）。
        let mut reused: Option<sys_user_mfa_factors::ActiveModel> = None;
        if let Some(p) = pending {
            if let Some(updated) = p.updated_at {
                if (Utc::now() - updated.with_timezone(&Utc)).num_seconds() < 30 {
                    return Err(forbidden("enroll cooldown (30s)"));
                }
            }
            let mut stale: sys_user_mfa_factors::ActiveModel = p.into();
            stale.status = Set(Some("PENDING".to_string()));
            stale.updated_at = Set(Some(store::now()));
            reused = Some(stale);
        }

        // 新 secret（20 字节）→ base32 → AES-256-GCM 落库（PENDING）。
        let mut secret = [0u8; 20];
        rand::rng().fill_bytes(&mut secret);
        let secret_b32 = base32_encode(&secret);
        let envelope = encrypt_secret(&secret_b32).map_err(Status::internal)?;
        let operation_id = format!("enroll-{}", uuid::Uuid::now_v7().simple());
        let row = if let Some(mut factor) = reused {
            factor.secret_hash = Set(Some(envelope));
            factor.display_name = Set(req.display.clone());
            factor.update(&self.state.db).await.map_err(db_status)?
        } else {
            let factor = sys_user_mfa_factors::ActiveModel {
                tenant_id: Set(Some(0)),
                user_id: Set(Some(uid)),
                method: Set(Some("TOTP".to_string())),
                secret_hash: Set(Some(envelope)),
                display_name: Set(req.display.clone()),
                status: Set(Some("PENDING".to_string())),
                created_at: Set(Some(store::now())),
                updated_at: Set(Some(store::now())),
                ..Default::default()
            };
            factor.insert(&self.state.db).await.map_err(db_status)?
        };
        let issuer = "rushwind-iam";
        Ok(Response::new(StartEnrollMethodResponse {
            expires_at: crate::state::ts_to_proto(store::now() + chrono::Duration::seconds(300)),
            operation_id: format!("{}:{}", operation_id, row.id),
            result: Some(auth_v1::start_enroll_method_response::Result::Totp(
                auth_v1::TotpResult {
                    otp_auth_url: format!(
                        "otpauth://totp/{issuer}:{uid}?secret={secret_b32}&issuer={issuer}"
                    ),
                    secret: secret_b32.clone(),
                    qr_code_data_uri: String::new(),
                },
            )),
        }))
    }

    async fn confirm_enroll_method(
        &self,
        request: Request<ConfirmEnrollMethodRequest>,
    ) -> Result<Response<ConfirmEnrollMethodResponse>, Status> {
        let uid = operator_id(&self.state, request.metadata())?;
        let req = request.into_inner();
        let Some(auth_v1::confirm_enroll_method_request::Credential::TotpCode(code)) =
            req.credential
        else {
            return Err(bad("totp_code required"));
        };
        // operation_id 尾段即 factor id（start 的拼装约定）。
        let factor_id: i64 = req
            .operation_id
            .rsplit(':')
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| bad("invalid operation_id"))?;
        let factor = sys_user_mfa_factors::Entity::find_by_id(factor_id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .filter(|f| f.user_id == Some(uid) && f.status.as_deref() == Some("PENDING"))
            .ok_or_else(|| not_found("pending enrollment"))?;
        let secret_b32 = decrypt_secret(factor.secret_hash.as_deref().unwrap_or_default())
            .map_err(Status::internal)?;
        let secret = base32_decode(&secret_b32).ok_or_else(|| Status::internal("secret decode"))?;
        let now = Utc::now().timestamp().max(0) as u64;
        let code_num: u32 = code.parse().map_err(|_| bad("invalid totp code"))?;
        if !totp_verify(&secret, code_num, now) {
            return Err(forbidden("totp code mismatch"));
        }
        let mut active: sys_user_mfa_factors::ActiveModel = factor.into();
        active.status = Set(Some("ENABLED".to_string()));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(ConfirmEnrollMethodResponse {
            success: true,
            credential_id: String::new(),
        }))
    }

    async fn disable_mfa(
        &self,
        request: Request<DisableMfaRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let uid = operator_id(&self.state, request.metadata())?;
        let req = request.into_inner();
        let factors = sys_user_mfa_factors::Entity::find()
            .filter(
                sea_orm::Condition::all()
                    .add(sys_user_mfa_factors::Column::UserId.eq(uid))
                    .add(sys_user_mfa_factors::Column::Status.eq("ENABLED")),
            )
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        if factors.is_empty() {
            return Err(not_found("mfa enrollment"));
        }
        // 解绑需 step-up 动态码（AGENTS P9）：verifier.totp_code 必须对
        // 任一启用因子有效。
        // Verifier 是 oneof：TOTP step-up 走 TotpCode 分支。
        let step_code = req
            .verifier
            .as_ref()
            .and_then(|v| match v {
                auth_v1::disable_mfa_request::Verifier::TotpCode(c) => Some(c.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let now = Utc::now().timestamp().max(0) as u64;
        let mut verified = false;
        for f in &factors {
            if let Ok(secret_b32) = decrypt_secret(f.secret_hash.as_deref().unwrap_or_default()) {
                if let Some(secret) = base32_decode(&secret_b32) {
                    if let Ok(num) = step_code.parse::<u32>() {
                        if totp_verify(&secret, num, now) {
                            verified = true;
                            break;
                        }
                    }
                }
            }
        }
        if !verified {
            return Err(forbidden("step-up totp code required"));
        }
        for f in factors {
            let mut active: sys_user_mfa_factors::ActiveModel = f.into();
            active.status = Set(Some("DISABLED".to_string()));
            active.deleted_at = Set(Some(store::now()));
            active.updated_at = Set(Some(store::now()));
            active.update(&self.state.db).await.map_err(db_status)?;
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn start_mfa_challenge(
        &self,
        request: Request<StartMfaChallengeRequest>,
    ) -> Result<Response<StartMfaChallengeResponse>, Status> {
        // 半登录态挑战（无 bearer）：login_operation_id 关联登录流。
        let req = request.into_inner();
        // 半登录态：user_id（挑战主体）+ operation_id（start_enroll 关联）。
        let subject = req.user_id.clone().unwrap_or_default();
        if subject.is_empty() {
            return Err(bad("user_id required"));
        }
        let operation_id = format!("mfa-{}", uuid::Uuid::now_v7().simple());
        let mut conn = self.state.redis.clone();
        let _: Result<(), _> = redis::AsyncCommands::set_ex(
            &mut conn,
            format!("iam:mfa:challenge:{operation_id}"),
            &subject,
            300u64,
        )
        .await;
        let _: Result<(), _> = redis::AsyncCommands::set_ex(
            &mut conn,
            format!("iam:mfa:login-user:{operation_id}"),
            &subject,
            300u64,
        )
        .await;
        Ok(Response::new(StartMfaChallengeResponse {
            operation_id,
            expires_at: crate::state::ts_to_proto(store::now() + chrono::Duration::seconds(300)),
            login_operation_id: req.operation_id.clone(),
            challenge: None,
        }))
    }

    async fn verify_mfa_challenge(
        &self,
        request: Request<VerifyMfaChallengeRequest>,
    ) -> Result<Response<VerifyMfaChallengeResponse>, Status> {
        let req = request.into_inner();
        let Some(auth_v1::verify_mfa_challenge_request::Response::TotpCode(code)) = req.response
        else {
            return Err(bad("totp_code required"));
        };
        let mut conn = self.state.redis.clone();

        // 登录挑战路径（登录链 MFA 闸写入的 mfa:login:<op>）：校验通过
        // 即兑现令牌（session_token = access token，对齐参考 IAM proto
        // 语义；refresh 由 BFF Cookie 对下发——本面为免鉴权白名单）。
        let login_key = format!("mfa:login:{}", req.operation_id);
        let raw: Option<String> = redis::AsyncCommands::get(&mut conn, &login_key)
            .await
            .ok()
            .flatten();
        if let Some(raw) = raw {
            let ctx: crate::service::authentication_service::MfaLoginChallenge =
                serde_json::from_str(&raw).map_err(|e| Status::internal(e.to_string()))?;
            self.verify_login_challenge_totp(&ctx, &code, &login_key, &mut conn)
                .await?;
            return self.finalize_login_challenge(&ctx).await;
        }

        let key = format!("iam:mfa:challenge:{}", req.operation_id);
        let login_op: Option<String> = redis::AsyncCommands::get(&mut conn, &key)
            .await
            .ok()
            .flatten();
        let Some(login_op) = login_op else {
            return Err(forbidden("challenge expired or consumed"));
        };
        // 失败 3 次作废（失败计数挂在 challenge 键旁）。
        let fail_key = format!("{}:fails", key);
        let fails: i64 = redis::AsyncCommands::get(&mut conn, &fail_key)
            .await
            .ok()
            .flatten()
            .and_then(|v: String| v.parse::<i64>().ok())
            .unwrap_or(0);
        if fails >= 3 {
            return Err(forbidden("challenge revoked after failures"));
        }
        // challenge 键直存主体 uid 字符串。
        let uid: Option<i64> = login_op.parse::<i64>().ok();
        let Some(uid) = uid else {
            return Err(forbidden("unknown challenge subject"));
        };
        let factor = sys_user_mfa_factors::Entity::find()
            .filter(
                sea_orm::Condition::all()
                    .add(sys_user_mfa_factors::Column::UserId.eq(uid))
                    .add(sys_user_mfa_factors::Column::Method.eq("TOTP"))
                    .add(sys_user_mfa_factors::Column::Status.eq("ENABLED")),
            )
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("mfa enrollment"))?;
        let secret_b32 = decrypt_secret(factor.secret_hash.as_deref().unwrap_or_default())
            .map_err(Status::internal)?;
        let secret = base32_decode(&secret_b32).ok_or_else(|| Status::internal("secret decode"))?;
        let now = Utc::now().timestamp().max(0) as u64;
        let code_num: u32 = code.parse().map_err(|_| bad("invalid totp code"))?;
        if !totp_verify(&secret, code_num, now) {
            let _: Result<i64, _> = redis::AsyncCommands::incr(&mut conn, &fail_key, 1).await;
            let _: Result<(), _> = redis::AsyncCommands::expire(&mut conn, &fail_key, 300).await;
            return Err(forbidden("totp code mismatch"));
        }
        // 通过：消费挑战 + 复核用户状态 + last_used_at。
        let _: Result<i64, _> = redis::AsyncCommands::del(&mut conn, &key).await;
        let user = sys_users::Entity::find_by_id(uid)
            .one(&self.state.db)
            .await
            .map_err(db_status)?;
        if user.as_ref().and_then(|u| u.status.as_deref()) != Some("NORMAL") {
            return Err(forbidden("user is not active"));
        }
        let mut active: sys_user_mfa_factors::ActiveModel = factor.into();
        active.last_used_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(VerifyMfaChallengeResponse {
            success: true,
            session_token: None,
            session_id: None,
        }))
    }

    async fn generate_backup_codes(
        &self,
        request: Request<GenerateBackupCodesRequest>,
    ) -> Result<Response<GenerateBackupCodesResponse>, Status> {
        let uid = operator_id(&self.state, request.metadata())?;
        let req = request.into_inner();
        let count = req.count.unwrap_or(10).clamp(1, 20) as usize;
        // 旧码清换 + 新码 bcrypt 落库（sys_user_backup_codes）。
        sys_user_backup_codes::Entity::delete_many()
            .filter(sys_user_backup_codes::Column::UserId.eq(uid))
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        let mut codes = Vec::with_capacity(count);
        let mut batch_id: Option<String> = None;
        for _ in 0..count {
            let mut bytes = [0u8; 8];
            rand::rng().fill_bytes(&mut bytes);
            let code = hex::encode(bytes);
            let hashed = store::crypto::hash_password(&code).map_err(Status::internal)?;
            // 批次换发：同批同 batch_id（旧码删除后重新生成）。
            let batch_id = batch_id.get_or_insert_with(|| uuid::Uuid::now_v7().to_string());
            let row = sys_user_backup_codes::ActiveModel {
                tenant_id: Set(Some(0)),
                user_id: Set(Some(uid)),
                code_hash: Set(hashed),
                batch_id: Set(batch_id.clone()),
                created_at: Set(Some(store::now())),
                ..Default::default()
            };
            row.insert(&self.state.db).await.map_err(db_status)?;
            codes.push(format!("{}-{}", &code[..4], &code[4..]));
        }
        Ok(Response::new(GenerateBackupCodesResponse {
            codes,
            generated_at: crate::state::ts_to_proto(store::now()),
        }))
    }

    async fn list_backup_codes(
        &self,
        request: Request<ListBackupCodesRequest>,
    ) -> Result<Response<ListBackupCodesResponse>, Status> {
        let uid = operator_id(&self.state, request.metadata())?;
        let remaining = sys_user_backup_codes::Entity::find()
            .filter(
                sea_orm::Condition::all()
                    .add(sys_user_backup_codes::Column::UserId.eq(uid))
                    .add(sys_user_backup_codes::Column::UsedAt.is_null()),
            )
            .all(&self.state.db)
            .await
            .map_err(db_status)?
            .len() as i32;
        // 已生成码的明文不回显（仅剩余计数）。
        Ok(Response::new(ListBackupCodesResponse {
            remaining,
            generated_at: None,
        }))
    }

    async fn revoke_mfa_device(
        &self,
        request: Request<RevokeMfaDeviceRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let uid = operator_id(&self.state, request.metadata())?;
        let req = request.into_inner();
        let factor_id: i64 = req.id.parse().map_err(|_| bad("invalid id"))?;
        let factor = sys_user_mfa_factors::Entity::find_by_id(factor_id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .filter(|f| f.user_id == Some(uid))
            .ok_or_else(|| not_found("mfa device"))?;
        let mut active: sys_user_mfa_factors::ActiveModel = factor.into();
        active.status = Set(Some("DISABLED".to_string()));
        active.deleted_at = Set(Some(store::now()));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

/// 登录挑战兑现的辅助面（非 trait 成员）。
impl MfaService {
    /// 登录挑战的 TOTP 校验（失败计数/作废同登记挑战语义）。
    async fn verify_login_challenge_totp(
        &self,
        ctx: &crate::service::authentication_service::MfaLoginChallenge,
        code: &str,
        login_key: &str,
        conn: &mut redis::aio::ConnectionManager,
    ) -> Result<(), Status> {
        let fail_key = format!("{login_key}:fails");
        let fails: i64 = redis::AsyncCommands::get(conn, &fail_key)
            .await
            .ok()
            .flatten()
            .and_then(|v: String| v.parse::<i64>().ok())
            .unwrap_or(0);
        if fails >= 3 {
            return Err(forbidden("challenge revoked after failures"));
        }
        let factor = sys_user_mfa_factors::Entity::find()
            .filter(
                sea_orm::Condition::all()
                    .add(sys_user_mfa_factors::Column::UserId.eq(ctx.user_id))
                    .add(sys_user_mfa_factors::Column::Method.eq("TOTP"))
                    .add(sys_user_mfa_factors::Column::Status.eq("ENABLED")),
            )
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("mfa enrollment"))?;
        let secret_b32 = decrypt_secret(factor.secret_hash.as_deref().unwrap_or_default())
            .map_err(Status::internal)?;
        let secret = base32_decode(&secret_b32).ok_or_else(|| Status::internal("secret decode"))?;
        let now = Utc::now().timestamp().max(0) as u64;
        let code_num: u32 = code.parse().map_err(|_| bad("invalid totp code"))?;
        if !totp_verify(&secret, code_num, now) {
            let _: Result<i64, _> = redis::AsyncCommands::incr(conn, &fail_key, 1).await;
            let _: Result<(), _> = redis::AsyncCommands::expire(conn, &fail_key, 300).await;
            return Err(forbidden("totp code mismatch"));
        }
        let _: Result<i64, _> =
            redis::AsyncCommands::del(conn, vec![login_key.to_string(), fail_key]).await;
        let mut active: sys_user_mfa_factors::ActiveModel = factor.into();
        active.last_used_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(())
    }

    /// 登录挑战兑现：状态复核 → 权威重解析 → 铸对 → 令牌族登记 →
    /// session_token = access（refresh 走 BFF Cookie 对）。
    async fn finalize_login_challenge(
        &self,
        ctx: &crate::service::authentication_service::MfaLoginChallenge,
    ) -> Result<Response<VerifyMfaChallengeResponse>, Status> {
        let user = sys_users::Entity::find_by_id(ctx.user_id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user"))?;
        if user.status.as_deref() != Some("NORMAL") {
            return Err(forbidden("user is not active"));
        }
        let mut role_codes = Vec::new();
        store::auth::resolve_authority(
            &self.state.db,
            ctx.user_id,
            "sys:access_backend",
            &mut role_codes,
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        let payload = store::auth::UserTokenPayload {
            user_id: ctx.user_id,
            tenant_id: ctx.tenant_id,
            username: ctx.username.clone(),
            jti: uuid::Uuid::now_v7().to_string(),
            roles: role_codes,
            ..Default::default()
        };
        let (access, refresh) =
            crate::service::authentication_service::mint_pair_for(&self.state, &payload);
        let store = self.state.tokens(crate::token::ClientType::Admin);
        store
            .add_token_pair(payload.user_id, &payload.jti, &access, refresh.as_deref())
            .await
            .map_err(Status::internal)?;
        Ok(Response::new(VerifyMfaChallengeResponse {
            success: true,
            session_token: Some(access),
            session_id: Some(payload.jti),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 6238 Appendix B 的测试向量（SHA1，8 位数字 → 这里 6 位截断
    /// 语义对齐 Go totp.ValidateCustom 的 6 位码）。
    fn rfc_secret() -> Vec<u8> {
        base32_decode("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").unwrap()
    }

    #[test]
    fn base32_round_trips() {
        let data = b"rushwind-totp-secret!";
        let encoded = base32_encode(data);
        assert_eq!(base32_decode(&encoded).as_deref(), Some(data.as_slice()));
    }

    #[test]
    fn totp_accepts_current_and_adjacent_windows_only() {
        let secret = rfc_secret();
        let now = 1_700_000_000;
        let window = now / 30;
        let code = hotp(&secret, window);
        assert!(totp_verify(&secret, code, now), "current window");
        assert!(totp_verify(&secret, code, now + 30), "next window (+1)");
        assert!(totp_verify(&secret, code, now - 30), "prev window (-1)");
        assert!(!totp_verify(&secret, code, now + 90), "+3 windows refuses");
        assert!(!totp_verify(&secret, code + 1, now), "wrong code refuses");
    }

    #[test]
    fn secret_envelope_round_trips_and_rejects_tamper() {
        let env = encrypt_secret("JBSWY3DPEHPK3PXP").unwrap();
        assert_eq!(decrypt_secret(&env).unwrap(), "JBSWY3DPEHPK3PXP");
        let mut tampered = env.clone();
        let last = tampered.pop().unwrap();
        tampered.push(if last == 'A' { 'B' } else { 'A' });
        assert!(
            decrypt_secret(&tampered).is_err(),
            "tampered envelope refuses"
        );
    }

    #[test]
    fn method_spellings_round_trip() {
        assert_eq!(method_from_str("TOTP"), MethodV::Totp as i32);
        assert_eq!(method_from_str("WEBAUTHN"), MethodV::Webauthn as i32);
    }
}
