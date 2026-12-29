//! The domain seed — the reference's lazy service-side seeding
//! (`pkg/constants/default_data.go` + 各服务懒创建) as a single
//! idempotent bootstrap step: permission groups → permissions → roles
//! (+ metadata) → the default admin user + USERNAME credential, all
//! keyed by code so re-runs converge instead of duplicating. The menu
//! and api seeds ride `store::bootstrap` (SQL) and the BFF's api sync;
//! the (path, method) policy snapshot converges on admin startup.

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set, TransactionTrait};

use store::entities::{
    sys_permission_groups, sys_permissions, sys_role_metadata, sys_role_permissions, sys_roles,
    sys_user_credentials, sys_user_roles, sys_users,
};

// ── 代码常量（pkg/constants 的对齐）────────────────────────────────

pub const PLATFORM_ADMIN_ROLE_CODE: &str = "platform:admin";
pub const TENANT_ADMIN_ROLE_CODE: &str = "tenant:manager";
pub const TENANT_ADMIN_TEMPLATE_ROLE_CODE: &str = "template:tenant:manager";
pub const FEDERATION_USER_ROLE_CODE: &str = "federation:user";

pub const SYS_ACCESS_BACKEND: &str = "sys:access_backend";
pub const SYS_PLATFORM_ADMIN: &str = "sys:platform_admin";
pub const SYS_TENANT_MANAGER: &str = "sys:tenant_manager";
pub const SYS_MANAGE_TENANTS: &str = "sys:manage_tenants";
pub const SYS_AUDIT_LOGS: &str = "sys:audit_logs";

/// 默认密码（pkg/constants DefaultUserPassword；种子凭证按 bcrypt 落库）。
pub const DEFAULT_USER_PASSWORD: &str = "Abcd@1234";

/// 租户管理员模板的端点黑名单（path 前缀；TenantManagerDeniedApiPrefixes
/// 的对齐——api sync 收敛时按此扣减）。
pub const TENANT_MANAGER_DENIED_PREFIXES: &[&str] = &[
    "/admin/v1/tenants",
    "/admin/v1/applications",
    "/admin/v1/permissions",
    "/admin/v1/perm-codes",
    "/admin/v1/permission-groups",
    "/admin/v1/menus",
    "/admin/v1/apis",
    "/admin/v1/login-audit-logs",
    "/admin/v1/api-audit-logs",
    "/admin/v1/operation-audit-logs",
    "/admin/v1/permission-audit-logs",
    "/admin/v1/data-access-audit-logs",
    "/admin/v1/policy-evaluation-logs",
    "/admin/v1/dict",
    "/admin/v1/login-policies",
    "/admin/v1/languages",
];

/// path 前缀黑名单命中。
pub fn is_tenant_manager_denied_path(path: &str) -> bool {
    TENANT_MANAGER_DENIED_PREFIXES
        .iter()
        .any(|p| path.starts_with(p))
}

// ── 种子数据（default_data.go 的结构对齐）─────────────────────────

struct SeedPermissionGroup {
    key: &'static str,
    name: &'static str,
    path: &'static str,
    module: &'static str,
    sort_order: i64,
}

const GROUPS: &[SeedPermissionGroup] = &[
    SeedPermissionGroup {
        key: "sys",
        name: "系统管理",
        path: "/",
        module: "sys",
        sort_order: 1,
    },
    SeedPermissionGroup {
        key: "sys-perm",
        name: "系统权限",
        path: "/1/2/",
        module: "sys",
        sort_order: 1,
    },
    SeedPermissionGroup {
        key: "sys-tenant",
        name: "租户管理",
        path: "/1/3/",
        module: "sys",
        sort_order: 2,
    },
    SeedPermissionGroup {
        key: "sys-audit",
        name: "审计管理",
        path: "/1/4/",
        module: "sys",
        sort_order: 3,
    },
    SeedPermissionGroup {
        key: "sys-policy",
        name: "安全策略",
        path: "/1/5/",
        module: "sys",
        sort_order: 4,
    },
];

struct SeedPermission {
    key: &'static str,
    name: &'static str,
    code: &'static str,
    description: &'static str,
    group: &'static str,
}

