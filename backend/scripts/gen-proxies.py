#!/usr/bin/env python3
# gen-proxies.py — 从生成的 BFF trait（OUT_DIR 的 *_gen.rs services 模块）产出
# 瘦 BFF 代理实现：每个 trait 方法 → 同名领域 gRPC 客户端调用。
#
# 契约保证：BFF trait 方法与领域 gRPC 服务方法同名同型（BFF proto 直接引用
# 领域消息），转发是零映射 pass-through。
#
# 跳过（手工实现或保持桩）：
#   AuthenticationService  — 验证码/cookie 等 BFF 关注点（手写）
#   AdminPortalService    — BFF 聚合面，无领域对应（手写）
#   FileTransferService   — multipart 流式传输（手写/桩）
#
# 用法：
#   python3 scripts/gen-proxies.py <admin_gen.rs> admin > services/admin-api/src/services/proxies.rs
#   python3 scripts/gen-proxies.py <app_gen.rs>   app  > services/app-api/src/services/proxies.rs
import re
import sys

# BFF 服务名 → 领域包（与 api/protos 的领域服务声明一致）
PACKAGE = {
    "Api": "resource",
    "Application": "application",
    "Mfa": "authentication",
    "RecycleBin": "monitor",

    "Session": "admin",
    "Task": "task",
    "ApiToken": "authentication",
    "LoginPolicy": "authentication",
    "InternalMessage": "internal_message",
    "NotificationChannel": "notification_channel",
    "NotificationRule": "notification",
    "NotificationTemplate": "notification",
    "NotificationPreference": "notification",
    "Notification": "notification",
    "InternalMessageCategory": "internal_message",
    "InternalMessageRecipient": "internal_message",


    "Menu": "resource",
    "Language": "dict",
    "DictEntry": "dict",
    "DictType": "dict",
    "User": "identity",
    "OrgUnit": "identity",
    "Position": "identity",
    "Tenant": "identity",
    "Role": "permission",
    "Permission": "permission",
    "PermissionGroup": "permission",
    "PermissionPolicy": "permission",
    "DynamicGroup": "permission",
    "PrivilegeElevation": "permission",
    "RelationTuple": "permission",
    "PolicyEvaluationLog": "permission",
    "RiskEvent": "authentication",
    "TenantConfig": "identity",
    "UserProfile": "identity",
    "ScimToken": "identity",
    "Federation": "identity",
    "DirectorySync": "identity",
    "MonitorAlertRule": "monitor",
    "ApiAuditLog": "audit",
    "LoginAuditLog": "audit",
    "OperationAuditLog": "audit",
    "DataAccessAuditLog": "audit",
    "PermissionAuditLog": "audit",
}

