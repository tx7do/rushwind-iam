<div align="center">

<img src="docs/brand/rushwind-icon.svg" width="120" alt="RushWind IAM" />

# RushWind IAM

**The standalone unified identity provider (SSO) of the RushWind family: standard OIDC / OAuth 2.0, zero-adaptor integration**

[![License](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.81+-DEA584?logo=rust)](https://www.rust-lang.org/)
[![OIDC](https://img.shields.io/badge/OpenID%20Connect-1.0-blue)](https://openid.net/developers/how-connect-works/)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-12+-336791?logo=postgresql)](https://www.postgresql.org/)
[![Redis](https://img.shields.io/badge/Redis-7+-DC382D?logo=redis)](https://redis.io/)
[![last commit](https://img.shields.io/github/last-commit/tx7do/rushwind-iam?label=last%20commit&color=8A8A2E)](https://github.com/tx7do/rushwind-iam/commits)
[![PRs Welcome](https://img.shields.io/badge/PRs-Welcome-2EA043)](https://github.com/tx7do/rushwind-iam/pulls)
[![codecov](https://codecov.io/gh/tx7do/rushwind-iam/graph/badge.svg?token=DS865DBOD5)](https://codecov.io/gh/tx7do/rushwind-iam)

**English** | [中文](./README.zh-CN.md) | [日本語](./README.ja-JP.md)

</div>

---

## The Architecture in 30 Seconds

```text
  └─ frontend/admin  Vben Admin console (Vue3 + AntD, dev :5888 → /api proxy :5600)
HTTP/REST
  └─ admin-api    admin BFF ── REST :5600 · SSE :5601 /events ──gRPC──┐
                                                                      ▼
                                                      core-service ── gRPC :7791
                                                        ├─ REST :7790 (OIDC protocol surface + healthz/readyz)
                                                        ├─ sea-orm → PostgreSQL (56 tables)
                                                        └─ Redis (token families / sessions / OTP codes / MFA challenges)
```

Four things to take away: the **proto contract** is the single source of truth (byte-synced from go-wind-iam, guarded by a MANIFEST checksum gate), the **BFF is thin** — a generated pass-through that never touches the database, **all domain logic and persistence live in core-service**, and the **OIDC protocol surface** is hand-mounted on core's REST (:7790), mirroring the Go reference's protocol-server decision. The methodology aligns with [rushwind-cms](https://github.com/tx7do/rushwind-cms): contract-driven, deterministic build-time generation, thin BFF proxies, golden-DDL bootstrap.

---

## Highlights

- **Wire-compatible with the go-wind ecosystem**: contracts stay byte-identical (MANIFEST gate), the login password travels in the same AES-128-CBC envelope, JWT claims stay in the same family, and the Redis token-family layout (`gwc:at/rt/bl:`) is mirrored — existing frontends and callers keep working unchanged
- **Contract-driven, zero hand-written routes**: route table / binding plans / service traits / mount glue are deterministically generated from the contract at build time; the BFF's 51 proxy faces are a generated pass-through table — all 51 contract faces are mounted
- **The full OIDC / OAuth 2.0 protocol flow**: Discovery / JWKS, authorize with PKCE enforced and a redirect whitelist, a built-in server-rendered login page, three token grants (authorization_code + PKCE / refresh_token rotation / client_credentials M2M), userinfo scope trimming, logout with back-channel notification
- **Golden-DDL bootstrap**: the 56-table `schema.sql` is the entity source of truth; an empty database auto-creates everything on first boot plus idempotent seeds (5 permission groups / 5 permission points / 3 roles with metadata / the default admin / 61 menus)
- **Fine-grained authorization**: a fail-closed `(path, method)` RBAC policy gate (no OPA runtime — a self-built matcher with hot reload), permission policies, relation tuples (Check / BulkWrite / Export), a JIT privilege-elevation approval state machine, and dynamic groups driven by a rule evaluator + reconciler
- **A complete credential & self-service suite**: verification-code registration / password reset / email rebinding, OTP login, impersonation, token block / unblock / revoke / validate, TOTP MFA (handwritten RFC 6238, backup codes), login lockout with progressive captcha, and password-policy enforcement wired into every set-password path
- **SCIM 2.0 + an outbound hook engine**: SCIM token management, provision targets and user/group provisioning against the identity tables; a webhook dispatch engine with a delivery ledger (`sys_hook_deliveries`)
- **Provable by smoke**: `scripts/oidc-smoke.sh` (10-section full OIDC acceptance) and `scripts/e2e-test.sh` (9 repeatable end-to-end assertions) both pass green

### Why keep the contracts byte-identical

**Because the point is drop-in compatibility — not a fresh dialect.** Frontends, integrations and operational knowledge built against the go-wind IAM contract keep applying: same routes, same error envelope, same envelope'd passwords, same token semantics. Pick RushWind IAM and nothing on the calling side needs to migrate.

---

## Start Here

- **To work on the backend** (human or AI coding agent): [backend/AGENTS.md](./backend/AGENTS.md) is the single source of truth — topology, layering rules, the auth chain, configuration, generators and the declared seams.
- **To see it run first**: [Quick Start](#quick-start) below, then the two smoke suites.

---

## Repositories

| Platform | URL |
|------|------|
| GitHub | <https://github.com/tx7do/rushwind-iam> |

---

## Quick Start

### Requirements

| Tool | Version |
|------|------|
| Rust | stable (workspace `rust-version = 1.81`) |
| buf | latest, **must be on PATH** (the proto crate's `build.rs` shells out to it): `curl -fsSL https://buf.build/install.sh \| sh`, or a single binary from [GitHub releases](https://github.com/bufbuild/buf/releases) |
| PostgreSQL | 12+ |
| Redis | 7+ |
| bash + jq + openssl | for the smoke suites (Git Bash on Windows; e2e also reaches into the Redis container to read verification codes) |

### Start Local Middleware

```shell
docker run -d --name rw-iam-pg    -p 5432:5432 -e POSTGRES_PASSWORD='*Abcd123456' -e POSTGRES_DB=gw_iam postgres:16
docker run -d --name rw-iam-redis -p 6379:6379 redis:7 redis-server --requirepass '*Abcd123456'
```

The credentials match the embedded yaml defaults verbatim, so the overrides below only carry the addresses as new information (the yaml defaults use the container hostnames `postgres` / `redis`). The Redis `--requirepass` is not optional: the config carries a password and a password-less Redis answers WRONGPASS/NOAUTH.

### Backend Startup

> Configuration is embedded YAML + environment-variable overrides. On an empty database, core-service bootstraps automatically: golden DDL (56 tables) + dictionary/i18n seeds + domain seeds (idempotent by code) — **start core-service first, the BFF depends on its gRPC**.

```shell
cd backend

export RUSHWIND_DATABASE_SOURCE="postgres://postgres:*Abcd123456@127.0.0.1:5432/gw_iam?sslmode=disable"
export RUSHWIND_REDIS_ADDR="127.0.0.1:6379"
export RUSHWIND_REDIS_PASSWORD="*Abcd123456"
export OIDC_ISSUER="http://127.0.0.1:7790"    # without it the OIDC protocol surface is not assembled

cargo run -p core-service   # start this first: gRPC :7791 + protocol REST :7790 (empty DB auto-creates tables + seeds)
# the admin console (dev): pnpm >= 9, node >= 20
cd frontend/admin && pnpm install && pnpm dev:antd   # :5888 (UI) — /api proxies to :5600
cargo run -p admin-api      # admin BFF: REST :5600 + SSE :5601 /events (CORE_GRPC_ADDR defaults to http://127.0.0.1:7791)
```

- The full environment-variable list (`jwt_signing_key`, `OIDC_SIGNING_KEY_FILE`, `CORE_GRPC_ADDR`, `RUST_LOG`, …) is in [backend/AGENTS.md](./backend/AGENTS.md)
- Signing keys are **demo keys**: the HS256 `jwt_signing_key` default and the built-in OIDC devkey (used, with a warning, when `OIDC_SIGNING_KEY_FILE` is unset) ship with the source and carry no confidentiality — replace both before any production deployment

### Verify the Backend

```shell
# core liveness (always mounted)
curl -s http://127.0.0.1:7790/healthz

# a gated route without a token → the unified four-field error envelope (code / reason / message / metadata)
curl -s http://127.0.0.1:5600/admin/v1/users

# admin login — the password travels in the AES-128-CBC envelope
# ("Abcd@1234" enveloped with the family demo key = 5iATn4qtWi3ej5hNxxBcEA==)
curl -s -X POST http://127.0.0.1:5600/admin/v1/login \
     -H 'Content-Type: application/json' \
     -d '{"username":"admin","password":"5iATn4qtWi3ej5hNxxBcEA=="}'

# OIDC discovery (requires OIDC_ISSUER set)
curl -s http://127.0.0.1:7790/.well-known/openid-configuration
```

The seeded admin is **`admin` / `Abcd@1234`**, bound to the `platform:admin` role; logging in additionally requires the `sys:access_backend` permission, so test users you create must carry it or they get a 403.

### Contract Sync

The proto contract is synced from the upstream go-wind-iam contract source by script, guarded by a MANIFEST checksum gate:

```shell
bash backend/api/sync-protos.sh          # sync protos and rebuild the MANIFEST
bash backend/api/sync-protos.sh --check  # verification gate (same as CI)
```

**Never edit** `backend/api/protos/` by hand — evolve the contract in go-wind-iam, then re-sync.

### Smoke Suites

```shell
cd backend
bash scripts/oidc-smoke.sh   # 10-section OIDC acceptance: Discovery/JWKS → authorize+PKCE → built-in login page → token grants → replay rejection → userinfo → refresh rotation → M2M → secret reset
bash scripts/e2e-test.sh     # login → registration chain (codes read from Redis) → OTP login → password policy → risk ledger → impersonation (9 repeatable assertions)
```

`e2e-test.sh` expects the Redis container name via `REDIS_CONTAINER` (default `redis-server`) and reads verification codes from Redis — the mail/SMS channel is the external seam, codes ride tracing + Redis.

### Quality Gates

```shell
cd backend
cargo test --workspace
bash api/sync-protos.sh --check
cargo fmt -p proto -p auth -p store -p oidc -p core-service -p admin-api -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

---

## Tech Stack

<table>
<tr><th>Layer</th><th>Technology</th></tr>
<tr><td><strong>Backend framework</strong></td><td><code>Rust</code> (edition 2021 / MSRV 1.81) · <code>RushWind</code> framework (git rev pinned) · <code>tokio</code></td></tr>
<tr><td><strong>Contract pipeline</strong></td><td><code>Protobuf</code> · <code>buf</code> (options byte-faithful) · <code>prost 0.14 / pbjson 0.9</code> (protojson-compatible: 64-bit integers as strings, EmitUnpopulated) · <code>tonic</code> gRPC faces</td></tr>
<tr><td><strong>Storage</strong></td><td><code>SeaORM 2.0</code> · <code>PostgreSQL 12+</code> · <code>Redis 7+</code> (token families / sessions / verification codes / MFA challenges / config ledgers)</td></tr>
<tr><td><strong>Auth</strong></td><td><code>JWT HS256</code> (rushwind-authn-jwt) · <code>opaque refresh</code> (Redis verify-and-revoke rotation) · <code>(path, method) RBAC</code> policy matcher (fail-closed, no OPA runtime)</td></tr>
<tr><td><strong>OIDC</strong></td><td>Self-developed <code>crates/oidc</code>: RS256 compact JWT / JWKS / PKCE / Discovery / logout tokens (<code>rsa + sha2 + pkcs8</code>, RFC 7636 vectors pinned)</td></tr>
<tr><td><strong>Cryptography</strong></td><td><code>bcrypt</code> (password hashing) · <code>AES-128-CBC</code> (login envelope) · <code>AES-256-GCM</code> (TOTP secrets at rest) · <code>sha256</code> (client / SCIM secrets)</td></tr>
<tr><td><strong>Real-time</strong></td><td><code>SSE</code> hub (:5601 <code>/events</code>, per-user stream ownership)</td></tr>
<tr><td><strong>Generators</strong></td><td><code>gen-entities.py</code> (golden DDL → entity tree) · <code>gen-repos.py</code> (spec → repo quadruples) · <code>gen-proxies.py</code> (BFF trait → pass-through table) · <code>gen-menus-seed.py</code> (Go DefaultMenus → menu seed)</td></tr>
<tr><td><strong>Quality gates</strong></td><td><code>cargo fmt / clippy / test</code> (fmt per package list) · contract sync gate (<code>MANIFEST.sha256</code>) · smoke suites (<code>oidc-smoke.sh</code> / <code>e2e-test.sh</code>)</td></tr>
</table>

---

## Security Model

| Concern | Implementation |
|------|---------|
| **Password handling** | Passwords travel in an AES-128-CBC envelope (same key as Go/frontend) and are bcrypt-hashed at rest; credential misses always run the dummy-hash path so existence never leaks through timing |
| **Tokens** | HS256 access JWT + opaque 64-hex refresh token; Redis families `gwc:at/rt/bl:<ct>:<uid>:<jti>`; refresh is an atomic verify-and-revoke Lua rotation (old pair dies, replays rejected); the refresh cookie is HttpOnly with its path pinned to the refresh endpoint |
| **OIDC protocol** | PKCE enforced, redirect URIs exact-matched against a whitelist, open-redirect defenses; client secrets stored as sha256 and returned in plaintext exactly once (`secret:reset` invalidates the old one immediately); refresh rotation never amplifies scope |
| **MFA** | TOTP enroll (start → confirm), challenge/verify semi-login state (Redis, 5 min, invalidated after 3 failures), disable requires step-up TOTP, batch-issued backup codes hashed with bcrypt; TOTP secrets encrypted at rest with AES-256-GCM |
| **Brute force** | Login lockout keyed on IP + username (5 failures / 15 min) with an admin unlock RPC; progressive captcha kicks in after the first failure (`X-Captcha-Id` / `X-Captcha-Value`) |
| **Access control** | `(path, method)` RBAC policy gate, fail-closed: the snapshot is pulled from core, loaded at startup and hot-reloaded on role changes; template permission endpoints bind `platform:admin` to the full set and the tenant-manager template to the full set minus the endpoint blocklist (aligned with Go `TenantManagerDeniedApiPrefixes`) |
| **Audit** | Six audit domains (api / login / operation / data-access / permission / policy-evaluation) written fire-and-forget by the BFF; operator attribution comes from the bearer payload; a missing `X-Request-ID` is replaced by a generated UUID |
| **Risk** | Login credential failures (HIGH) and inactive-account attempts (MEDIUM) land in `sys_risk_events` (fail-open); the scoring/interception engine end is a declared seam |
| **Login gate** | Every backend login requires the `sys:access_backend` permission regardless of valid credentials |

> **Note**: signing keys (`jwt_signing_key`, the OIDC devkey) are demo values distributed with the source. Replace both for any real deployment.

---

## Features

> The 51 BFF contract faces are all mounted; per-face behavior below is what is actually implemented today. Declared seams live in [Current Status](#current-status).

### Identity & Organization

| Feature | Description |
|------|-----|
| Users | User domain with credentials (create / change / reset — reset upserts a credential row for invite-style registration), default status NORMAL, soft delete (status flips to DELETE, `deleted_at` set) |
| Tenants | Tenant domain with the tenant-admin template (endpoint blocklist aligned with the Go side); tenant config **export** (tenant / role / application / identity-source / org / position snapshot, `include_secrets=false` masks idp configs) and **import** (transactional merge: roles by code, applications by client_id, identity sources by name; `dry_run` counts and rolls back) |
| Recycle bin | Cross-entity recycle bin: list with ILIKE filtering, restore (clears `deleted_at`, restores status) and purge (hard delete) |
| Organization / positions / languages / dictionaries | Org units, positions, languages and dictionary types + entries on the shared contract |
| Menus | 61 menu rows seeded from Go `DefaultMenus`; the admin portal aggregates `routes` / `perm-codes` / `initial-context` from the real tree |
| Applications | OIDC client management: `client_id` = slug + random suffix, secret stored as sha256 and shown once, `secret:reset` kills the old secret immediately, `client_id` immutable |
| Invitations | Invitation tokens (`invite:<token>`, 7-day TTL, GETDEL one-time consumption); accept creates the user, sets the credential in plaintext and activates the account; the mail answer is always success (channel seam logs it) |

### Authentication & Sessions

| Feature | Description |
|------|-----|
| Login chain | Password login (AES envelope → bcrypt, grant pinning, refresh-key semantics), OTP login (account located by email / phone / username), and impersonation (operator gate + target state gate) — all sharing one `finish_login` closure: lockout counters, audit write, refresh-cookie pair |
| Registration self-service | Open registration and code-gated registration (email-occupation pre-check, username collisions resolved by suffix, default roles via `REGISTER_DEFAULT_ROLE_CODES`, dual USERNAME/EMAIL credential rows); password reset by code; self-service email rebinding (confirm by code) |
| Verification codes | Scenario-isolated (register / reset_password / email_bind / login_otp): 6-digit, 10-minute TTL, invalidated after 5 failures, 60-second resend throttle, 20/hour/IP; rate limiting runs first so a hit does not burn the resend window |
| Login lockout & captcha | IP + username lockout (5 / 15 min) with get/unlock RPCs; progressive captcha enforced from the first failure |
| TOTP MFA | Enroll (base32 secret + otpauth URL, encrypted at rest as PENDING, 30-second cooldown), confirm, challenge/verify, disable with step-up, batch backup codes; BFF proxy face included |
| Sessions | Online-session views and revocation assembled straight from the Redis token families (`list/revoke` × my / all / user / others); my OAuth consents (list / revoke) |
| Token management | `block_token` (token or jti, TTL, `blocked_until` echoed), `unblock_token`, `revoke_token_by_id` (pair revocation), `validate_api_token` (sha256 lookup + enabled/expiry gates + scopes) |
| Password policy | Redis-backed policy face (`min_length` default 8) enforced across user create/update, credential create/change/reset and every registration/reset path |
| Profile | `get` / `update` profile, password change, authorized-apps surface (consent / close) |

### OIDC / OAuth 2.0 Protocol Surface (core REST :7790)

| Feature | Description |
|------|-----|
| Discovery & JWKS | `/.well-known/openid-configuration` + JWKS; previous-signing-key file supported for rotation |
| Authorize | Redirect whitelist exact match, PKCE enforced, open-redirect defenses |
| Built-in login page | Server-rendered HTML — the reference flow works with zero frontend deployed |
| Token grants | `authorization_code` + PKCE, `refresh_token` (rotation, replay rejected, scope never amplified), `client_credentials` (M2M) |
| Userinfo & logout | Userinfo with scope trimming; logout clears the session and fires back-channel logout tokens (fire-and-forget) |
| Browser sessions | `iam_session` cookie (8 h) with refresh registrations that die with the session when kicked; refresh registry entries live 8 h |
| Hygiene | `oidc:auth-code-cleanup` periodic task sweeps stale authorization codes |

### Fine-Grained Authorization

| Feature | Description |
|------|-----|
| RBAC policy gate | `(path, method)` matching against role→endpoint policy snapshots (segment-level templates), fail-closed, hot-reloaded after role sync; no OPA runtime |
| Permission policies | Engine definition CRUD (ReBAC-style policies) |
| Relation tuples | CRUD + Check / BulkWrite / Export / ListUsersForObject |
| JIT privilege elevation | Request → approve → active state machine (duplicate-guarded, default 60 min, 24 h cap): `Approve` / `Revoke` / `ListActiveForUser` / `Expire` / `SyncTemporaryRole`; temporary bindings land with `source=JIT` and expire via the periodic sweep |
| Dynamic groups | Rule JSON (`{"match":"all|any","conditions":[...]}`) evaluated with field aliases and nested `in_group_codes` resolved via DYNAMIC bindings; Reconcile / ReconcileAll / Preview / ListGroupsForUser / ReconcileUser; membership rows carry `source=DYNAMIC` |

### SCIM & Federation

| Feature | Description |
|------|-----|
| SCIM tokens | sha256-at-rest with prefix display, plaintext shown once, `VerifyScimToken` exposed for a SCIM REST front |
| Provision targets | Target CRUD for outbound provisioning |
| SCIM 2.0 users/groups | User and group provisioning delegated to `sys_users` / `sys_org_units` with external-ID mapping (`sys_scim_external_ids`) |
| Federation | Identity-source domain landed at the contract level; the authorize/callback flow is a declared seam |

### Messaging, Notification, Audit & Ops

| Feature | Description |
|------|-----|
| Internal messages | Message CRUD + send (fan-out to recipient rows) + revoke (marks REVOKED), inbox with read/status batch operations and counts (ported from the CMS reference) |
| Notification channels | Channel CRUD with test sends (`send_test` / `send_test_email`); delivery ledger via list/get |
| Notification templates | Template CRUD + trial rendering (`render_notification_template`) |
| Notification preferences | My preferences (get / update) and my categories |
| Monitor alerts | Alert-rule CRUD; `evaluate` is a stub pending the engine end |
| Audit logs | Six domains with core create/list/get and BFF fire-and-forget writes |
| Periodic tasks | `sys_tasks` registry seeded at startup, a hand-written 5-segment cron matcher (`*` / `*/n` / lists / ranges / steps), 30-second tick with minute-stamp dedup; the per-task enabled flag is hot-read every tick, so console toggles apply immediately; built-ins: `oidc:auth-code-cleanup`, `audit:token-cleanup`, `dynamic_group_reconcile`, `privilege_elevation_expire` |
| Hooks | Outbound webhook engine: config ledger → dispatch (spawn-blocking HTTP) → `sys_hook_deliveries` with error text and duration; wired to `user.created`, `elevation.approved/revoked/expired`, `dynamic_group.reconciled` |
| API tokens & login policies | Machine-token validation surface; login-policy config face |
| Health | `healthz` / `readyz` on the protocol REST (:7790) |

---

## Project Structure

```text
rushwind-iam/
├── frontend/admin/                   # the admin console (Vben Admin monorepo, copied from go-wind-iam/frontend/admin)
│   ├── apps/admin/                   #   the Vue3 + AntD app (dev :5888, /api → BFF :5600, SSE :5601)
│   └── packages/ internal/           #   the shared workspace libraries
└── backend/
    ├── api/                          # the contract layer (no business logic)
    │   ├── protos/                   #   ★ proto snapshot — byte-frozen, MANIFEST.sha256 gate, never hand-edited
    │   │   └── <domain>/service/v1/  #   13 contract domains + the admin BFF face
    │   ├── buf.yaml / buf.lock       #   buf workspace (same origin as Go IAM, deps commit-pinned)
    │   ├── MANIFEST.sha256           #   contract manifest gate (anti hand-edit)
    │   └── sync-protos.sh            #   contract sync / --check gate (source: go-wind-iam)
    ├── crates/
    │   ├── proto/                    # contract crate: build.rs pipeline + auth_free.rs whitelist (wire gate)
    │   ├── store/                    # shared data layer: entities (generated, 56 tables) / paging / bootstrap / auth / crypto
    │   ├── auth/                     # HS256 auth-gate crate (four-field error envelope)
    │   └── oidc/                     # OIDC pure library: discovery / keys / pkce / token / devkey
    ├── vendor/                       # local framework patches (rushwind-gen-http / rushwind-http-binding) — removed once upstreamed
    ├── services/
    │   ├── core-service/src/
    │   │   ├── server/               #   ★ tonic registry (one add_service per domain) + protocol.rs (OIDC REST :7790)
    │   │   ├── service/              #   business logic, one file per service (+ seed.rs / verification_code.rs / hook_engine.rs / periodic_tasks.rs / password_policy.rs / dynamic_group_rule.rs)
    │   │   ├── data/                 #   repository layer (generated quadruples, generic over ConnectionTrait)
    │   │   └── token.rs              #   Redis token families + Lua rotation
    │   └── admin-api/src/
    │       ├── server/rest.rs        #   REST route pack (mount_services!)
    │       ├── services/proxies.rs   #   generated pass-through table (51 faces)
    │       ├── services/             #   hand faces: authentication.rs / admin_portal.rs / hand_faces.rs / behaviors.rs
    │       └── token.rs              #   HttpOnly refresh-cookie pair
    ├── scripts/                      # gen-entities.py / gen-repos.py / gen-proxies.py / gen-menus-seed.py / normalize-schema.py + oidc-smoke.sh / e2e-test.sh
    └── sql/
        ├── schema.sql                # ★ golden DDL (56 tables) — the entity source of truth
        └── seed.sql                  # dictionaries / i18n (aligned with Go default-data.sql)
```

Ownership in one line: **`api/protos/`, the generated proto face, `store::entities`, the repo quadruples and `proxies.rs` are generated artifacts — never hand-edited; everything you write lives in core's `service/`, the BFF hand faces, `crates/oidc`, and the hand-mounted protocol REST.**

---

## Architecture

### The contract-driven generation chain

```text
go-wind-iam                        upstream contract source
        │  bash api/sync-protos.sh (byte sync + MANIFEST.sha256 gate)
        ▼
backend/api/protos/                13 contract domains + the admin BFF face (byte-frozen snapshot)
        │  ONE buf workspace compiles ONE annotated descriptor
        ▼
crates/proto (build.rs, build time)
        ├── prost / pbjson types (protojson-compatible codec, pinned by contract corpus tests)
        ├── tonic gRPC server + client faces
        └── admin BFF face: route table / binding plans / service traits / mount glue
        ▼
services/core-service              hand-written service implementations hung on the generated traits
services/admin-api                 generated proxies.rs pass-throughs + hand faces (login closure, aggregates, config ledgers)
```

The BFF proto imports domain messages directly, so proxy methods are same-name same-type — forwarding is zero-mapping. Auth-free endpoints are declared in the contract (`auth_free.rs`, aligned item-by-item with Go `AddWhiteList` and pinned by a corpus test in both directions).

### Path of a request

```text
browser → BFF edge (CORS with credentials / request budget)
        → auth gate (HS256 verify; RefreshToken is deliberately NOT auth-free — the frontend refreshes proactively)
        → generated handler → proxies.rs pass-through (operator/tenant metadata via x-user-id / x-tenant-id; x-forwarded-for carried through)
        → core-service service layer (context extraction prefers x-md-global-tenant-id) → repo layer → PostgreSQL / Redis
```

OIDC protocol traffic skips the BFF entirely: browser → core :7790 protocol REST → Redis session/token stores.

### One lifecycle, four transports

| Channel | Port | Purpose |
|------|------|------|
| REST (admin BFF) | :5600 | the whole management-plane surface (51 faces) |
| SSE (admin BFF) | :5601 `/events` | server push; token via Bearer / `X-Token` / `?token=`, `?stream=<userId>` blocks cross-user subscription |
| REST (OIDC protocol) | :7790 | Discovery / JWKS / authorize / token / userinfo / logout + built-in login page + healthz/readyz |
| gRPC (internal) | :7791 | the domain surface the BFF forwards to — never exposed |

### Generated vs. hand-written

| Location | Produced by | Hand-editable |
|------|---------|---------|
| `backend/api/protos/**` | `sync-protos.sh` from go-wind-iam (MANIFEST gate) | ❌ re-sync after changing the source |
| `crates/proto` generated face | `build.rs` at build time (needs buf on PATH) | ❌ |
| `crates/store/src/entities` | `scripts/gen-entities.py` from the golden DDL | ❌ |
| `crates/store` repo quadruples | `scripts/gen-repos.py` | ❌ |
| `services/admin-api/src/services/proxies.rs` | `scripts/gen-proxies.py` | ❌ |
| `sql/schema.sql` | normalized pg_dump of the Go-side migrations | ✅ the schema source of truth — regenerate entities after changes |
| core `service/**` | hand-written business logic on the generated traits | ✅ |
| BFF hand faces (`authentication.rs` / `admin_portal.rs` / `hand_faces.rs` / `behaviors.rs`) | hand-written BFF concerns (login closure / portal aggregates / config ledgers / package-shape bridges) | ✅ |
| core protocol REST (`server/protocol.rs`) | hand-mounted, mirroring Go `protocol_server.go` | ✅ canonical OIDC paths only |
| `backend/vendor/**` | local patches to `rushwind-gen-http` / `rushwind-http-binding` (positional route-template vars for `{data.id}` paths) | temporary — removed once upstreamed |

---

## Current Status

**Landed** (phases 0–5: the full functional surface plus the authentication-domain completion)

- Contract pipeline: proto byte-sync (MANIFEST gate) → annotated descriptor → build-time generation of routes / traits / mounts / proxies; the golden DDL carries 56 tables with idempotent bootstrap + seeds
- Two-service topology: admin BFF (REST :5600 + SSE :5601) → core (gRPC :7791 + OIDC protocol REST :7790), all 51 BFF contract faces mounted
- The OIDC protocol flow end to end (Discovery → authorize+PKCE → login page → grants → userinfo → logout+back-channel) with applications management and browser sessions
- The authentication suite: registration / verification codes / password reset / email rebinding / OTP login / impersonation / token management / TOTP MFA / lockout + captcha / password-policy enforcement / risk-event writes
- Fine-grained authorization: RBAC policy gate (fail-closed), permission policies, relation tuples, JIT elevation, dynamic groups
- SCIM (tokens / targets / users / groups), tenant config export/import, invitations, recycle bin, internal messages, notification channels/templates/preferences, six audit domains, periodic tasks with a cron matcher, the hook dispatch engine
- Green smoke: `oidc-smoke.sh` (10 sections) and `e2e-test.sh` (9 assertions), both repeatable

**Declared seams** (Unimplemented / stubs — the extension surface)

- Protocol-level: SAML IdP, CAS, CIBA, Device Flow, WebAuthn/Passkey, Federation authorize/callback, SCIM outbound push + SCIM REST server, LDAP Server / Directory Sync engine, RADIUS
- Engines: risk scoring / interception execution end (the write path and policy config face are landed), monitor-alert evaluation
- Channels: email/SMS send-out (verification codes and mail ride tracing + Redis; the flows work end to end but never leave the machine); trusted-device registration (empty list = correct semantics)
- Static response redaction: the contract carries `redact.v3` annotations; the framework plan-builder only knows `redact` v1 — wiring lands when the framework supports v3

---

## Related Projects

- **[go-wind-iam](https://github.com/tx7do/go-wind-iam)** — the Go/Kratos reference implementation and the contract source this repo byte-syncs from
- **[rushwind](https://github.com/tx7do/rushwind)** — the RushWind framework monorepo: gen-http / http-binding / authn / transport-axum crates and the approval-flow engine core
- **[rushwind-cms](https://github.com/tx7do/rushwind-cms)** — the base scaffold whose methodology this repo aligns with
- **[rushwind-admin](https://github.com/tx7do/rushwind-admin)** / **[rushwind-shop](https://github.com/tx7do/rushwind-shop)** / **[rushwind-toolkit](https://github.com/tx7do/rushwind-toolkit)** — the RushWind family siblings
- **[rust-utils](https://github.com/tx7do/rust-utils)** — Rust utility library

---

## Community & Contribution

Contributions to RushWind IAM are welcome. Before writing code, read [backend/AGENTS.md](./backend/AGENTS.md) — the backend spec is the single source of truth for layering rules, the contract workflow and the generator chain. Bug reports, feature requests and usage questions go to [Issues](../../issues).

---

## Contact

- WeChat: `yang_lin_bo` (note: `rushwind-iam`)

## Acknowledgements

[![JetBrains](https://resources.jetbrains.com/storage/products/company/brand/logos/jb_beam.svg)](https://jb.gg/OpenSource)

Thanks to JetBrains for providing free open-source licenses.

## Star History

<a href="https://www.star-history.com/?repos=tx7do%2Frushwind-iam&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=tx7do%2Frushwind-iam&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=tx7do%2Frushwind-iam&type=date&legend=top-left" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=tx7do%2Frushwind-iam&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

**"Swift as the wind."** — Sun Tzu, *The Art of War* (「其疾如風」)

</div>
