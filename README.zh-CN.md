<div align="center">

<img src="docs/brand/rushwind-icon.svg" width="120" alt="RushWind IAM" />

# RushWind IAM · 疾风统一认证中心

**RushWind 家族的独立统一认证中心（SSO）：标准 OIDC / OAuth 2.0 协议、零适配接入**

[![License](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.81+-DEA584?logo=rust)](https://www.rust-lang.org/)
[![OIDC](https://img.shields.io/badge/OpenID%20Connect-1.0-blue)](https://openid.net/developers/how-connect-works/)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-12+-336791?logo=postgresql)](https://www.postgresql.org/)
[![Redis](https://img.shields.io/badge/Redis-7+-DC382D?logo=redis)](https://redis.io/)
[![last commit](https://img.shields.io/github/last-commit/tx7do/rushwind-iam?label=last%20commit&color=8A8A2E)](https://github.com/tx7do/rushwind-iam/commits)
[![PRs Welcome](https://img.shields.io/badge/PRs-Welcome-2EA043)](https://github.com/tx7do/rushwind-iam/pulls)
[![codecov](https://codecov.io/gh/tx7do/rushwind-iam/graph/badge.svg?token=DS865DBOD5)](https://codecov.io/gh/tx7do/rushwind-iam)

[English](./README.md) | **中文** | [日本語](./README.ja-JP.md)

</div>

---

## 30 秒看懂架构

```text
HTTP/REST
  └─ admin-api    管理 BFF ── REST :5600 · SSE :5601 /events ──gRPC──┐
                                                                      ▼
                                                      core-service ── gRPC :7791
                                                        ├─ REST :7790（OIDC 协议面 + healthz/readyz）
                                                        ├─ sea-orm → PostgreSQL（56 表）
                                                        └─ Redis（令牌族/会话/验证码/MFA 挑战）
```

四件事带走：**proto 契约**是唯一事实源（字节同步自 go-wind-iam，MANIFEST 校验门守护）；**BFF 是瘦的**——生成器产出的 pass-through，永不碰数据库；**全部领域逻辑与持久化都在 core-service**；**OIDC 协议面**手挂在 core 的 REST（:7790），镜像 Go 参照系 protocol_server 的"不走生成"决策。基座方法论对齐 [rushwind-cms](https://github.com/tx7do/rushwind-cms)：契约驱动、构建期确定性生成、瘦 BFF 代理、黄金 DDL 引导。

---

## 亮点

- **与 go-wind 生态线上兼容**：契约保持字节一致（MANIFEST 门）、登录密码走同一把 AES-128-CBC 信封、JWT claims 同族、Redis 令牌族布局（`gwc:at/rt/bl:`）同构——存量前端与调用方零改动继续用
- **契约驱动，零手写路由**：路由表 / 绑定计划 / 服务 trait / 挂载胶水全部由契约在构建期确定性生成；BFF 的 51 个代理面是一张生成的 pass-through 表——51/51 契约面全量挂载
- **OIDC / OAuth 2.0 协议面全流程**：Discovery / JWKS、authorize 强制 PKCE + 重定向白名单、内置服务端渲染登录页、三种 token grant（authorization_code+PKCE / refresh_token 旋转 / client_credentials M2M）、userinfo 按 scope 裁剪、logout 附 back-channel 通知
- **黄金 DDL 引导**：56 表 `schema.sql` 是 entity 唯一事实源；空库首次启动自动建表 + 幂等种子（权限组 5 / 权限点 5 / 角色 3 + 元数据 / 默认管理员 / 菜单 61 条）
- **细粒度授权**：fail-closed 的 `(path, method)` RBAC 策略门（不引 OPA 运行时——自建匹配器 + 热更新）、permission policies、relation tuples（Check / BulkWrite / Export）、JIT 提权审批状态机、动态组规则求值器 + 调和器
- **完整的凭据与自助套件**：验证码注册 / 密码重置 / 邮箱换绑、OTP 登录、impersonation、token 封禁 / 解封 / 吊销 / 校验、TOTP MFA（手写 RFC 6238、备份码）、登录锁定 + 渐进式验证码、密码策略接入全部设密路径
- **SCIM 2.0 + 出向 hook 引擎**：SCIM 令牌管理、provision targets、对身份表的用户/组供给；webhook 派发引擎带投递台账（`sys_hook_deliveries`）
- **冒烟可证**：`scripts/oidc-smoke.sh`（10 节 OIDC 全流程验收）与 `scripts/e2e-test.sh`（9 条可重复端到端断言）双双全绿

### 为什么保持契约字节一致

**因为要的就是即插即用——不是发明一门新方言。** 基于 go-wind IAM 契约构建的前端、集成与运维经验全部继续适用：同样的路由、同样的错误信封、同样的密码信封、同样的令牌语义。选 RushWind IAM，调用侧不需要迁移任何东西。

---

## 从这里开始

- **要参与后端开发**（人或 AI 编码代理）：[backend/AGENTS.md](./backend/AGENTS.md) 是单一事实源——拓扑、分层规约、认证链、配置、生成器与接缝清单都在里面。
- **想先跑起来**：看下面的[快速开始](#快速开始)，然后跑两个冒烟套件。

---

## 仓库

| 平台 | 地址 |
|------|------|
| GitHub | <https://github.com/tx7do/rushwind-iam> |

---

## 快速开始

### 环境要求

| 工具 | 版本 |
|------|------|
| Rust | stable（workspace `rust-version = 1.81`） |
| buf | 最新版，**必须在 PATH**（proto crate 的 `build.rs` 要调它）：`curl -fsSL https://buf.build/install.sh \| sh`，或从 [GitHub releases](https://github.com/bufbuild/buf/releases) 拿单文件 |
| PostgreSQL | 12+ |
| Redis | 7+ |
| bash + jq + openssl | 跑冒烟套件用（Windows 建议 Git Bash；e2e 还要进 Redis 容器读验证码） |

### 起本地中间件

```shell
docker run -d --name rw-iam-pg    -p 5432:5432 -e POSTGRES_PASSWORD='*Abcd123456' -e POSTGRES_DB=gw_iam postgres:16
docker run -d --name rw-iam-redis -p 6379:6379 redis:7 redis-server --requirepass '*Abcd123456'
```

凭据与内嵌 yaml 默认逐字一致，所以下面的覆盖只带地址这份新信息（yaml 默认用的是容器主机名 `postgres` / `redis`）。Redis 的 `--requirepass` 不可省：配置带密码，无密码 Redis 会答 WRONGPASS/NOAUTH。

### 后端启动

> 配置为内嵌 YAML + 环境变量覆盖。空库时 core-service 自动引导：黄金 DDL（56 表）+ 字典/i18n 种子 + 领域种子（按 code 幂等）——**先起 core-service，BFF 依赖它的 gRPC**。

```shell
cd backend

export RUSHWIND_DATABASE_SOURCE="postgres://postgres:*Abcd123456@127.0.0.1:5432/gw_iam?sslmode=disable"
export RUSHWIND_REDIS_ADDR="127.0.0.1:6379"
export RUSHWIND_REDIS_PASSWORD="*Abcd123456"
export OIDC_ISSUER="http://127.0.0.1:7790"    # 不配置 = OIDC 协议面不装配

cargo run -p core-service   # 先起这个：gRPC :7791 + 协议 REST :7790（空库自动建表+种子）
cargo run -p admin-api      # 管理 BFF：REST :5600 + SSE :5601 /events（CORE_GRPC_ADDR 默认 http://127.0.0.1:7791）
```

- 完整环境变量清单（`jwt_signing_key` / `OIDC_SIGNING_KEY_FILE` / `CORE_GRPC_ADDR` / `RUST_LOG` …）见 [backend/AGENTS.md](./backend/AGENTS.md)
- 签名密钥是**演示密钥**：HS256 的 `jwt_signing_key` 默认值与内置 OIDC devkey（未配 `OIDC_SIGNING_KEY_FILE` 时带告警启用）随源码分发、无保密性——生产部署前必须两把都换

### 验证后端

```shell
# core 存活（恒挂载）
curl -s http://127.0.0.1:7790/healthz

# 无令牌打被门禁路由 → 统一四字段错误信封（code / reason / message / metadata）
curl -s http://127.0.0.1:5600/admin/v1/users

# 管理员登录——密码走 AES-128-CBC 信封
# （"Abcd@1234" 用家族演示密钥信封化 = 5iATn4qtWi3ej5hNxxBcEA==）
curl -s -X POST http://127.0.0.1:5600/admin/v1/login \
     -H 'Content-Type: application/json' \
     -d '{"username":"admin","password":"5iATn4qtWi3ej5hNxxBcEA=="}'

# OIDC discovery（需已配 OIDC_ISSUER）
curl -s http://127.0.0.1:7790/.well-known/openid-configuration
```

种子管理员为 **`admin` / `Abcd@1234`**，绑定 `platform:admin` 角色；登录还要求持 `sys:access_backend` 权限——造测试用户不带它会得到 403。

### 契约同步

proto 契约由脚本从上游 go-wind-iam 契约源同步，MANIFEST 校验和门守护：

```shell
bash backend/api/sync-protos.sh          # 同步 protos 并重建 MANIFEST
bash backend/api/sync-protos.sh --check  # 校验门（与 CI 同款）
```

**禁止手改** `backend/api/protos/`——契约演进在 go-wind-iam 源仓做，然后回来重新同步。

### 冒烟套件

```shell
cd backend
bash scripts/oidc-smoke.sh   # 10 节 OIDC 验收：Discovery/JWKS → authorize+PKCE → 内置登录页 → token grants → 重放拒绝 → userinfo → refresh 旋转 → M2M → secret reset
bash scripts/e2e-test.sh     # 登录 → 注册链（验证码自 Redis 取）→ OTP 登录 → 密码策略 → 风险台账 → impersonation（9 条可重复断言）
```

`e2e-test.sh` 经 `REDIS_CONTAINER` 识别 Redis 容器名（默认 `redis-server`），验证码从 Redis 读——邮件/短信通道是外部接缝，验证码走 tracing + Redis。

### 质量门禁

```shell
cd backend
cargo test --workspace
bash api/sync-protos.sh --check
cargo fmt -p proto -p auth -p store -p oidc -p core-service -p admin-api -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

---

## 技术栈

<table>
<tr><th>层</th><th>技术</th></tr>
<tr><td><strong>后端框架</strong></td><td><code>Rust</code>（edition 2021 / MSRV 1.81）· <code>RushWind</code> 框架（git rev 钉定）· <code>tokio</code></td></tr>
<tr><td><strong>契约管线</strong></td><td><code>Protobuf</code> · <code>buf</code>（选项字节保真）· <code>prost 0.14 / pbjson 0.9</code>（protojson 兼容：64 位整数以字符串编解码、EmitUnpopulated）· <code>tonic</code> gRPC 面</td></tr>
<tr><td><strong>存储</strong></td><td><code>SeaORM 2.0</code> · <code>PostgreSQL 12+</code> · <code>Redis 7+</code>（令牌族/会话/验证码/MFA 挑战/配置台账）</td></tr>
<tr><td><strong>认证</strong></td><td><code>JWT HS256</code>（rushwind-authn-jwt）· <code>opaque refresh</code>（Redis verify-and-revoke 旋转）· <code>(path, method) RBAC</code> 策略匹配器（fail-closed，不引 OPA 运行时）</td></tr>
<tr><td><strong>OIDC</strong></td><td>自研 <code>crates/oidc</code>：RS256 紧凑 JWT / JWKS / PKCE / Discovery / logout token（<code>rsa + sha2 + pkcs8</code>，RFC 7636 官方向量钉定）</td></tr>
<tr><td><strong>密码学</strong></td><td><code>bcrypt</code>（口令哈希）· <code>AES-128-CBC</code>（登录信封）· <code>AES-256-GCM</code>（TOTP secret 落库）· <code>sha256</code>（client / SCIM 密钥）</td></tr>
<tr><td><strong>实时</strong></td><td><code>SSE</code> hub（:5601 <code>/events</code>，按用户校验流归属）</td></tr>
<tr><td><strong>生成器</strong></td><td><code>gen-entities.py</code>（黄金 DDL → entity 树）· <code>gen-repos.py</code>（域规格 → repo 四件套）· <code>gen-proxies.py</code>（BFF trait → 代理表）· <code>gen-menus-seed.py</code>（Go DefaultMenus → 菜单种子）</td></tr>
<tr><td><strong>质量门禁</strong></td><td><code>cargo fmt / clippy / test</code>（fmt 按包清单）· 契约同步门（<code>MANIFEST.sha256</code>）· 冒烟套件（<code>oidc-smoke.sh</code> / <code>e2e-test.sh</code>）</td></tr>
</table>

---

## 安全模型

| 关注点 | 实现 |
|------|-----|
| **口令处理** | 前端密码走 AES-128-CBC 信封（与 Go/前端同 key），落库 bcrypt；凭据未命中恒走 dummy 等时化——存在性不经时序泄漏 |
| **令牌** | HS256 access JWT + opaque 64-hex refresh；Redis 令牌族 `gwc:at/rt/bl:<ct>:<uid>:<jti>`；刷新走原子 verify-and-revoke Lua 旋转（旧对即死、重放拒绝）；refresh Cookie 为 HttpOnly 且 Path 收窄到刷新端点 |
| **OIDC 协议** | 强制 PKCE、重定向 URI 白名单精确匹配、open-redirect 防线；client secret sha256 落库、明文仅返回一次（`secret:reset` 立即失效旧密钥）；refresh 旋转永不放大 scope |
| **MFA** | TOTP 注册（start → confirm）、challenge/verify 半登录态（Redis、5 分钟、3 次失败作废）、disable 需 step-up TOTP、备份码按批次 bcrypt 换发；TOTP secret AES-256-GCM 加密落库 |
| **暴力破解** | IP + 用户名双维度登录锁定（5 次 / 15 分钟）带管理端解锁 RPC；首次失败即触发渐进式验证码（`X-Captcha-Id` / `X-Captcha-Value`） |
| **访问控制** | `(path, method)` RBAC 策略门、fail-closed：快照自 core 拉取，启动装载 + 角色变更热更新；模板权限端点给 `platform:admin` 绑全集、租户管理员模板绑全集 − 端点黑名单（对齐 Go `TenantManagerDeniedApiPrefixes`） |
| **审计** | 六个审计域（api / login / operation / data-access / permission / policy-evaluation），BFF fire-and-forget 写入；操作者归因取自 bearer payload；缺 `X-Request-ID` 时生成 UUID 补位 |
| **风险** | 登录凭据失败（HIGH）与非激活账号尝试（MEDIUM）落 `sys_risk_events`（fail-open）；评分/拦截引擎端为已声明接缝 |
| **登录门槛** | 后端登录一律要求 `sys:access_backend` 权限——凭据正确也不放行 |

> **注意**：签名密钥（`jwt_signing_key`、OIDC devkey）是随源码分发的演示值，任何真实部署前两把都要换。

---

## 功能面

> 51 个 BFF 契约面全部挂载；下文按面描述的是今天真实落地的行为。已声明接缝见[当前状态](#当前状态)。

### 身份与组织

| 功能 | 说明 |
|------|-----|
| 用户 | 用户域 + 凭据（create / change / reset——reset 对缺行按标识符建凭据行，即邀请注册语义），默认状态 NORMAL，软删除（状态拨 DELETE、`deleted_at` 落值） |
| 租户 | 租户域 + 租户管理员模板（端点黑名单对齐 Go 侧）；租户配置 **export**（租户/角色/应用/身份源/组织/岗位快照，`include_secrets=false` 掩码 idp 配置）与 **import**（事务化合并：角色按 code、应用按 client_id、身份源按 name；`dry_run` 只清点并回滚） |
| 回收站 | 跨实体回收站：list 带 ILIKE 过滤、restore（清 `deleted_at`、恢复状态）、purge（硬删） |
| 组织/岗位/语言/字典 | 组织单元、岗位、语言与字典类型+条目走共享契约面 |
| 菜单 | 自 Go `DefaultMenus` 种子 61 条；admin portal 聚合 `routes` / `perm-codes` / `initial-context` 用实树 |
| 应用 | OIDC client 管理：`client_id` = slug + 随机后缀、secret sha256 落库且明文仅一次、`secret:reset` 立即失效旧密钥、`client_id` 不可改 |
| 邀请 | 邀请令牌（`invite:<token>`，7 天 TTL，GETDEL 一次性消费）；accept 建户 + 明文设凭据 + 激活账号；邮件应答恒成功（通道接缝记日志） |

### 认证与会话

| 功能 | 说明 |
|------|-----|
| 登录链 | 密码登录（AES 信封 → bcrypt，grant 钉扎、refresh 键语义）、OTP 登录（账号按邮箱/手机/用户名三定位）、impersonation（操作者闸 + 目标状态闸）——共用一个 `finish_login` 收口：锁定计数、审计写入、refresh Cookie 对 |
| 注册自助 | 开放式注册与验证码注册（邮箱占用预检、撞名追加序号、`REGISTER_DEFAULT_ROLE_CODES` 默认角色、USERNAME/EMAIL 双凭据行）；验证码重置密码；自助邮箱换绑（confirm 验码） |
| 验证码 | 场景隔离（register / reset_password / email_bind / login_otp）：6 位、10 分钟 TTL、失败 5 次作废、60 秒重发节流、同 IP 每小时 20 次；频控先行——命中不烧重发窗口 |
| 锁定与验证码 | IP + 用户名锁定（5 次 / 15 分钟）带 get/unlock RPC；首次失败起强制渐进式验证码 |
| TOTP MFA | 注册（base32 secret + otpauth URL，加密落库 PENDING，30 秒冷却）、confirm、challenge/verify、step-up disable、备份码按批次换发；BFF 代理面齐备 |
| 会话 | 在线会话视图与吊销直接从 Redis 令牌族装配（`list/revoke` × my / all / user / others）；我的 OAuth 授权应用（list / revoke） |
| Token 管理 | `block_token`（token 或 jti，TTL，应答 `blocked_until`）、`unblock_token`、`revoke_token_by_id`（对吊销）、`validate_api_token`（sha256 查表 + enabled/expiry 闸 + scopes） |
| 密码策略 | Redis 配置面（`min_length` 缺省 8），接入 user create/update、credential create/change/reset 与全部注册/重置设密路径 |
| 个人资料 | `get` / `update` 资料、改密、授权应用面（consent / close） |

### OIDC / OAuth 2.0 协议面（core REST :7790）

| 功能 | 说明 |
|------|-----|
| Discovery 与 JWKS | `/.well-known/openid-configuration` + JWKS；支持上一把签名密钥文件做轮换 |
| Authorize | 重定向白名单精确匹配、强制 PKCE、open-redirect 防线 |
| 内置登录页 | 服务端渲染 HTML——零前端部署即可走通参照流程 |
| Token grants | `authorization_code` + PKCE、`refresh_token`（旋转、重放拒绝、scope 永不放大）、`client_credentials`（M2M） |
| Userinfo 与 logout | Userinfo 按 scope 裁剪；logout 清会话并 fire-and-forget 发 back-channel logout |
| 浏览器会话 | `iam_session` Cookie（8 小时），会话名下 refresh 登记随踢出连带吊销；refresh 登记 8 小时 |
| 卫生 | `oidc:auth-code-cleanup` 周期任务清扫过期授权码 |

### 细粒度授权

| 功能 | 说明 |
|------|-----|
| RBAC 策略门 | 按 `(path, method)` 对 角色→端点策略快照 匹配（段级模板），fail-closed，角色 sync 后热更新；不引 OPA 运行时 |
| Permission policies | 引擎定义 CRUD（ReBAC 风格策略） |
| Relation tuples | CRUD + Check / BulkWrite / Export / ListUsersForObject |
| JIT 提权 | 申请 → 审批 → 生效状态机（防重复、缺省 60 分钟、上限 24 小时）：`Approve` / `Revoke` / `ListActiveForUser` / `Expire` / `SyncTemporaryRole`；临时绑定落 `source=JIT`，到期由周期任务回收 |
| 动态组 | 规则 JSON（`{"match":"all|any","conditions":[...]}`）求值，字段别名与嵌套 `in_group_codes` 经 DYNAMIC 绑定反查；Reconcile / ReconcileAll / Preview / ListGroupsForUser / ReconcileUser；成员行落 `source=DYNAMIC` |

### SCIM 与身份联邦

| 功能 | 说明 |
|------|-----|
| SCIM 令牌 | sha256 落库 + 前缀展示、明文仅一次、对外暴露 `VerifyScimToken` 供 SCIM REST 前端验证 |
| Provision targets | 出向供给目标 CRUD |
| SCIM 2.0 用户/组 | 用户/组供给委托 `sys_users` / `sys_org_units`，外部 ID 映射走 `sys_scim_external_ids` |
| 联邦 | 身份源域在契约级落地；authorize/callback 流为已声明接缝 |

### 消息、通知、审计与运维

| 功能 | 说明 |
|------|-----|
| 站内消息 | 消息 CRUD + 发送（扇出收件人行）+ 撤回（置 REVOKED）、收件箱读/状态批量操作与计数 |
| 通知渠道 | 渠道 CRUD + 测试发送（`send_test` / `send_test_email`）；投递台账 list/get |
| 通知模板 | 模板 CRUD + 试渲染（`render_notification_template`） |
| 通知偏好 | 我的偏好（get / update）与我的分类 |
| 监控告警 | 告警规则 CRUD；`evaluate` 为桩，等引擎端 |
| 审计日志 | 六域，core create/list/get + BFF fire-and-forget 写层 |
| 周期任务 | `sys_tasks` 注册表启动种子、手写 5 段 cron 匹配器（`*` / `*/n` / 列表 / 区间 / 步进）、30 秒 tick + 分钟戳去重；任务启用位每 tick 热读——控制台开关即时生效；内置：`oidc:auth-code-cleanup`、`audit:token-cleanup`、`dynamic_group_reconcile`、`privilege_elevation_expire` |
| Hooks | 出向 webhook 引擎：配置台账 → 派发（spawn-blocking HTTP）→ `sys_hook_deliveries`（错误原文 + 耗时）；已接线 `user.created`、`elevation.approved/revoked/expired`、`dynamic_group.reconciled` |
| API token 与登录策略 | 机器 token 校验面；登录策略配置面 |
| 健康 | 协议 REST（:7790）挂 `healthz` / `readyz` |

---

## 项目结构

```text
rushwind-iam/
└── backend/
    ├── api/                          # 契约层（无业务逻辑）
    │   ├── protos/                   #   ★ proto 快照——字节冻结，MANIFEST.sha256 校验门，禁止手改
    │   │   └── <domain>/service/v1/  #   13 个契约域 + admin BFF 面
    │   ├── buf.yaml / buf.lock       #   buf 工作区（与 Go IAM 同源，deps 钉定 commit）
    │   ├── MANIFEST.sha256           #   契约清单门（防手改）
    │   └── sync-protos.sh            #   契约同步 / --check 校验门（源：go-wind-iam）
    ├── crates/
    │   ├── proto/                    # 契约 crate：build.rs 管线 + auth_free.rs 免鉴权白名单（语料门）
    │   ├── store/                    # 共享数据层：entities（生成，56 表）/ paging / bootstrap / auth / crypto
    │   ├── auth/                     # HS256 鉴权门 crate（四字段错误信封）
    │   └── oidc/                     # OIDC 纯库：discovery / keys / pkce / token / devkey
    ├── vendor/                       # 框架局部补丁（rushwind-gen-http / rushwind-http-binding）——上游合并后撤除
    ├── services/
    │   ├── core-service/src/
    │   │   ├── server/               #   ★ tonic registry（一域一条 add_service）+ protocol.rs（OIDC REST :7790）
    │   │   ├── service/              #   业务逻辑，一文件一服务（+ seed.rs / verification_code.rs / hook_engine.rs / periodic_tasks.rs / password_policy.rs / dynamic_group_rule.rs）
    │   │   ├── data/                 #   仓储层（生成四件套，C: ConnectionTrait 泛型）
    │   │   └── token.rs              #   Redis 令牌族 + Lua 旋转
    │   └── admin-api/src/
    │       ├── server/rest.rs        #   REST 路由包（mount_services!）
    │       ├── services/proxies.rs   #   生成的 pass-through 代理表（51 面）
    │       ├── services/             #   手写面：authentication.rs / admin_portal.rs / hand_faces.rs / behaviors.rs
    │       └── token.rs              #   HttpOnly refresh Cookie 对
    ├── scripts/                      # gen-entities.py / gen-repos.py / gen-proxies.py / gen-menus-seed.py / normalize-schema.py + oidc-smoke.sh / e2e-test.sh
    └── sql/
        ├── schema.sql                # ★ 黄金 DDL（56 表）——entity 事实源
        └── seed.sql                  # 字典 / i18n（对齐 Go default-data.sql）
```

归属一句话：**`api/protos/`、proto 生成面、`store::entities`、repo 四件套、`proxies.rs` 都是生成产物——禁止手改；你写的一切住在 core 的 `service/`、BFF 手写面、`crates/oidc` 与手挂的协议 REST 里。**

---

## 架构

### 契约驱动的生成链

```text
go-wind-iam                        上游契约源
        │  bash api/sync-protos.sh（字节同步 + MANIFEST.sha256 门）
        ▼
backend/api/protos/                13 个契约域 + admin BFF 面（字节冻结快照）
        │  一个 buf 工作区编译一份带注解 descriptor
        ▼
crates/proto（build.rs，构建期）
        ├── prost / pbjson 类型（protojson 兼容编解码，契约语料测试钉定）
        ├── tonic gRPC server + client 面
        └── admin BFF 面：路由表 / 绑定计划 / 服务 trait / 挂载胶水
        ▼
services/core-service              手写业务实现挂上生成的 trait
services/admin-api                 生成的 proxies.rs 直通 + 手写面（登录收口、聚合面、配置台账）
```

BFF proto 直接 import 领域消息，代理方法同名同型——转发零映射。免鉴权端点在契约里声明（`auth_free.rs`，与 Go `AddWhiteList` 逐项对齐，语料测试双向钉死）。

### 一个请求的路径

```text
browser → BFF edge（带凭据 CORS / 请求预算）
        → 鉴权门（HS256 验签；RefreshToken 刻意不免鉴权——前端主动刷新）
        → 生成 handler → proxies.rs 直通（操作者/租户元数据经 x-user-id / x-tenant-id；x-forwarded-for 透传）
        → core-service service 层（context 提取优先 x-md-global-tenant-id）→ repo 层 → PostgreSQL / Redis
```

OIDC 协议流量完全不走 BFF：browser → core :7790 协议 REST → Redis 会话/令牌存储。

### 一个生命周期，四种传输

| 通道 | 端口 | 用途 |
|------|------|------|
| REST（admin BFF） | :5600 | 管理面全部表面（51 面） |
| SSE（admin BFF） | :5601 `/events` | 服务端推送；令牌经 Bearer / `X-Token` / `?token=`，`?stream=<userId>` 防跨用户订阅 |
| REST（OIDC 协议） | :7790 | Discovery / JWKS / authorize / token / userinfo / logout + 内置登录页 + healthz/readyz |
| gRPC（内部） | :7791 | BFF 转发的领域面——永不外暴 |

### 生成 vs 手写

| 位置 | 产物来源 | 可手改 |
|------|---------|-------|
| `backend/api/protos/**` | `sync-protos.sh` 自 go-wind-iam（MANIFEST 门） | ❌ 改源后重新同步 |
| `crates/proto` 生成面 | 构建期 `build.rs`（需 buf 在 PATH） | ❌ |
| `crates/store/src/entities` | `scripts/gen-entities.py` 自黄金 DDL | ❌ |
| `crates/store` repo 四件套 | `scripts/gen-repos.py` | ❌ |
| `services/admin-api/src/services/proxies.rs` | `scripts/gen-proxies.py` | ❌ |
| `sql/schema.sql` | Go 侧迁移的 pg_dump 归一格式 | ✅ schema 事实源——改后重生成 entity |
| core `service/**` | 生成 trait 上的手写业务逻辑 | ✅ |
| BFF 手写面（`authentication.rs` / `admin_portal.rs` / `hand_faces.rs` / `behaviors.rs`） | 手写 BFF 关注点（登录收口 / portal 聚合 / 配置台账 / 包形桥接） | ✅ |
| core 协议 REST（`server/protocol.rs`） | 手挂路由，镜像 Go `protocol_server.go` | ✅ 仅限 OIDC 规范路径 |
| `backend/vendor/**` | `rushwind-gen-http` / `rushwind-http-binding` 局部补丁（`{data.id}` 路由模板位置化） | 临时——上游合并后撤除 |

---

## 当前状态

**已落地**（Phase 0–5：全量功能面 + authentication 域补全）

- 契约管线：proto 字节同步（MANIFEST 门）→ 带注解 descriptor → 构建期生成路由 / trait / 挂载 / 代理；黄金 DDL 56 表 + 幂等引导 + 种子
- 两服务拓扑：admin BFF（REST :5600 + SSE :5601）→ core（gRPC :7791 + OIDC 协议 REST :7790），51/51 BFF 契约面挂载
- OIDC 协议流端到端（Discovery → authorize+PKCE → 登录页 → grants → userinfo → logout+back-channel），applications 管理与浏览器会话齐备
- 认证套件：注册 / 验证码 / 密码重置 / 邮箱换绑 / OTP 登录 / impersonation / token 管理 / TOTP MFA / 锁定+验证码 / 密码策略执行 / 风险事件写入
- 细粒度授权：RBAC 策略门（fail-closed）、permission policies、relation tuples、JIT 提权、动态组
- SCIM（tokens / targets / users / groups）、租户配置 export/import、邀请、回收站、站内消息、通知渠道/模板/偏好、六域审计、带 cron 匹配器的周期任务、hook 派发引擎
- 冒烟全绿：`oidc-smoke.sh`（10 节）与 `e2e-test.sh`（9 断言），双双可重复

**已声明接缝**（Unimplemented / 桩——扩展面）

- 协议级：SAML IdP、CAS、CIBA、Device Flow、WebAuthn/Passkey、Federation authorize/callback、SCIM 出向 push 与 SCIM REST server 面、LDAP Server / Directory Sync 引擎、RADIUS
- 引擎：风险评分/拦截执行端（写入端与策略配置面已落）、监控告警 evaluate
- 通道：邮件/短信出站（验证码与邮件走 tracing + Redis；流程端到端可用但不出网）；trusted devices 注册面（空列表即正确语义）
- 静态脱敏：契约带 `redact.v3` 注解，框架 plan-builder 只认 `redact` v1——等框架支持 v3 后接线

---

## 相关项目

- **[go-wind-iam](https://github.com/tx7do/go-wind-iam)** —— Go/Kratos 参照实现，本仓契约的字节同步源
- **[rushwind](https://github.com/tx7do/rushwind)** —— RushWind 框架 monorepo：gen-http / http-binding / authn / transport-axum 等 crate 与审批流引擎核心
- **[rushwind-cms](https://github.com/tx7do/rushwind-cms)** —— 本仓对齐方法论的基础脚手架
- **[rushwind-admin](https://github.com/tx7do/rushwind-admin)** / **[rushwind-shop](https://github.com/tx7do/rushwind-shop)** / **[rushwind-toolkit](https://github.com/tx7do/rushwind-toolkit)** —— RushWind 家族兄弟项目
- **[rust-utils](https://github.com/tx7do/rust-utils)** —— Rust 工具库

---

## 社区与贡献

欢迎向 RushWind IAM 贡献。动手前先读 [backend/AGENTS.md](./backend/AGENTS.md)——后端规范是分层规约、契约工作流与生成器链的单一事实源。缺陷报告、功能建议与使用问题走 [Issues](../../issues)。

---

## 联系方式

- 微信：`yang_lin_bo`（备注：`rushwind-iam`）

## 鸣谢

[![JetBrains](https://resources.jetbrains.com/storage/products/company/brand/logos/jb_beam.svg)](https://jb.gg/OpenSource)

感谢 JetBrains 提供免费的开源许可证。

## Star History

<a href="https://www.star-history.com/?repos=tx7do%2Frushwind-iam&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=tx7do%2Frushwind-iam&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=tx7do%2Frushwind-iam&type=date&theme=light&legend=top-left" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=tx7do%2Frushwind-iam&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

**「其疾如風。」** —— 孙子，《孙子兵法》

</div>