# 领域 client 名与 BFF 服务名错位的覆写：(模块, 类型)。缺省按
# snake(service)_service_client + {service}ServiceClient 派生。
DOMAIN_CLIENT = {
    # i_risk_event 面是纯转发薄壳：域 RPC 挂在 AuthenticationService 上。
    "RiskEvent": ("authentication_service_client", "AuthenticationServiceClient"),
    # i_scim 的令牌/目标管理走域 ScimService（identity 包，异包搬运）。
    "ScimToken": ("scim_service_client", "ScimServiceClient"),
    "DirectorySync": ("directory_sync_service_client", "DirectorySyncServiceClient"),
    "MonitorAlertRule": ("monitor_alert_rule_service_client", "MonitorAlertRuleServiceClient"),
    # i_tenant_config 的 import/export 即域 TenantConfigService。
    "TenantConfig": ("tenant_config_service_client", "TenantConfigServiceClient"),
}
SNAKE_OVERRIDE = {}
RENAMED_METHODS = {
    ("NotificationChannel", "list_notification_channel"): "list",
    ("NotificationChannel", "get_notification_channel"): "get",
    ("NotificationChannel", "create_notification_channel"): "create",
    ("NotificationChannel", "update_notification_channel"): "update",
    ("NotificationChannel", "delete_notification_channel"): "delete",
    ("NotificationChannel", "send_test_email"): "send_test_email",
    ("NotificationChannel", "send_test"): "send_test",
    ("NotificationRule", "list_notification_rule"): "list",
    ("NotificationRule", "get_notification_rule"): "get",
    ("NotificationRule", "create_notification_rule"): "create",
    ("NotificationRule", "update_notification_rule"): "update",
    ("NotificationRule", "delete_notification_rule"): "delete",
    ("NotificationRule", "test_dispatch_notification"): "test_dispatch",
    ("NotificationTemplate", "list_notification_template"): "list_notification_template",
    ("NotificationTemplate", "get_notification_template"): "get_notification_template",
    ("NotificationTemplate", "create_notification_template"): "create_notification_template",
    ("NotificationTemplate", "update_notification_template"): "update_notification_template",
    ("NotificationTemplate", "delete_notification_template"): "delete_notification_template",
    ("NotificationTemplate", "render_notification_template"): "render_notification_template",
    ("NotificationPreference", "get_my_notification_preference"): "get_my_notification_preference",
    ("NotificationPreference", "update_my_notification_preference"): "update_my_notification_preference",
    ("NotificationPreference", "list_my_notification_categories"): "list_my_notification_categories",
    ("Notification", "send_direct"): "send_direct",
    ("Notification", "list_notification_delivery"): "list_delivery",
    ("Notification", "get_notification_delivery"): "get_delivery",
    ("Mfa", "get_m_f_a_status"): "get_mfa_status",
    ("Mfa", "disable_m_f_a"): "disable_mfa",
    ("Mfa", "revoke_m_f_a_device"): "revoke_mfa_device",
    # i_mfa 面方法名的 m_f_a 蛇形（gen-http 对 MFA 缩略词的切法）↔
    # tonic 域 client 的整词 mfa。verify_m_f_a_challenge 除外——响应
    # 形状错位（BFF LoginResponse ↔ 域 VerifyMFAChallengeResponse），
    # 走 behaviors 的逐字段映射（TokenType 钉 bearer，同上游 Go BFF）。
    ("MFA", "get_m_f_a_status"): "get_mfa_status",
    ("MFA", "disable_m_f_a"): "disable_mfa",
    ("MFA", "reset_user_m_f_a"): "reset_user_mfa",
    # i_online_session 面带 OnlineSession 后缀的方法名 ↔ 域短名。
    ("OnlineSession", "list_online_session"): "list",
    ("OnlineSession", "force_logout_session"): "force_logout",
    ("OnlineSession", "list_my_online_session"): "list_my",
    ("OnlineSession", "revoke_my_online_session"): "revoke_my",
    # i_risk_event 面：BFF list ↔ 域 AuthenticationService.ListRiskEvents。
    ("RiskEvent", "list"): "list_risk_events",
}

# 手工实现的面（不生成）
SKIP = {
    "Authentication",
    "AdminPortal",
    # BFF-only 面（无域 proto；Go 侧是 Redis/配置文件语义）——
    # hand_faces.rs 手写实现（invitation Redis 台账、hook 聚合、
    # password/risk 策略配置、periodic 任务开关）。
    "Hook",
    "Invitation",
    "PasswordPolicy",
    "RiskPolicy",
    "PeriodicTask",
}
# 面特定的额外跳过（BFF 方法集超出领域面）
SKIP_BY_FACE = {"app": set(), "admin": set()}

# BFF/领域签名错位的方法（非零映射转发）——生成桩，待手写适配：
#   ApiService.SyncApis：BFF Empty ↔ 领域 SyncApisRequest
STUB_METHODS = {
    ("Menu", "sync_menus"),
    ("Permission", "sync_permissions"),
    # MFA verify：BFF LoginResponse ↔ 域 VerifyMfaChallengeResponse（令牌
    # 签发归 authentication 手写面，随登录链批次接线）。
    ("Mfa", "verify_m_f_a_challenge"),
    # enroll start/confirm 的响应形状也在 BFF 面另有包装（LoginResponse）。
    ("Mfa", "start_m_f_a_challenge"),
    # 品牌读与改密：BFF 聚合/信封语义（领域面无对应 RPC）。
    ("Tenant", "get_branding"),
    ("User", "edit_user_password"),
}

# 行为模块（手写面）按 face 路由：admin → services/behaviors.rs，
# app → services/public.rs（每个面恒定携带一行 `behaviors:`，供 hand 形态委派）。

