# RushWind IAM

[English](./README.md) | [中文](./README.zh-CN.md)

**A Rust port of [go-wind-iam](https://github.com/tx7do/go-wind-iam)** — the standalone unified authentication center (SSO) of the go-wind family: standard OIDC / OAuth 2.0 protocol with zero-adaptor integration. Base methodology aligned with [rushwind-cms](https://github.com/tx7do/rushwind-cms): proto-contract driven, deterministic build-time generation, thin BFF proxies, golden-DDL bootstrap.

> **Porting status**: the full functional port plus the authentication-domain completion has landed (2026-12-30) — 51/51 admin-BFF contract surfaces; registration / OTP login / impersonation / token management all work end to end; `e2e-test.sh` passes 9/9.

## Architecture

```
HTTP/REST
  └─ admin-api    Admin BFF (REST :5600) ──gRPC──┐
                                                  ▼
                                   core-service (gRPC :7791)
                                     ├─ REST :7790 (OIDC protocol surface + healthz/readyz)
                                     ├─ sea-orm → PostgreSQL
                                     └─ redis (token families / sessions / OTP codes / MFA challenges)
```

- **Contract-driven**: `api/protos` is byte-synced from go-wind-iam (a MANIFEST verification gate prevents hand edits); the build generates prost/pbjson types + tonic gRPC surfaces + the admin BFF's routes / bindings / traits / mount glue.
- **Idempotent domain seeds**: permission groups / permission points / roles + metadata / default admin converge by code; the tenant-admin template endpoint blocklist mirrors the Go side's `TenantManagerDeniedApiPrefixes`.
- **Compatible authentication chain**: login password AES-128-CBC envelope (key identical to Go/frontend), bcrypt storage, HS256 JWT (same claims family), Redis token families `gwc:at/rt/bl:`, HttpOnly refresh cookie, atomic verify-and-revoke rotation.

## Quick Start

| Tool | Version |
|------|---------|
| Rust | stable (workspace `rust-version = 1.81`) |
| buf | latest (must be on PATH) |
| PostgreSQL / Redis | 12+ / 7+ |

```bash
cd backend
cargo build
cargo run -p core-service   # start this first: empty database auto-creates tables + seeds; gRPC :7791 + protocol REST :7790
cargo run -p admin-api      # admin BFF :5600
```

Configuration is embedded YAML + environment-variable overrides (`RUSHWIND_DATABASE_SOURCE` / `RUSHWIND_REDIS_ADDR` / `RUSHWIND_REDIS_PASSWORD` / `jwt_signing_key`); see [backend/AGENTS.md](backend/AGENTS.md).

## License

MIT