const PERMISSIONS: &[SeedPermission] = &[
    SeedPermission {
        key: "access_backend",
        name: "访问后台",
        code: SYS_ACCESS_BACKEND,
        description: "允许用户访问系统后台管理界面",
        group: "sys-perm",
    },
    SeedPermission {
        key: "platform_admin",
        name: "平台管理员权限",
        code: SYS_PLATFORM_ADMIN,
        description: "拥有系统所有功能的操作权限，可管理租户、用户、角色及所有资源",
        group: "sys-perm",
    },
    SeedPermission {
        key: "tenant_manager",
        name: "租户管理员权限",
        code: SYS_TENANT_MANAGER,
        description: "拥有租户内所有功能的操作权限，可管理用户、角色及租户内所有资源",
        group: "sys-tenant",
    },
    SeedPermission {
        key: "manage_tenants",
        name: "管理租户",
        code: SYS_MANAGE_TENANTS,
        description: "允许创建/修改/删除租户",
        group: "sys-tenant",
    },
    SeedPermission {
        key: "audit_logs",
        name: "查看审计日志",
        code: SYS_AUDIT_LOGS,
        description: "允许查看系统操作日志",
        group: "sys-audit",
    },
];

struct SeedRole {
    key: &'static str,
    name: &'static str,
    code: &'static str,
    description: &'static str,
    role_type: &'static str,
    sort_order: i64,
    permissions: &'static [&'static str],
    is_template: bool,
}

const ROLES: &[SeedRole] = &[
    SeedRole {
        key: "platform:admin",
        name: "平台管理员",
        code: PLATFORM_ADMIN_ROLE_CODE,
        description: "拥有系统所有功能的操作权限，可管理租户、用户、角色及所有资源",
        role_type: "SYSTEM",
        sort_order: 1,
        permissions: &["access_backend", "platform_admin", "manage_tenants"],
        is_template: false,
    },
    SeedRole {
        key: "template:tenant:manager",
        name: "租户管理员模板",
        code: TENANT_ADMIN_TEMPLATE_ROLE_CODE,
        description:
            "租户管理员角色，拥有租户内所有功能的操作权限，可管理用户、角色及租户内所有资源",
        role_type: "TEMPLATE",
        sort_order: 2,
        permissions: &["access_backend", "tenant_manager"],
        is_template: true,
    },
    SeedRole {
        key: "federation:user",
        name: "联邦用户",
        code: FEDERATION_USER_ROLE_CODE,
        description: "联邦登录自动建号用户的默认角色",
        role_type: "TENANT",
        sort_order: 3,
        permissions: &["access_backend", "platform_admin"],
        is_template: false,
    },
];