# 面特定的行为覆写——方法体改为调用手写模块，行为与生成代码解耦：
#   app 公开站点语义（参照 app/service 的服务层逐方法对位）：公开读
#   状态过滤、内容写禁用、Host 租户解析、游客评论策略、档案/改密钉扎。
#   admin 侧：文件元数据创建（服务端操作者盖章）、路由表同步（本二进制
#   路由语料）、walk-route 调试面、权限派生重建触发、改密/联系面、
#   管理员改密适配（BFF 路径参数 ↔ 领域 UpdateUserRequest）。
BEHAVIOR_METHODS = {
    "admin": {
        # 回收站：BFF list 收 PagingRequest ↔ 域收 ListRecycleBinRequest；
        # 语料在 behaviors 逐方法手写。
        ("RecycleBin", "list"): "recycle_list",
        ("Session", "list_my_sessions"): "list_my_sessions",
        ("Session", "revoke_my_session"): "revoke_my_session",
        ("Session", "revoke_other_sessions"): "revoke_other_sessions",
        ("Session", "list_all_sessions"): "list_all_sessions",
        ("Session", "revoke_any_session"): "revoke_any_session",
        ("Session", "list_user_sessions"): "list_user_sessions",
        ("Session", "revoke_user_sessions"): "revoke_user_sessions",
        ("Session", "list_my_trusted_devices"): "list_my_trusted_devices",
        ("Session", "revoke_my_trusted_device"): "revoke_my_trusted_device",
        ("Session", "revoke_all_my_trusted_devices"): "revoke_all_my_trusted_devices",
        ("Session", "list_user_trusted_devices"): "list_user_trusted_devices",
        ("Session", "revoke_user_trusted_devices"): "revoke_user_trusted_devices",
        ("Session", "list_my_consents"): "list_my_consents",
        ("Session", "revoke_my_consent"): "revoke_my_consent",
        ("RecycleBin", "restore"): "recycle_restore",
        ("RecycleBin", "purge"): "recycle_purge",
        # api sync：契约扫描语料聚合在本二进制（ROUTES 表）——
        # behaviors::sync_apis 推送收敛 + 策略热更。
        ("Api", "sync_apis"): "sync_apis",
        # walk-route：静态段被 /{id} 参数路由吸收（影子绑定），hand 挂载。
        ("Api", "get_walk_route_data"): "walk_route_data",
        # profile 的「我的授权应用」走域 monitor ConsentService；
        # 注销走域 UserService.CloseAccount；改密走域 UserCredential。
        ("UserProfile", "list_my_authorized_apps"): "profile_list_my_authorized_apps",
        ("UserProfile", "revoke_my_authorized_app"): "profile_revoke_my_authorized_app",
        ("UserProfile", "close_account"): "profile_close_account",
        ("UserProfile", "change_password"): "profile_change_password",
        # 头像/联系绑定：对象存储与验证码通道接缝。
        ("UserProfile", "upload_avatar"): "profile_seam",
        ("UserProfile", "delete_avatar"): "profile_seam",
        ("UserProfile", "bind_contact"): "profile_seam",
        ("UserProfile", "verify_contact"): "profile_seam",
        # scim/federation/directory/monitor-alert：admin 包与域包
        # 同名不同型——behaviors 字段搬运后转发。
        ("ScimToken", "create_scim_token"): "scim_create_token",
        ("ScimToken", "list_scim_tokens"): "scim_list_tokens",
        ("ScimToken", "delete_scim_token"): "scim_delete_token",
        ("ScimToken", "create_provision_target"): "scim_create_target",
        ("ScimToken", "list_provision_targets"): "scim_list_targets",
        ("ScimToken", "delete_provision_target"): "scim_delete_target",
        ("ScimToken", "set_provision_target_enabled"): "scim_set_target_enabled",
        ("ScimToken", "push_user_to_targets"): "scim_push_user",
        ("ScimToken", "push_group_to_targets"): "scim_push_group",
        ("ScimToken", "push_all_to_target"): "scim_push_all",
        ("Federation", "list_enabled_providers"): "fed_list_enabled_providers",
        ("Federation", "list_providers"): "fed_list_providers",
        ("Federation", "create_provider"): "fed_create_provider",
        ("Federation", "update_provider"): "fed_update_provider",
        ("Federation", "delete_provider"): "fed_delete_provider",
        ("Federation", "authorize"): "fed_authorize",
        ("Federation", "callback"): "fed_callback",
        ("Federation", "callback_get"): "fed_callback",
        ("Federation", "list_provider_identities"): "fed_list_provider_identities",
        ("Federation", "list_my_identities"): "fed_list_my_identities",
        ("Federation", "unlink_my_identity"): "fed_unlink_my_identity",
        ("DirectorySync", "list_directory_connectors"): "dir_list_connectors",
        ("DirectorySync", "sync_directory"): "dir_sync",
        ("MonitorAlertRule", "list"): "alert_list",
        ("MonitorAlertRule", "create"): "alert_create",
        ("MonitorAlertRule", "update"): "alert_update",
        ("MonitorAlertRule", "delete"): "alert_delete",
        ("MonitorAlertRule", "status"): "alert_status",
    },
    "app": {},
}

