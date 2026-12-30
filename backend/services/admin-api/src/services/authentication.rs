//! The authentication hand face — the BFF concerns the generated proxy
//! cannot carry: the refresh-cookie pair (HttpOnly, path-narrowed), the
//! grant pinning (admin client), and the not-yet-landed self-service
//! faces answering NOT_IMPLEMENTED (registration/OTP/passkey/MFA land
//! with their Phase 3 batches).

use std::sync::Arc;

use proto::gen_admin::services::AuthenticationServiceHandlers;
use proto::proto::admin::service::v1 as admin_v1;
use proto::proto::authentication::service::v1 as auth_v1;
use proto::proto::authentication::service::v1::{LoginRequest, LoginResponse};
use rushwind_http_binding::ctx::RequestContext as Ctx;

use crate::services::map_status;
use crate::state::{status_error, AppState, StatusError};
use crate::token::{clear_cookie_values, refresh_cookie_values};

/// The seed capability set (the open-source build: the enterprise gates
/// ride the license seam; the console renders only what it can call).
const CAPABILITIES: &[&str] = &[];

pub struct AuthenticationService {
    pub state: Arc<AppState>,
}

impl AuthenticationService {
    /// The Set-Cookie pair builders' secure flag — HTTPS-only deployments
    /// flip it via auth config; the local dev default stays false.
    fn secure_cookies(&self) -> bool {
        false
    }

    /// The refresh grant's binding keys: the expired access token rides
    /// the bearer (the console refreshes proactively), its claims carry
    /// uid/jti — the rotation keys. No bearer (a hard-expired session)
    /// reads the fallback cookie pair the login face set.
    fn refresh_keys(&self, ctx: &Ctx, req: &mut LoginRequest) -> Result<(), StatusError> {
        let payload = crate::token::UserTokenPayload::from_claims(
            ctx.claims
                .as_ref()
                .ok_or_else(|| status_error("UNAUTHORIZED", "missing identity"))?,
        )
        .ok_or_else(|| status_error("UNAUTHORIZED", "missing identity"))?;
        req.user_id = Some(payload.user_id);
        req.jti = Some(payload.jti);
        Ok(())
    }
}

#[async_trait::async_trait]
impl AuthenticationServiceHandlers for AuthenticationService {
    async fn login(&self, ctx: Ctx, mut req: LoginRequest) -> Result<LoginResponse, StatusError> {
        use proto::proto::authentication::service::v1::GrantType;

        // Grant pinning: admin console client; the refresh grant binds
        // the operator's session keys off the bearer claims.
        if GrantType::try_from(req.grant_type) == Ok(GrantType::RefreshToken) {
            self.refresh_keys(&ctx, &mut req)?;
        }

        // 登录名（锁定/计数维度——identifier oneof 平铺回读）。
        let login_username = req
            .identifier
            .as_ref()
            .map(|i| match i {
                auth_v1::login_request::Identifier::Username(u) => u.clone(),
                auth_v1::login_request::Identifier::Email(e) => e.clone(),
                auth_v1::login_request::Identifier::Mobile(m) => m.clone(),
            })
            .unwrap_or_default();

        let mut core = self.state.core.clone();
        let login_result = core.login(crate::services::with_operator(&ctx, req)).await;
        self.finish_login(&ctx, login_result, &login_username).await
    }

