/// The auth-free operations: the admin BFF's whitelist registration,
/// pinned 1:1 as (service full name, proto method name) pairs — the
/// verbatim `rpc.AddWhiteList(...)` list of the reference's
/// `rest_server.go` (the SCIM 2.0 directory entries are absent: the
/// SCIM server face is an unported extension seam this phase).
///
/// `AuthenticationService.RefreshToken` is deliberately NOT free: the
/// reference gates it behind a still-valid access token (the console
/// refreshes proactively before expiry); mirroring the reference here
/// keeps that behavior.
///
/// Consumed by the build script's generator config (the public/gated
/// mount split) and re-exported for the corpus guard test.
pub const AUTH_FREE: &[(&str, &str)] = &[
    // ── admin BFF（app/admin/service rest_server.go AddWhiteList）──
    ("admin.service.v1.AuthenticationService", "Login"),
    // MFA 二段式：挑战下发与校验发生在半登录态（调用方仅持一次性挑战凭据）。
    ("admin.service.v1.MfaService", "StartMFAChallenge"),
    ("admin.service.v1.MfaService", "VerifyMFAChallenge"),
    // 企业能力清单与锁定状态查询：登录页渲染的前置步骤。
    ("admin.service.v1.AuthenticationService", "Capabilities"),
    (
        "admin.service.v1.AuthenticationService",
        "GetLoginLockout",
    ),
    // 外部 SSO 入口（公开；可用性由校验器装配决定）。
    ("admin.service.v1.AuthenticationService", "SsoAuthorize"),
    ("admin.service.v1.AuthenticationService", "SsoCallback"),
    // 自助注册与找回密码（公开：登录页/注册页调用）。
    (
        "admin.service.v1.AuthenticationService",
        "SendRegisterCode",
    ),
    ("admin.service.v1.AuthenticationService", "RegisterByCode"),
    // OTP 登录（公开：登录页验证码方式）。
    (
        "admin.service.v1.AuthenticationService",
        "SendLoginOtpCode",
    ),
    ("admin.service.v1.AuthenticationService", "LoginByOtp"),
    // Passkey 优先登录（公开；本期为接缝桩）。
    (
        "admin.service.v1.AuthenticationService",
        "StartPasskeyLogin",
    ),
    (
        "admin.service.v1.AuthenticationService",
        "CompletePasskeyLogin",
    ),
    ("admin.service.v1.AuthenticationService", "SendPasswordResetCode"),
    (
        "admin.service.v1.AuthenticationService",
        "ResetPasswordByCode",
    ),
    // 身份联邦：登录页列身份源与发起跳转（公开；本期为接缝桩）。
    ("admin.service.v1.FederationService", "ListEnabledProviders"),
    ("admin.service.v1.FederationService", "Authorize"),
    ("admin.service.v1.FederationService", "Callback"),
    ("admin.service.v1.FederationService", "CallbackGet"),
    // 成员邀请：邀请落地页与接受邀请（公开，受邀人未登录）。
    ("admin.service.v1.InvitationService", "GetInvitation"),
    ("admin.service.v1.InvitationService", "AcceptInvitation"),
    // 登录页品牌（公开，登录前拉取白标主题）。
    ("admin.service.v1.TenantService", "GetBranding"),
];