# 响应形状错位（BFF Empty ↔ 领域实体）：转发后丢弃响应体（`drop` 形态）
ADAPTER_METHODS = {
    ("Tenant", "create"),
    ("Tenant", "create_with_admin_user"),
    ("Tenant", "assign_tenant_admin"),
}

RUST_KEYWORDS = {"type", "ref"}


def parse_traits(gen_path):
    src = open(gen_path, encoding="utf-8").read()
    traits = {}
    for m in re.finditer(
        r"#\[async_trait::async_trait\]\s*pub trait (\w+)Handlers: Send \+ Sync \{(.*?)\n    \}",
        src,
        re.S,
    ):
        name, body = m.group(1), m.group(2)
        methods = []
        for mm in re.finditer(
            r"async fn (\w+)\(\s*&self, _?ctx: rushwind_http_binding::ctx::RequestContext, req: (.+?)\)\s*-> Result<(.+)>;",
            body,
        ):
            # normalize: the generated faces address types as crate::proto
            # (they live in the proto crate); the proxies live in the
            # service crate. Result<Resp, Err> — keep only the Resp.
            norm = lambda t: t.strip().replace("crate::proto::", "proto::proto::")
            resp = mm.group(3).split(", rushwind_http_binding::envelope::StatusError")[0]
            methods.append((mm.group(1), norm(mm.group(2)), norm(resp)))
        if methods:
            traits[name] = methods
    return traits


def snake(name):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def method_kind(service, method, face):
    """One contract method's proxy-kit form — (kind, target-name).

    Precedence: the hand behavior wins over everything (an admin face
    method can be both STUB-listed and behavior-overridden — the stub
    only applies where no behavior rides), then the renamed forward
    (same service client, same message types, drifted RPC name), then
    the response-dropping adapter, then the not-implemented stub, else
    the plain pass-through.
    """
    behavior = BEHAVIOR_METHODS.get(face, {}).get((service, method))
    if behavior:
        return "hand", behavior
    renamed = RENAMED_METHODS.get((service, method))
    if renamed:
        return "renamed", renamed
    if (service, method) in ADAPTER_METHODS:
        return "drop", None
    if (service, method) in STUB_METHODS:
        return "stub", None
    return "pass", None


def shorten(ty, pkgs):
    """A type path against the package-root aliases — same type, shorter
    line (the fully-qualified paths push the macro table past the
    100-column width rustfmt holds elsewhere in the crate)."""
    for pkg in pkgs:
        ty = ty.replace(f"proto::proto::{pkg}::service::v1::", f"{pkg}_v1::")
    return ty.replace("proto::proto::pagination::", "pagination::")


