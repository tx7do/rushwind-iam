# RushWind IAM

RushWind 家族的独立统一认证中心（SSO）：标准 OIDC / OAuth 2.0 协议、零适配接入，与 go-wind 生态线上兼容。基座方法论对齐 [rushwind-cms](https://github.com/tx7do/rushwind-cms)：proto 契约驱动 + 构建期生成路由/绑定/trait + 瘦 BFF 代理 + 黄金 DDL 引导。

- 后端规范单一事实源：[backend/AGENTS.md](backend/AGENTS.md)
- 契约源：`go-wind-iam`（`backend/api/sync-protos.sh` 字节同步 + MANIFEST 校验门）

## 快速开始（backend）

```bash
cd backend
cargo build                       # buf 需在 PATH
cargo run -p core-service         # gRPC :7791 + OIDC 协议 REST :7790（空库自动建表+种子）
cargo run -p admin-api            # 管理 BFF :5600
```

依赖：PostgreSQL 12+ / Redis 7+（`RUSHWIND_DATABASE_SOURCE` / `RUSHWIND_REDIS_ADDR` / `RUSHWIND_REDIS_PASSWORD` 环境变量覆盖内嵌默认）。默认管理员 `admin`（种子密码 `Abcd@1234`，登录走 AES-128-CBC 信封）。

## 门禁

```bash
cargo test --workspace
bash backend/api/sync-protos.sh --check
cargo fmt -p proto -p auth -p store -p oidc -p core-service -p admin-api -- --check
cargo clippy --workspace --all-targets -- -D warnings
```