/// 幂等种子：逐键 upsert，重复启动收敛不重复。空库首启建齐系统种子；
/// 既有库只补缺失键。
pub async fn run(db: &sea_orm::DatabaseConnection) -> Result<(), sea_orm::DbErr> {
    let txn = db.begin().await?;

    // ── 权限组 ──
    let mut group_ids: Vec<(&'static str, i64)> = Vec::new();
    for g in GROUPS {
        let existing = sys_permission_groups::Entity::find()
            .filter(sys_permission_groups::Column::Name.eq(g.name))
            .one(&txn)
            .await?;
        let id = match existing {
            Some(row) => row.id,
            None => {
                sys_permission_groups::ActiveModel {
                    name: Set(g.name.to_string()),
                    path: Set(Some(g.path.to_string())),
                    module: Set(Some(g.module.to_string())),
                    parent_id: Set(None),
                    sort_order: Set(Some(g.sort_order)),
                    status: Set("ON".to_string()),
                    created_at: Set(Some(store::now())),
                    updated_at: Set(Some(store::now())),
                    ..Default::default()
                }
                .insert(&txn)
                .await?
                .id
            }
        };
        group_ids.push((g.key, id));
    }

    // ── 权限点 ──
    let mut permission_ids: Vec<(&'static str, i64)> = Vec::new();
    for p in PERMISSIONS {
        let existing = sys_permissions::Entity::find()
            .filter(sys_permissions::Column::Code.eq(p.code))
            .one(&txn)
            .await?;
        let group_id = group_ids
            .iter()
            .find(|(k, _)| *k == p.group)
            .map(|(_, id)| *id);
        let id = match existing {
            Some(row) => row.id,
            None => {
                sys_permissions::ActiveModel {
                    name: Set(p.name.to_string()),
                    code: Set(p.code.to_string()),
                    description: Set(Some(p.description.to_string())),
                    status: Set("ON".to_string()),
                    group_id: Set(group_id),
                    created_at: Set(Some(store::now())),
                    updated_at: Set(Some(store::now())),
                    ..Default::default()
                }
                .insert(&txn)
                .await?
                .id
            }
        };
        permission_ids.push((p.key, id));
    }

    // ── 角色 + 权限绑定 + 元数据 ──
    for r in ROLES {
        let existing = sys_roles::Entity::find()
            .filter(sys_roles::Column::Code.eq(r.code))
            .one(&txn)
            .await?;
        let role_id = match existing {
            Some(row) => row.id,
            None => {
                let role = sys_roles::ActiveModel {
                    name: Set(Some(r.name.to_string())),
                    code: Set(Some(r.code.to_string())),
                    status: Set("ON".to_string()),
                    description: Set(Some(r.description.to_string())),
                    is_protected: Set(true),
                    r#type: Set(r.role_type.to_string()),
                    sort_order: Set(Some(r.sort_order)),
                    tenant_id: Set(Some(0)),
                    created_at: Set(Some(store::now())),
                    updated_at: Set(Some(store::now())),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
                sys_role_metadata::ActiveModel {
                    role_id: Set(Some(role.id)),
                    is_template: Set(Some(r.is_template)),
                    template_for: Set(r.is_template.then(|| TENANT_ADMIN_ROLE_CODE.to_string())),
                    template_version: Set(Some(1)),
                    sync_policy: Set(Some("AUTO".to_string())),
                    // NOT NULL jsonb 列（默认无覆写）。
                    scope: Set(Some(if r.key == "platform:admin" {
                        "PLATFORM".to_string()
                    } else {
                        "TENANT".to_string()
                    })),
                    custom_overrides: Set(serde_json::Value::Object(Default::default())),
                    created_at: Set(Some(store::now())),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
                role.id
            }
        };
        // 权限绑定（幂等：缺的补，多的不动）。
        for pkey in r.permissions {
            let Some((_, pid)) = permission_ids.iter().find(|(k, _)| k == pkey) else {
                continue;
            };
            let bound = sys_role_permissions::Entity::find()
                .filter(
                    sea_orm::Condition::all()
                        .add(sys_role_permissions::Column::RoleId.eq(role_id))
                        .add(sys_role_permissions::Column::PermissionId.eq(*pid)),
                )
                .one(&txn)
                .await?;
            if bound.is_none() {
                sys_role_permissions::ActiveModel {
                    tenant_id: Set(Some(0)),
                    role_id: Set(role_id),
                    permission_id: Set(*pid),
                    status: Set("ON".to_string()),
                    created_at: Set(Some(store::now())),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
        }
    }

    // ── 默认管理员 + 凭证 + 平台管理员绑定 ──
    let admin = sys_users::Entity::find()
        .filter(sys_users::Column::Username.eq("admin"))
        .one(&txn)
        .await?;
    let admin_id = match admin {
        Some(row) => row.id,
        None => {
            let user = sys_users::ActiveModel {
                tenant_id: Set(Some(0)),
                username: Set(Some("admin".to_string())),
                realname: Set(Some("喵个咪".to_string())),
                nickname: Set(Some("鹳狸猿".to_string())),
                region: Set(Some("中国".to_string())),
                email: Set(Some("admin@gmail.com".to_string())),
                status: Set(Some("NORMAL".to_string())),
                created_at: Set(Some(store::now())),
                updated_at: Set(Some(store::now())),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            let hashed = store::crypto::hash_password(DEFAULT_USER_PASSWORD)
                .map_err(sea_orm::DbErr::Custom)?;
            sys_user_credentials::ActiveModel {
                tenant_id: Set(Some(0)),
                user_id: Set(Some(user.id)),
                identity_type: Set(Some("USERNAME".to_string())),
                identifier: Set(Some("admin".to_string())),
                credential_type: Set(Some("PASSWORD_HASH".to_string())),
                credential: Set(Some(hashed)),
                is_primary: Set(Some(true)),
                status: Set(Some("ENABLED".to_string())),
                created_at: Set(Some(store::now())),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            // 绑定 platform:admin 角色。
            let role = sys_roles::Entity::find()
                .filter(sys_roles::Column::Code.eq(PLATFORM_ADMIN_ROLE_CODE))
                .one(&txn)
                .await?;
            if let Some(role) = role {
                sys_user_roles::ActiveModel {
                    tenant_id: Set(Some(0)),
                    user_id: Set(user.id),
                    role_id: Set(role.id),
                    is_primary: Set(true),
                    status: Set("ACTIVE".to_string()),
                    source: Set("SEED".to_string()),
                    created_at: Set(Some(store::now())),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
            user.id
        }
    };
    let _ = admin_id;

    txn.commit().await?;
    Ok(())
}