def main():
    gen_path, face = sys.argv[1], sys.argv[2]
    traits = parse_traits(gen_path)
    gen_mod = "gen_admin" if face == "admin" else "gen_app"

    # First pass — the emitted faces, so the alias block covers exactly
    # the packages the output references.
    faces = []
    used_pkgs = set()
    for trait_name, methods in sorted(traits.items()):
        service = trait_name.removesuffix("Service")
        if service in SKIP or service in SKIP_BY_FACE.get(face, set()):
            continue
        pkg = PACKAGE.get(service)
        if pkg is None:
            continue
        kinds = [(m, *method_kind(service, m, face), req_ty, resp_ty)
                 for m, req_ty, resp_ty in methods]
        # 别名只为实际出现在代理表里的包发（hand 方法不落类型引用——
        # 全 hand 的面（如 RecycleBin 整面走 behaviors）不产生别名。
        if any(kind != "hand" for _, kind, _, _, _ in kinds):
            used_pkgs.add(pkg)
        faces.append((trait_name, service, pkg, kinds))
    uses_pagination = any(
        "proto::proto::pagination::" in ty
        for _, _, _, kinds in faces
        for _, _, _, req_ty, resp_ty in kinds
        for ty in (req_ty, resp_ty)
    )

    out = []
    out.append("//! Generated thin-BFF proxies — a table of `passthrough_proxy!`")
    out.append("//! invocations, one per BFF face (see services/proxy_kit.rs for the")
    out.append("//! pass/drop/stub/hand method kinds; the BFF and domain methods share")
    out.append("//! their message types by contract, so no mapping rides here).")
    out.append("//! DO NOT EDIT; regenerate via scripts/gen-proxies.py when the")
    out.append("//! contract re-syncs. Hand-written faces (authentication — captcha/")
    out.append("//! cookie concerns; admin-portal aggregation; file-transfer multipart)")
    out.append("//! live in their own modules.")
    out.append("#![allow(clippy::all)]")
    out.append("#![allow(missing_docs)]")
    out.append("")
    out.append("use crate::passthrough_proxy;")
    # Package-root aliases: every type below addresses its package through
    # one of these (see `shorten`), keeping the lines at the 100-column
    # width. Sorted: rustfmt orders the block and would otherwise drift
    # the committed file away from the generator's output.
    import_lines = [
        f"use proto::proto::{pkg}::service::v1 as {pkg}_v1;" for pkg in used_pkgs
    ]
    if uses_pagination:
        import_lines.append("use proto::proto::pagination;")
    out.extend(sorted(import_lines))
    out.append("")

    emitted = 0
    for trait_name, service, pkg, kinds in faces:
        client_mod, client_ty = DOMAIN_CLIENT.get(
            service,
            (f"{SNAKE_OVERRIDE.get(service, snake(service))}_service_client",
             f"{service}ServiceClient"),
        )
        # The Channel-generic spelled out: the kit calls the client via a
        # qualified path (<Ty>::new), where inference does not apply.
        client_head = f"        client: {pkg}_v1::{client_mod}::{client_ty}"
        struct_name = f"{service}Proxy"
        behaviors = "behaviors" if face == "admin" else "public"
        out.append("passthrough_proxy! {")
        out.append(f"    /// The pass-through proxy of `{trait_name}Handlers`.")
        for_line = (
            f"    proto::{gen_mod}::services::{trait_name}Handlers for {struct_name} {{"
        )
        if len(for_line) <= 100:
            out.append(for_line)
        else:
            out.append(f"    proto::{gen_mod}::services::{trait_name}Handlers")
            out.append(f"        for {struct_name} {{")
        client_tail = "<tonic::transport::Channel>,"
        if len(client_head) + len(client_tail) <= 100:
            out.append(client_head + client_tail)
        elif len(client_head) + 1 <= 100:
            out.append(client_head + "<")
            out.append("            tonic::transport::Channel,")
            out.append("        >,")
        else:
            out.append(f"        client: {pkg}_v1::{client_mod}::")
            out.append(f"            {client_ty}<tonic::transport::Channel>,")
        out.append(f"        behaviors: {behaviors},")
        out.append("        methods: [")
        for method, kind, behavior, req_ty, resp_ty in kinds:
            mname = f"r#{method}" if method in RUST_KEYWORDS else method
            req = shorten(req_ty, used_pkgs)
            resp = shorten(resp_ty, used_pkgs)
            suffix = f" => {behavior}," if kind in ("hand", "renamed") else ","
            line = f"            {kind} {mname}({req}) -> {resp}{suffix}"
            if len(line) <= 100:
                out.append(line)
            elif len(f"            {kind} {mname}({req})") <= 100:
                out.append(f"            {kind} {mname}({req})")
                out.append(f"                -> {resp}{suffix}")
            else:
                out.append(f"            {kind} {mname}(")
                out.append(f"                {req}")
                out.append(f"            ) -> {resp}{suffix}")
        out.append("        ]")
        out.append("    }")
        out.append("}")
        out.append("")
        emitted += 1

    print("\n".join(out))
    print(f"// emitted {emitted} proxy impls", file=sys.stderr)


if __name__ == "__main__":
    main()