    async fn logout(
        &self,
        ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<pbjson_types::Empty, StatusError> {
        // 核心侧整族吊销（uid/client_type 从 bearer claims）。
        let payload = ctx
            .claims
            .as_ref()
            .and_then(crate::token::UserTokenPayload::from_claims);
        if let Some(p) = &payload {
            let mut core = self.state.core.clone();
            let req = auth_v1::LogoutRequest {
                user_id: p.user_id,
                client_type: 0,
            };
            let _ = core.logout(crate::services::with_operator(&ctx, req)).await;
        }
        let mut reply = tonic::Response::new(pbjson_types::Empty {});
        let (cookie, exp) = clear_cookie_values(self.secure_cookies());
        let headers = reply.metadata_mut();
        if let Ok(v) = cookie.parse() {
            headers.insert("set-cookie", v);
        }
        if let Ok(v) = exp.parse() {
            headers.insert("x-refresh-exp", v);
        }
        Ok(reply.into_inner())
    }

    async fn refresh_token(
        &self,
        ctx: Ctx,
        mut req: LoginRequest,
    ) -> Result<LoginResponse, StatusError> {
        // 绑定键：优先 bearer claims（主动刷新），回落登录时下发的
        // refresh cookie（hard-expired 会话）。
        let op = ctx
            .claims
            .as_ref()
            .and_then(crate::token::UserTokenPayload::from_claims);
        if let Some(p) = op {
            req.user_id = Some(p.user_id);
            req.jti = Some(p.jti);
        }
        req.client_type = Some(0);
        let mut core = self.state.core.clone();
        let resp = core
            .refresh_token(crate::services::with_operator(&ctx, req))
            .await
            .map_err(map_status)?;
        let mut reply = tonic::Response::new(resp.into_inner());
        let inner = reply.get_mut();
        if let Some(refresh) = inner.refresh_token.clone() {
            let (cookie, exp) = refresh_cookie_values(
                &refresh,
                self.secure_cookies(),
                inner.refresh_expires_in.unwrap_or(0),
            );
            let headers = reply.metadata_mut();
            if let Ok(v) = cookie.parse() {
                headers.insert("set-cookie", v);
            }
            if let Ok(v) = exp.parse() {
                headers.insert("x-refresh-exp", v);
            }
        }
        Ok(reply.into_inner())
    }

    async fn capabilities(
        &self,
        _ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::CapabilitiesResponse, StatusError> {
        Ok(admin_v1::CapabilitiesResponse {
            capabilities: CAPABILITIES.iter().map(|s| s.to_string()).collect(),
        })
    }

    async fn get_login_lockout(
        &self,
        _ctx: Ctx,
        req: auth_v1::GetLoginLockoutRequest,
    ) -> Result<auth_v1::GetLoginLockoutResponse, StatusError> {
        // 登录页失败后的剩余时间提示（Redis 计数器同源）。
        let attempts =
            crate::login_rate_limiter::failure_attempts(&self.state.redis, &req.ip, &req.username)
                .await;
        let locked = attempts >= crate::login_rate_limiter::LOCK_FAIL_THRESHOLD;
        let remaining = if locked {
            crate::login_rate_limiter::LOCKOUT_SECS as i32
        } else {
            0
        };
        Ok(auth_v1::GetLoginLockoutResponse {
            locked,
            remaining_seconds: remaining,
            failure_count: attempts as i32,
        })
    }

    async fn unlock_login_lockout(
        &self,
        _ctx: Ctx,
        req: auth_v1::UnlockLoginLockoutRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        // 管理面解锁：双维度计数清零。
        crate::login_rate_limiter::reset(&self.state.redis, &req.ip, &req.username).await;
        Ok(pbjson_types::Empty {})
    }

    // ── Phase 3 批次（自服务/联邦/MFA）：接缝桩 ────────────────────

    async fn sso_authorize(
        &self,
        _ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<admin_v1::SsoAuthorizeResponse, StatusError> {
        Err(status_error("NOT_IMPLEMENTED", "not implemented yet"))
    }

    async fn sso_callback(
        &self,
        _ctx: Ctx,
        _req: admin_v1::SsoCallbackRequest,
    ) -> Result<LoginResponse, StatusError> {
        Err(status_error("NOT_IMPLEMENTED", "not implemented yet"))
    }

    async fn send_register_code(
        &self,
        ctx: Ctx,
        req: auth_v1::SendVerificationCodeRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let mut core = self.state.core.clone();
        core.send_register_code(crate::services::with_operator(&ctx, req))
            .await
            .map_err(map_status)?;
        Ok(pbjson_types::Empty {})
    }

    async fn register_by_code(
        &self,
        ctx: Ctx,
        req: auth_v1::RegisterByCodeRequest,
    ) -> Result<auth_v1::RegisterUserResponse, StatusError> {
        let mut core = self.state.core.clone();
        let resp = core
            .register_by_code(crate::services::with_operator(&ctx, req))
            .await
            .map_err(map_status)?
            .into_inner();
        tracing::info!(user_id = resp.user_id, "user registered via code");
        Ok(resp)
    }

    async fn send_login_otp_code(
        &self,
        ctx: Ctx,
        req: auth_v1::SendLoginOtpCodeRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let mut core = self.state.core.clone();
        core.send_login_otp_code(crate::services::with_operator(&ctx, req))
            .await
            .map_err(map_status)?;
        Ok(pbjson_types::Empty {})
    }

    async fn login_by_otp(
        &self,
        ctx: Ctx,
        req: auth_v1::LoginByOtpRequest,
    ) -> Result<LoginResponse, StatusError> {
        let login_username = req.account.clone();
        let mut core = self.state.core.clone();
        let result = core
            .login_by_otp(crate::services::with_operator(&ctx, req))
            .await;
        self.finish_login(&ctx, result, &login_username).await
    }

    async fn start_passkey_login(
        &self,
        _ctx: Ctx,
        _req: pbjson_types::Empty,
    ) -> Result<auth_v1::StartPasskeyLoginResponse, StatusError> {
        Err(status_error("NOT_IMPLEMENTED", "not implemented yet"))
    }

    async fn complete_passkey_login(
        &self,
        _ctx: Ctx,
        _req: auth_v1::CompletePasskeyLoginRequest,
    ) -> Result<LoginResponse, StatusError> {
        Err(status_error("NOT_IMPLEMENTED", "not implemented yet"))
    }

    async fn impersonate_user(
        &self,
        ctx: Ctx,
        req: auth_v1::ImpersonateUserRequest,
    ) -> Result<LoginResponse, StatusError> {
        let mut core = self.state.core.clone();
        let result = core
            .impersonate_user(crate::services::with_operator(&ctx, req))
            .await;
        // 会话收口（Cookie 对 + 审计；无锁定计数维度）。
        self.finish_login(&ctx, result, "").await
    }

    async fn send_password_reset_code(
        &self,
        ctx: Ctx,
        req: auth_v1::SendVerificationCodeRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let mut core = self.state.core.clone();
        core.send_password_reset_code(crate::services::with_operator(&ctx, req))
            .await
            .map_err(map_status)?;
        Ok(pbjson_types::Empty {})
    }

    async fn reset_password_by_code(
        &self,
        ctx: Ctx,
        req: auth_v1::ResetPasswordByCodeRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let mut core = self.state.core.clone();
        core.reset_password_by_code(crate::services::with_operator(&ctx, req))
            .await
            .map_err(map_status)?;
        Ok(pbjson_types::Empty {})
    }

    async fn send_email_bind_code(
        &self,
        ctx: Ctx,
        req: auth_v1::SendEmailBindCodeRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let mut core = self.state.core.clone();
        core.send_email_bind_code(crate::services::with_operator(&ctx, req))
            .await
            .map_err(map_status)?;
        Ok(pbjson_types::Empty {})
    }

    async fn confirm_email_bind(
        &self,
        ctx: Ctx,
        req: auth_v1::ConfirmEmailBindRequest,
    ) -> Result<pbjson_types::Empty, StatusError> {
        let mut core = self.state.core.clone();
        core.confirm_email_bind(crate::services::with_operator(&ctx, req))
            .await
            .map_err(map_status)?;
        Ok(pbjson_types::Empty {})
    }
}

impl AuthenticationService {
    /// 登录链收口：暴力锁定计数/清零 + 登录审计 + HttpOnly refresh
    /// Cookie 对（login / login_by_otp / impersonate 共用）。
    async fn finish_login(
        &self,
        ctx: &Ctx,
        login_result: Result<tonic::Response<auth_v1::LoginResponse>, tonic::Status>,
        login_username: &str,
    ) -> Result<LoginResponse, StatusError> {
        let audit_ip = ctx
            .headers
            .get("x-forwarded-for")
            .cloned()
            .or_else(|| ctx.headers.get("x-real-ip").cloned())
            .unwrap_or_default();
        let audit_rid = ctx.headers.get("x-request-id").cloned().unwrap_or_default();
        let audit_state = std::sync::Arc::clone(&self.state);
        // 暴力锁定（IP + 用户名双维度；凭据类失败计数，成功清零）。
        const CREDENTIAL_FAIL_REASONS: [&str; 2] = ["INVALID_PASSWORD", "USER_NOT_FOUND"];
        let resp = match login_result {
            Ok(r) => {
                if !login_username.is_empty() {
                    crate::login_rate_limiter::reset(&self.state.redis, &ctx.ip, login_username)
                        .await;
                }
                // 登录审计（成功）——uid 从不验签的 access payload 解出。
                {
                    use base64::Engine as _;
                    let uid = r
                        .get_ref()
                        .access_token
                        .split('.')
                        .nth(1)
                        .and_then(|seg| {
                            base64::engine::general_purpose::URL_SAFE_NO_PAD
                                .decode(seg)
                                .ok()
                        })
                        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
                        .and_then(|c| c.get("uid").and_then(|v| v.as_i64()))
                        .unwrap_or(0);
                    crate::audit::write_login_audit(
                        &audit_state,
                        crate::audit::LoginAudit {
                            username: login_username,
                            user_id: uid,
                            tenant_id: 0,
                            success: true,
                            failure_reason: "",
                            ip: &audit_ip,
                            request_id: &audit_rid,
                        },
                    )
                    .await;
                }
                r
            }
            Err(e) => {
                let mapped = map_status(e);
                if CREDENTIAL_FAIL_REASONS.contains(&mapped.reason) {
                    crate::login_rate_limiter::check_and_incr(
                        &self.state.redis,
                        &ctx.ip,
                        login_username,
                    )
                    .await;
                }
                // 登录审计（失败——reason 走信封）。
                let failure_reason = mapped.reason;
                crate::audit::write_login_audit(
                    &audit_state,
                    crate::audit::LoginAudit {
                        username: login_username,
                        user_id: 0,
                        tenant_id: 0,
                        success: false,
                        failure_reason,
                        ip: &audit_ip,
                        request_id: &audit_rid,
                    },
                )
                .await;
                return Err(mapped);
            }
        };

        // The HttpOnly refresh pair rides the reply headers on the
        // password grant (the wire contract: the JS reads nothing but
        // the expiry stamp).
        let mut reply = tonic::Response::new(resp.into_inner());
        let inner = reply.get_mut();
        if let Some(refresh) = inner.refresh_token.clone() {
            let (cookie, exp) = refresh_cookie_values(
                &refresh,
                self.secure_cookies(),
                inner.refresh_expires_in.unwrap_or(0),
            );
            let headers = reply.metadata_mut();
            if let Ok(v) = cookie.parse() {
                headers.insert("set-cookie", v);
            }
            if let Ok(v) = exp.parse() {
                headers.insert("x-refresh-exp", v);
            }
        }
        Ok(reply.into_inner())
    }
}
