# AGENTS.md — 后端开发指南

> 本文件是 backend 子项目的 AI 编码规范单一事实源，适用于所有支持 AGENTS.md 的 AI 编码工具（ZCode、GitHub Copilot、Cursor、Codex、Gemini CLI 等）。Claude Code 通过同级 `CLAUDE.md` 中的 `@AGENTS.md` 引用加载。monorepo 全局约定见 [../AGENTS.md](../AGENTS.md)。

## 项目概览

RushWind IAM：RushWind 家族的独立统一认证中心（SSO），标准 OIDC / OAuth 2.0 协议、零适配接入，与 go-wind 生态线上兼容（契约字节一致）。方法论完全对齐 rushwind-cms 基座——proto 是唯一 API 契约，构建期从契约确定性生成路由表 / 绑定计划 / 服务 trait / 挂载胶水，零手写路由。

**核心技术栈**：

| 项 | 选型 |
|---|---|
| 语言 | Rust（edition 2021，`rust-version = 1.81`，stable 工具链） |
| 框架底座 | [rushwind](https://github.com/tx7do/rushwind)（http-binding / gen-http / bootstrap / transport-axum / authn-jwt / proto-build 等，git rev 钉定） |
| 工具库 | [rust-utils](https://github.com/tx7do/rust-utils)（git rev 钉定） |
| gRPC | tonic（服务面由契约构建管线的 tonic 生成器产出，默认桩） |
| 序列化 | prost 0.14 / pbjson 0.9（protojson 兼容：64 位整数以字符串编解码、EmitUnpopulated） |
| ORM | sea-orm 2.0（PostgreSQL，sqlx-postgres + rustls；DSN 只认 URL 形式） |
| 缓存 | redis 1（connection-manager + script） |
| OIDC | 自研 `crates/oidc`（RS256 紧凑 JWT / JWKS / PKCE / Discovery，rsa + sha2 + pkcs8） |
| 密码学 | bcrypt（口令哈希）、AES-128-CBC（登录信封，key `f51d66a73d8a0927`）、AES-256-GCM（TOTP secret 落库，Phase 3） |
| 契约编译 | buf（`build.rs` 依赖其在 PATH；选项字节保真） |
| 异步运行时 | tokio（multi-thread） |

## 三服务心智模型（两服务拓扑）

```
HTTP/REST
  └─ admin-api    管理 BFF（REST :5600；SSE :5601 Phase 3）──gRPC──┐
                                                                  ▼
                                                    core-service（gRPC :7791）
                                                      ├─ REST :7790（OIDC 协议面 + healthz/readyz）
                                                      ├─ sea-orm → PostgreSQL
                                                      └─ redis（令牌族/会话/验证码/MFA 挑战）
```

| 服务 | 角色 | 是否访问 DB |
|------|------|:---:|
| `services/admin-api` | 管理网关 BFF（接收 REST，转发 gRPC 到 core） | ❌ |
| `services/core-service` | 核心业务实现（持久化、真实逻辑、OIDC 协议端点） | ✅ |

> **BFF 是"瘦"网关**：`proxies.rs` 是生成器产出的 pass-through 代理表——BFF trait 方法与领域 gRPC 方法同名同型（BFF proto 直接 import 领域消息），转发零映射。**所有数据库操作只能在 core-service 内进行。**

## 与 go-wind-cms（Rust 版）的关键差异

1. **契约源**：`api/protos` 字节同步自 `go-wind-iam`（`sync-protos.sh` 的 `GOWIND_IAM_API_DIR`）；buf 工作区沿用 Go IAM 的 buf.yaml/buf.lock（redact 模块是 `menta2k-org/redact` v3，非 CMS 的 go-wind/redact v1）。
2. **无 app BFF**：Go IAM 只有 admin 一个 BFF；契约里也没有 app 面。
3. **core 带协议 REST 面**：OIDC 端点（Discovery/JWKS/authorize/token/userinfo/logout + 内置登录页）在 core 的 ：7790，手挂路由（镜像 Go `protocol_server.go` 的"不走 buf 生成"决策）；规范路径见 `crates/oidc/src/discovery.rs::paths`。
4. **redact 计划未接线**：IAM 契约的脱敏注解在 `redact.v3` 包，框架的 plan builder 只认 `redact`（v1）扩展集——`build.rs` 传 `redact_plan_expr: None`（注解字节仍在池里，静态脱敏待框架支持 v3 后接线）。
5. **vendor 局部补丁**：`[patch."https://github.com/tx7do/rushwind"]` 把 `rushwind-gen-http` 指向 `backend/vendor/rushwind-gen-http/`——放行 google.api.http 嵌套字段路径变量（`{data.id}`，dynamic-groups/permission-policies/relation-tuples 的更新路由用到；grpc-gateway 语义、matchit 与运行时 binder 均已支持，仅构建期校验器收紧）。上游放行后撤除。
6. **(path, method) RBAC**：不引入 OPA 运行时——自实现策略匹配器（Phase 3），快照经 core gRPC 拉取、启动装载 + 角色变更热更、fail-closed；语义对齐 Go rbac.rego 的 (resource pattern, action) 匹配。

## 前端（frontend/admin）

管理控制台为 **Vben Admin monorepo**（Vue3 + AntD + Turbo/pnpm）——自 `go-wind-iam/frontend/admin` 整体复制（JS/TS 与后端语言无关；契约字节一致故零改动可用）：

- dev：`cd frontend/admin && pnpm install && pnpm dev:antd`（:5888；vite 代理 `/api` → BFF :5600，SSE 直连 :5601）；
- `VITE_AES_KEY` 与 core 的登录信封 key 同源（前端自行 AES 加密密码）；
- 登录/会话链：密码登录（MFA 已注册时返回 mfa_operation_id → 动态码页 verify 兑现）、验证码登录（register/login-otp 白名单面）、HttpOnly refresh Cookie 对；
- `node_modules`/`dist`/`.turbo` 在 .gitignore（仓库只存源码）。

## 目录结构

```
backend/
├── api/                          # 契约层（无业务逻辑）
│   ├── protos/                   # ★ proto 快照（字节冻结，MANIFEST.sha256 校验门，禁止手改）
│   │   └── <domain>/service/v1/  # 13 个领域：identity/authentication/permission/resource/
│   │                             #   dict/audit/application/internal_message/notification/
│   │                             #   monitor/notification_channel/task + admin(BFF 面)
│   ├── buf.yaml / buf.lock       # buf 工作区（与 Go IAM 同源，deps 钉定 commit）
│   ├── MANIFEST.sha256           # 契约清单门（防手改）
│   └── sync-protos.sh            # 契约同步 / --check 校验门（源：go-wind-iam）
├── crates/
│   ├── proto/                    # 契约 crate
│   │   ├── build.rs              # ★ 构建管线入口（faces 只留 admin；redact=None）
│   │   └── src/auth_free.rs      # 免鉴权端点白名单（构建期消费；= Go AddWhiteList）
│   ├── store/                    # 共享数据层
│   │   └── src/
│   │       ├── entities.rs       # ★ entity 树（gen-entities.py 产物，一表一 mod，禁止手改；56 表）
│   │       ├── paging.rs         # PagingRequest 过滤/排序/分页 select 装配
│   │       ├── bootstrap.rs      # 空库引导（黄金 DDL + 种子嵌入）
│   │       ├── auth.rs           # UserTokenPayload（claims 同族 sub/uid/tid/roc/ds/ouid…）
│   │       │                     #   + 凭证校验（AES 解信封 + bcrypt + 计时均衡）+ 权威解析
│   │       └── crypto.rs         # AES-128-CBC 信封 + bcrypt + dummy 等时化
│   ├── auth/                     # HS256 鉴权门 crate（四字段错误信封）
│   └── oidc/                     # ★ OIDC 纯库（discovery/keys/pkce/token/devkey；Phase 2 接线）
├── vendor/rushwind-gen-http/     # 框架局部 vendor（放行 {data.id} 嵌套路径变量，见上）
├── services/
│   ├── core-service/src/
│   │   ├── server/mod.rs         # ★ tonic registry（一服务一条 add_service；已注册 13 域）
│   │   ├── server/protocol.rs    # OIDC 协议 REST 面（:7790；healthz/readyz 已挂，端点 Phase 2）
│   │   ├── service/              # 业务逻辑层（一文件一服务；实现生成的 trait）
│   │   │   └── seed.rs           # ★ 领域种子（权限组/权限/角色+元数据/默认 admin；幂等按 code 收敛）
│   │   ├── data/                 # 仓储层（gen-repos.py 产物四件套，C: ConnectionTrait 泛型）
│   │   ├── state.rs              # AppState + 错误映射助手（db_status/not_found_status/unauthorized）
│   │   ├── token.rs              # Redis 令牌族 gwc:at/rt/bl:（ct 0=admin 1=client）+ Lua 旋转
│   │   └── config.rs             # 内嵌 yaml + 环境变量覆盖（含 OIDC_ISSUER/KEY_FILE）
│   └── admin-api/src/
│   │   ├── server/rest.rs        # REST 路由包（mount_services! 逐服务挂载）
│   │   ├── services/mod.rs       # map_status / with_operator（操作者/租户元数据转发）
│   │   ├── services/proxies.rs   # 生成（gen-proxies.py）pass-through 代理表（18 面）
│   │   ├── services/proxy_kit.rs # 宏：pass/drop/stub/hand 四形态
│   │   ├── services/authentication.rs # 手写面：login（grant 钉扎/refresh 键）/logout/refresh
│   │   │                              #   （Cookie 对）/capabilities；自服务桩 NOT_IMPLEMENTED
│   │   ├── services/admin_portal.rs   # 手写面：routes/perm-codes/initial-context 聚合
│   │   ├── token.rs              # HttpOnly refresh Cookie 对（Path 收窄 /admin/v1/refresh-token）
│   │   ├── state.rs              # Redis + HS256 引擎 + core gRPC 通道 + 信封助手
│   │   └── config.rs             # CORE_GRPC_ADDR 默认 http://127.0.0.1:7791
├── scripts/
│   ├── gen-entities.py           # 黄金 DDL → entity 树
│   ├── gen-repos.py              # 域规格 → repo 四件套（C: ConnectionTrait 泛型）
│   ├── gen-proxies.py            # BFF trait → proxies.rs（SKIP：Authentication/AdminPortal）
│   ├── normalize-schema.py       # pg_dump 原始 DDL → 黄金 DDL 仓内格式
│   └── （e2e-test.sh 待补——冒烟命令见下）
└── sql/
    ├── schema.sql                # ★ 黄金 DDL（56 表，pg_dump 归一格式；entity 事实源）
    └── seed.sql                  # 字典类型/条目/i18n（对齐 Go default-data.sql）
```

## 契约与生成链（必须遵守）

1. **proto 是单一事实源**——接口、消息、错误码、免鉴权白名单全部先在契约里声明；本仓快照禁止手改，演进走 `go-wind-iam` 源仓 → `bash api/sync-protos.sh`（重建 MANIFEST）→ `cargo build`。
2. **禁止手改一切产物**：`api/protos/`、proto crate 构建产物、`store::entities`、`proxies.rs`。
3. **schema 变更走 DDL**：`sql/schema.sql` 是 entity 的唯一事实源，改后重跑 `python scripts/gen-entities.py sql/schema.sql crates/store/src/entities`。新表来源：在 Go 仓 ent schema 加表 → 用 Go core 对空库跑迁移 → `pg_dump --schema-only` → `normalize-schema.py` 归一。
4. **免鉴权端点登记在 `crates/proto/src/auth_free.rs`**（= Go rest_server.go 的 `rpc.AddWhiteList` 逐项对齐；`tests/whitelist.rs` 语料门双向钉死）。

## 分层规约

5. **admin-api 不碰数据库**——只做协议转换、鉴权门、少量 BFF 关注点（Cookie 对/聚合面）。
6. **数据访问只在 core-service 的 `data/`**；repo 四件套对 `C: ConnectionTrait` 泛型——连接与事务通吃。**多语句一致性走 service 层事务**：`state.db.begin()` → 把 `&txn` 传 repo → `txn.commit()` 收口。
7. **core 的装配在 `server/mod.rs` 的 `registry()`**：每领域服务一条 `add_service(...)`；新服务漏注册即 Unimplemented——编译不报错，靠测试暴露。
8. **core 的 service / data 层一文件一服务/仓储**；repo 函数名 = 表名去前缀蛇形（`users_by_id` / `insert_users` / `update_users` / `delete_users`）。
9. **操作者/租户元数据**：BFF 侧经 `with_operator`（`x-user-id`/`x-tenant-id`）；core 侧只经 `service/context.rs` 提取（`x-md-global-tenant-id` 优先）。
10. **枚举 ↔ varchar 列**：proto 枚举（i32）↔ DB varchar 的拼写映射收拢在 `service/constants.rs` 与各服务的 `*_to_str/from_str` 助手；拼写以生成 enum 的 `as_str_name()` 为准（MALE/NORMAL/ON/OFF/SYSTEM/TEMPLATE…）。
11. ** NOT NULL jsonb 列**（如 `sys_role_metadata.custom_overrides`）落库显式给 `{}`。

## 认证链（改动前必读）

- **登录信封**：前端密码 = `base64(AES-128-CBC(key=iv=`f51d66a73d8a0927`, PKCS7))`；core 的 `store::crypto::decrypt_login_credential` 解包，bcrypt 校验，miss 全走 dummy 等时化（存在性不泄漏）。
- **登录门槛**：角色须持 `sys:access_backend`（`service/seed.rs` 的 REQUIRED_PERMISSION），否则 403 insufficient authority——造测试用户必须带权限。
- **令牌族**：HS256 access（claims sub/uid/tid/jti/roc…）+ opaque refresh（64 hex），Redis `gwc:at/rt/bl:<ct>:<uid>:<jti>`（`ct` 0=admin 1=client）；刷新走 verify-and-revoke Lua（旧对原子失效，重放拒绝）。
- **BFF refresh 键**：uid/jti 自不验签的 bearer claims 解出（`parse_unverified` 语义），旋转核对以 Redis 白名单行值为真值源。
- **免鉴权面**：Login/Logout 之外的白名单方法见 `auth_free.rs`；`RefreshToken` 刻意**不**免鉴权（Go 同款：须持未过期 access，前端主动刷新）。

## 种子（core 先起、空库自动引导）

- `store::bootstrap::run`：黄金 DDL + `seed.sql`（字典）+ menus（Phase 1 待补）。
- `service::seed::run`：权限组 5 / 权限点 5（sys:access_backend、sys:platform_admin、sys:tenant_manager、sys:manage_tenants、sys:audit_logs）/ 角色 3（platform:admin、template:tenant:manager、federation:user）+ 元数据 / 默认 admin（`Abcd@1234`，绑定 platform:admin）。逐键幂等，重复启动收敛。
- 租户管理员模板端点黑名单：`TENANT_MANAGER_DENIED_PREFIXES`（api sync 收敛时扣减，Phase 3 接线）。

## 配置管理

YAML 内嵌于二进制（各服务 `assets/`：`data.yaml` / `auth.yaml` / `server.yaml`），环境变量覆盖：

| 环境变量 | 作用 |
|---|---|
| `RUSHWIND_DATABASE_SOURCE` | PostgreSQL DSN（URL 形式） |
| `RUSHWIND_REDIS_ADDR` / `RUSHWIND_REDIS_PASSWORD` | Redis 连接；**空串也会覆盖 yaml 默认，不设该变量即用默认** |
| `jwt_signing_key` | HS256 签名密钥（开发演示密钥，生产必换） |
| `CORE_GRPC_ADDR` | core 监听（默认 `0.0.0.0:7791`）/ BFF 拨号（默认 `http://127.0.0.1:7791`） |
| `OIDC_ISSUER` | 协议面 issuer（Phase 2；未配置 = 协议面端点不装配） |
| `OIDC_SIGNING_KEY_FILE` / `OIDC_PREV_SIGNING_KEY_FILE` | RS256 签名密钥 PEM（未配置用内置 devkey 并告警；私钥随源码分发无保密性） |
| `RUST_LOG` | tracing 过滤（缺省 info） |

## 构建与开发命令

| 命令（`backend/` 下） | 作用 |
|---|---|
| `cargo build` | 全工作区（proto crate 的 build.rs 需要 buf 在 PATH） |
| `cargo run -p core-service` | 领域层（先起；gRPC :7791 + 协议 REST :7790；空库自动引导） |
| `cargo run -p admin-api` | 管理 BFF（REST :5600） |
| `cargo test --workspace` | 全部单测（含契约语料门） |
| `bash api/sync-protos.sh` / `--check` | 契约同步 / 校验门（源：`/d/GoProject/go-wind-iam/backend/api/protos`） |
| `python scripts/gen-entities.py sql/schema.sql crates/store/src/entities` | schema 重导出后重生成 entity 树 |
| `python scripts/gen-repos.py` | 域规格变更后重生成 repo 四件套 |
| `python scripts/gen-proxies.py <OUT_DIR>/admin_gen.rs admin > services/admin-api/src/services/proxies.rs` | 契约重同步后重生成 BFF 代理表 |
| `bash $(rustc --print sysroot)/bin/..` 见下 | fmt/clippy 的 cargo 子命令若未装组件，直接调 sysroot 二进制 |

**开发工作流**：契约变更 → 同步脚本 → `cargo build` → 按需重跑生成器 → 补 core 实现 / 手写面 → 门禁 → 冒烟。

## 冒烟命令（e2e-test.sh 待补）

```bash
# 依赖：PostgreSQL :5432 + Redis :6379 可达；建库 gw_iam
RUSHWIND_DATABASE_SOURCE='postgres://postgres:*@127.0.0.1:5432/gw_iam?sslmode=disable' \
RUSHWIND_REDIS_ADDR='127.0.0.1:6379' cargo run -p core-service
CORE_GRPC_ADDR='http://127.0.0.1:7791' RUSHWIND_REDIS_ADDR='127.0.0.1:6379' cargo run -p admin-api

# 登录（密码信封 = base64(AES-128-CBC(key=iv=f51d66a73d8a0927, PKCS7("Abcd@1234")))）
PW=$(python -c "…AES…")   # 5iATn4qtWi3ej5hNxxBcEA==
curl -s -X POST :5600/admin/v1/login -d '{"grantType":…}'   # 见 auth_free 白名单
curl -s :5600/admin/v1/users -H "Authorization: Bearer $AT"  # gated 面
curl -s :5600/admin/v1/perm-codes -H "Authorization: Bearer $AT"

# OIDC 全流程验收（10 节：建应用→discovery/jwks→authorize→登录页→
# 表单提交→PKCE 兑换→重放拒绝→userinfo→refresh 旋转→M2M→secret reset）
bash scripts/oidc-smoke.sh
```

## 常见错误与纠正

| 错误做法 | 正确做法 |
|---|---|
| 在 BFF 里写数据库访问 / 领域逻辑 | BFF 是 pass-through；逻辑落 core-service |
| 手改 `api/protos/`、`proxies.rs`、entity 树 | 改源头（Go 仓契约 / DDL / 规格）后重新生成，连产物提交 |
| 手写 HTTP 路由 | 路由来自 gen-http 面；例外仅 protocol REST 面（OIDC 规范路径）与影子绑定路径（hand 挂载先例） |
| 裸读 gRPC metadata 取操作者/租户 | 用 `service/context.rs` 提取助手 |
| repo 层手拼错误 Status | `db_status` / `not_found_status` / `bad` / `unauthorized` / `forbidden` 助手 |
| JSON 断言里把 int64 写成数字 | protojson 64 位整数是字符串（`"id":"123"`） |
| `cargo fmt --all` | 按包清单 `-p` 跑（rustfmt 不碰框架依赖树） |
| 忘了 core-service 先起 | 引导（建表/种子）在 core；BFF 依赖其 gRPC |
| 登录测试用明文密码 | 必须先走 AES 信封（`store::crypto` 测试里有加密对偶函数） |
| 把 protojson oneof 写成嵌套对象 | oneof 按成员名平铺：`{"username":"admin"}`，不是 `{"identifier":{"Username":…}}` |

## 进度与接缝（本期未落 = 扩展点）

- **已落（Phase 0/1/2）**：
  - 基座 + 契约同步链 + 黄金 DDL（56 表）+ 种子；
  - 14 个领域服务（authentication/application/user/tenant/org_unit/position/role/permission/permission_group/menu/api/dict_type/dict_entry/language）+ 登录链全链路 + BFF 19 代理面 + portal 聚合；
  - **OIDC 协议面（core :7790）全流程**：Discovery/JWKS、authorize（redirect 白名单精确匹配 + PKCE 强制 + open-redirect 防线）、内置登录页（服务端 HTML，明文密码直连）、token（authorization_code+PKCE / refresh_token 旋转 / client_credentials）、userinfo（scope 裁剪）、logout（会话清除 + back-channel logout fire-and-forget）；
  - applications 管理域：client_id（slug+随机后缀）/ secret（sha256 落库、明文仅返回一次）/ secret:reset（旧密钥立即失效）/ client_id 不可改；
  - 浏览器会话：`iam:oidc:session:`（Cookie `iam_session`，8h，会话名下 refresh 登记随踢出连带吊销）；refresh 登记 `iam:oidc:rt:`（8h，旋转即删、重放拒绝、scope 不放大）；
  - 协议库 `crates/oidc`（Discovery/JWKS/PKCE/RS256 紧凑 JWT/logout_token，RFC 7636 官方向量钉）；
  - 冒烟脚本：`scripts/oidc-smoke.sh`（10 节全流程验收，ALL PASSED）。
- **已落（Phase 3 前半）**：菜单种子（61 条，`scripts/gen-menus-seed.py` 自 Go DefaultMenus 转换，portal routes/initial-context 实树）、api sync 收敛（BFF ROUTES 语料推送 → 模板权限端点绑定：platform:admin 全集 / tenant_manager 全集−黑名单）、(path,method) RBAC 策略门（快照自 core ListRoleApiEndpointPolicies，启动装载 + sync 后热更，段级模板匹配，fail-closed——双向验证：admin 200 / 无绑定角色 403）、登录锁定（`login_rate_limiter` IP+用户名双维度 5 次/15min，GetLoginLockout/Unlock 真实现）、审计三域（api/login/operation 的 core create/list/get + BFF fire-and-forget 写层；操作者归因从不验签 bearer payload 解析；缺 X-Request-ID 时生成 UUID 防唯一约束冲突）。
- **已落（Phase 3 尾批）**：TOTP MFA 全面（enroll 两步：start 产 base32 secret + otpauth URL（AES-256-GCM 加密落库 PENDING、30s 冷却、重复注册拒绝）；confirm 动态码验证置 ENABLED；手写 RFC 6238 TOTP（hmac-sha1，±1 窗口，RFC 向量钉）；challenge/verify 半登录态（Redis 5min、3 次失败作废、通过复核用户状态）；disable 需 step-up TOTP；备份码 bcrypt 落库按批次换发；BFF mfa 代理面 + m_f_a 改名转发）。
- **已落（Phase 3 尾批续）**：剩余审计三面（data-access/permission 审计包 + policy-evaluation 权限包，枚举拼写映射双向）、软删除语义（user/role/tenant delete 置 deleted_at/deleted_by + 状态拨 OFF/DELETE——硬删除走回收站 purge）、回收站全流程（list 跨实体扫描 ILIKE 过滤（sys_tenants 无 tenant_id 列用 id 别名）、restore 清 deleted_at 并恢复状态、purge 硬删；BFF behaviors 逐方法手写处理 admin↔monitor 包不同型问题；gen-proxies 别名只为非全 hand 面发射）。
- **已落（Phase 3 尾批续二）**：会话管理面（BFF 直读 Redis 令牌族 `gwc:at/rt:<ct>:<uid>:<jti>`：list_my/all/user、revoke_my/other/any/user——会话视图从 jti/uid 装配；SCAN 全平台 + 按 uid 去重的管理面 list）、SSE :5601 hub（CMS sse.rs 移植：`/events` 端点 + broadcast hub；Bearer/`X-Token`/`?token=` 取令牌；`?stream=<userId>` 防 cross-user 订阅；空闲静默；跨用户 403 已验证）、渐进式验证码（`login_rate_limiter` Redis 计数 + captcha crate 产图；失败 ≥1 次后登录链校验 `X-Captcha-Id/Value` 头）、剩余可信任设备/consent 面（注册面未接——空列表即正确语义）。
- **已落（Phase 3 续——CMS 可抄面 + 手写面）**：ops 三域（task/api-token/login-policy——task 共享 periodic_tasks 的 sys_tasks 注册表）、internal_message 三面（消息/分类/收件人——CMS 移植适配：send 创建消息+收件人行、revoke 置 REVOKED、inbox/mark_read/mark_status 批量操作）、monitor_alert（core CRUD + evaluate 桩）、user_profile（get/update 转发 sys_users）。BFF 代理面扩至 28。
- **待落**：notification 五面（channel/rule/template/preference/notify——无 CMS 参考需手写，实体已建）、monitor_alert BFF 代理（core 已实现、代理生成因方法名映射复杂暂 SKIP）、tenant_config（export/import）、federation/risk/hook/invitation/password_policy/scim_token/directory_sync 协议级接缝（均 Unimplemented 桩）。
- **已落（Phase 3 收尾）**：periodic tasks（`periodic_tasks.rs`：sys_tasks 注册表启动种子 + tokio interval 循环 + 启用位每 tick 重读；内置 `oidc:auth-code-cleanup` / `audit:token-cleanup` / `dynamic_group_reconcile`（全组重算）/ `privilege_elevation_expire`（JIT 到期回收）四面；BFF periodic 面的开关台账 `iam:config:periodic_enabled` 为显式覆写，每 tick 热读——控制台 toggle 即时生效）。
- **已落（Phase 4——BFF 全量挂载，移植功能面收敛）**：
  - **权限四域（core）**：permission_policy（引擎定义 CRUD）、relation_tuple（CRUD + Check/BulkWrite/Export/ListUsersForObject）、privilege_elevation（JIT 审批状态机：Create 防重复/缺省 60min 上限 24h、Approve/Revoke/ListActiveForUser/Expire/SyncTemporaryRole，临时绑定 `sys_user_roles.source=JIT`）、dynamic_group（规则 JSON `{"match":"all|any","conditions":[...]}` 求值器（`dynamic_group_rule.rs`，字段别名/op 集/嵌套组 in_group_codes 经 DYNAMIC 绑定反查）+ Reconcile/ReconcileAll/Preview/ListGroupsForUser/ReconcileUser，成员落库 `source=DYNAMIC`）；
  - **SCIM 域（core）**：identity 包 ScimService——token 管理（sha256 落库、前缀展示、明文仅返回一次、VerifyScimToken 供 SCIM REST 验证）、provision target CRUD、SCIM 2.0 用户/组 CRUD（委托 sys_users/sys_org_units + sys_scim_external_ids 外部 ID 映射）、出向 push = 外部客户端接缝；
  - **认证补面（core）**：AuthenticationService.ListRiskEvents/ListHookDeliveries/ListOAuthConsents/RevokeOAuthConsent/SendInvitationMail（邮件=通道接缝记日志应答）、monitor ConsentService（我的授权应用）、UserCredentialService（凭据 CRUD + VerifyCredential/ChangeCredential/ResetCredential——reset 缺行按标识符建凭据行（邀请注册语义））；`user_profile_service` 正式注册；
  - **BFF 代理面至 44**：动态组四域/RiskEvent（转发 authentication.ListRiskEvents）/TenantConfig/UserProfile 直通；ScimToken/Federation/DirectorySync/MonitorAlertRule 全 hand（admin↔域包同名不同型逐字段搬运，behaviors.rs）；UserProfile 组合面（consent/close/password hand、头像/联系绑定 seam）；
  - **BFF-only 手写面 5（hand_faces.rs，Redis 台账——对齐 Go admin 的配置文件语义）**：hook（configs/toggle 台账 + deliveries 走 core + 引擎统计接缝）、invitation（`invite:<token>` 7 天 TTL、GETDEL 一次性消费；accept = core 建户 + 凭据明文直设；邮件面应答成功）、password_policy（`iam:config:password_policy`，min_length 缺省 8）、risk_policy（`iam:config:risk_policy`，缺省评分参数 + 非法值 400）、periodic_task（内置任务目录 + 开关台账）；
  - **会话 consent 面接线**：list/revoke 走 core ListOAuthConsents/RevokeOAuthConsent（此前空桩）；
  - **vendor 补丁二**：`rushwind-http-binding` 一并局部 vendor——glue 的 path-var 捕获按 `v{idx}` 位置回退（配套 gen-http 的路由模板位置化：`{data.id}`/`{id}` 在 matchit 同前缀同位置参数名必须一致，emit 统一改写 `v0/v1/...`，wire.path_vars 保留原始字段名给 binder）；
  - **tenant_config**：export（租户/角色/应用/身份源/组织/岗位快照；include_secrets=false 掩码 idp config）/import（事务化合并：角色按 code、应用按 client_id、身份源按 name upsert；dry_run 回滚只清点）；
  - **用户状态默认**：user create 缺省 NORMAL（空串会被登录链 active 门拦下）。
- **已落（Phase 5——authentication 域补全 + 引擎接线）**：
  - **注册自助链**：`verification_code.rs`（验证码缓存对齐参考 verification_code_cache.go：场景隔离 register/reset_password/email_bind/login_otp、6 位码 10 分钟 TTL、失败 5 次作废、同目标 60s 重发节流、同 IP 每小时 20 次上限；**次序=频控先行，命中不烧重发窗口**）；register_user（开放式）/register_by_code（邮箱占用预检 + uniqueUsername 撞名追加序号 + REGISTER_DEFAULT_ROLE_CODES 环境变量默认角色 + USERNAME/EMAIL 双凭据行）、send/reset_password_by_code、send/confirm_email_bind（operator 自助换绑）；
  - **OTP 登录**：send_login_otp_code（账号三定位：邮箱/手机/用户名）+ login_by_otp（码校验 → 状态闸 → resolve_authority → 铸对）；
  - **impersonate_user**：操作者闸 + 目标状态闸 + 铸对（管理台"以该用户身份进入"）；
  - **token 管理面**：block_token（target oneof token/jti + Duration TTL + blocked_until 应答）/unblock_token（bl 行删除）/revoke_token_by_id（对吊销）/validate_api_token（sha256 查表 + enabled/expires 闸 + scopes 透出）；
  - **锁定 core RPC**：get/unlock_login_lockout 直读 BFF login_rate_limiter 同键族（cms:login:fail:*）；
  - **风险事件写入**：登录链凭据失败（HIGH）/非激活账号尝试（MEDIUM）落 sys_risk_events（fail-open）；BFF with_operator 透传 x-forwarded-for；
  - **hook 分发引擎**：`hook_engine.rs`（读 admin 面配置台账 → ureq spawn_blocking 派发 → sys_hook_deliveries 台账含 error/duration_ms）；事件接线：user.created（user create/注册）、elevation.approved/revoked/expired、dynamic_group.reconciled；**验证：死端点配置 → deliveries 落失败行 + 连接错误原文**；
  - **密码策略执行接线**：`password_policy.rs`（core 读 admin 面写的 Redis 配置）接入 user create/update、credential create/change/reset、注册/重置全设密路径；
  - **周期任务 cron**：手写 5 段匹配器（`*`/`*/n`/列表/区间/步进），30s tick + 每任务分钟戳去重，registry 行 cron_spec 优先缺省 `*/5 * * * *`；
  - **BFF authentication 面**：9 桩转 core 转发（注册×2/OTP×2/重置×2/换绑×2/impersonate）；login/login_by_otp/impersonate 共用 `finish_login` 收口（锁定计数/审计/Cookie 对）；
  - **`scripts/e2e-test.sh` 沉淀**（替换 CMS 时代旧稿）：登录→注册链（码自 Redis 台账取）→OTP 链→密码策略执行→风险台账→impersonation，9 断言全过且可重复（code_prep 清节流键 + 每轮随机 X-Forwarded-For 防频控桶共享）。
- **运行时冒烟全绿**：登录链 → 动态组（建/列/查 {v0} 路由/preview/reconcile）→ permission-policies（{v0} 路由族）→ hooks（toggle/configs/deliveries 代理 + 引擎派发验证）→ 邀请全流程（create→公开 get→accept（GETDEL+建户+设密+状态 NORMAL）→复用 404）→ 邀请用户登录（密码验证通过、403 insufficient authority = sys:access_backend 门槛正确生效）→ SCIM tokens/targets → relation tuples（create/export；**注意** `GET /relation-tuples/check` 被影子分析标记 shadowed 不注册——框架 mux 一致性约定，静态段被同级 `{v0}` 参数路由吸收，Check 经 gRPC 可用）→ JIT 提权（create→approve→active→expires_at 落库）→ risk events → federation → profile（authorized-apps/改密）→ 周期任务台账 → **e2e-test.sh（9/9）**。
- **已落（Phase 6——业务闭环批次）**：
  - **MFA 登录强制闭环**：登录链 MFA 闸（注册 ENABLED TOTP → 不发令牌，`mfa:login:<op>` 挑战 5 分钟，响应仅 mfa_operation_id）；VerifyMfaChallenge 兑现（TOTP 校验/失败 3 次作废 → 状态复核 → 权威重解析 → 铸对 + 令牌族登记，session_token = access）；BFF mfa 面两桩转实转发（verify 免鉴权白名单）；
  - **管理员改密**：User 面路径参数 → behaviors 搬运 → 域 ResetCredential（AES 信封解包 + 策略校验 + 令牌吊销）；
  - **close_account 自助注销**：仅本人闸 → 软删 + CLOSED + 凭据停用 + 双族令牌吊销；
  - **改密/重置/删户全端踢出**：update 改密分支 / reset_password_by_code / change_credential / reset_credential / user delete 全部吊销旧令牌族；
  - **动态组增量重算**：user update 后 spawn ReconcileUser（属性变更即时生效，周期任务兜底）；
  - **hook 事件补全**：tenant.created / user.updated / user.deleted 接线（连同此前 5 类共 8 类）；
  - **重复 enroll 修复**：(tenant,uid,method) 唯一索引非 partial——软删行仍占位，重复注册改原行复用（update 而非删+插）；
  - **e2e-test.sh 扩至 14 断言全过**（MFA 全链路：密码→挑战→TOTP 计算确认→挑战兑现→令牌；protojson oneof 平铺 / 驼峰键名两种编码坑已在脚本内钉住）。
- **接缝（Unimplemented/空应答桩）**：SAML IdP、CAS、CIBA、Device Flow、SCIM 出向 push 与 REST server 面、LDAP Server/Directory Sync 引擎、RADIUS、WebAuthn/Passkey（start/complete passkey）、Federation authorize/callback 流、Risk 评分引擎执行端（写入端已落——策略配置面可读写、事件台账有数据，评分/拦截逻辑随引擎落域）、邮件/短信通道（验证码/邮件走 tracing 日志 + Redis，流程端到端可用但不出网）。trusted devices 注册面未接（空列表语义）。
