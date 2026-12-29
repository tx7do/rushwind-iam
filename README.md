# RushWind IAM · 疾风统一认证中心

**[go-wind-iam](https://github.com/tx7do/go-wind-iam) 的 Rust 复刻版**：go-wind 家族的独立统一认证中心（SSO），标准 OIDC / OAuth 2.0 协议、零适配接入。基座方法论对齐 [rushwind-cms](https://github.com/tx7do/rushwind-cms)——proto 契约驱动、构建期确定性生成、瘦 BFF 代理、黄金 DDL 引导。

> **移植进度**：基座脚手架 + 契约同步链 + 黄金 DDL（56 表）+ 14 个领域服务 + 登录链全链路 + 管理 BFF（19 代理面 + portal 聚合）+ **OIDC 协议面全流程**（Discovery/JWKS/authorize+PKCE/内置登录页/token 三 grant/userinfo 裁剪/logout+back-channel + applications 管理域）与 **Phase 3 前半**（菜单种子 61 条、api sync 收敛 + (path,method) RBAC 策略门 fail-closed、登录锁定/解锁、审计三域落库）已落地并全流程冒烟通过；TOTP MFA、SSE 等尾部项按 `backend/AGENTS.md` 的分期清单继续。

## 架构

```
HTTP/REST
  └─ admin-api    管理 BFF（REST :5600）──gRPC──┐
                                                ▼
                                  core-service（gRPC :7791）
                                    ├─ REST :7790（OIDC 协议面 + healthz/readyz）
                                    ├─ sea-orm → PostgreSQL
                                    └─ redis（令牌族/会话/验证码/MFA 挑战）
```

- **契约驱动**：`api/protos` 字节同步自 go-wind-iam（MANIFEST 校验门防手改），构建期生成 prost/pbjson 类型 + tonic gRPC 面 + admin BFF 的路由/绑定/trait/挂载面。
- **领域种子幂等**：权限组/权限点/角色+元数据/默认管理员按 code 收敛；租户管理员模板端点黑名单与 Go 侧 `TenantManagerDeniedApiPrefixes` 对齐。
- **认证链兼容**：登录密码 AES-128-CBC 信封（key 与 Go/前端一致）、bcrypt 落库、HS256 JWT（claims 同族）、Redis 令牌族 `gwc:at/rt/bl:`、HttpOnly refresh Cookie、verify-and-revoke 原子旋转。

## 快速开始

| 工具 | 版本 |
|------|------|
| Rust | stable（workspace `rust-version = 1.81`） |
| buf | 最新版（需在 PATH） |
| PostgreSQL / Redis | 12+ / 7+ |

```bash
cd backend
cargo build
cargo run -p core-service   # 先起：空库自动建表+种子；gRPC :7791 + 协议 REST :7790
cargo run -p admin-api      # 管理 BFF :5600
```

配置为内嵌 YAML + 环境变量覆盖（`RUSHWIND_DATABASE_SOURCE` / `RUSHWIND_REDIS_ADDR` / `RUSHWIND_REDIS_PASSWORD` / `jwt_signing_key`），详见 [backend/AGENTS.md](backend/AGENTS.md)。

## License

MIT
