<div align="center">

<img src="docs/brand/rushwind-icon.svg" width="120" alt="RushWind IAM" />

# RushWind IAM｜疾風

**RushWind ファミリーのスタンドアロン統一認証センター（SSO）：標準 OIDC / OAuth 2.0、アダプター不要で接続**

[![License](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.81+-DEA584?logo=rust)](https://www.rust-lang.org/)
[![OIDC](https://img.shields.io/badge/OpenID%20Connect-1.0-blue)](https://openid.net/developers/how-connect-works/)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-12+-336791?logo=postgresql)](https://www.postgresql.org/)
[![Redis](https://img.shields.io/badge/Redis-7+-DC382D?logo=redis)](https://redis.io/)
[![last commit](https://img.shields.io/github/last-commit/tx7do/rushwind-iam?label=last%20commit&color=8A8A2E)](https://github.com/tx7do/rushwind-iam/commits)
[![PRs Welcome](https://img.shields.io/badge/PRs-Welcome-2EA043)](https://github.com/tx7do/rushwind-iam/pulls)
[![codecov](https://codecov.io/gh/tx7do/rushwind-iam/graph/badge.svg?token=DS865DBOD5)](https://codecov.io/gh/tx7do/rushwind-iam)

[English](./README.md) | [中文](./README.zh-CN.md) | **日本語**

</div>

---

## 30 秒でわかるアーキテクチャ

```text
HTTP/REST
  └─ admin-api    管理 BFF ── REST :5600 · SSE :5601 /events ──gRPC──┐
                                                                      ▼
                                                      core-service ── gRPC :7791
                                                        ├─ REST :7790（OIDC プロトコル面 + healthz/readyz）
                                                        ├─ sea-orm → PostgreSQL（56 テーブル）
                                                        └─ Redis（トークンファミリー / セッション / 認証コード / MFA チャレンジ）
```

押さえるのは 4 つ：**proto 契約**が唯一の事実源（go-wind-iam からバイト同期、MANIFEST チェックサムゲートで保護）、**BFF は Thin** —— 生成されたパススルーであり DB には決して触れない、**ドメインロジックと永続化はすべて core-service に住む**、**OIDC プロトコル面**は core の REST（:7790）に手動マウント —— Go 参照実装の protocol_server 判断をミラー。基盤メソドロジーは [rushwind-cms](https://github.com/tx7do/rushwind-cms) と整合：契約駆動、ビルド時の決定論的生成、Thin BFF プロキシ、ゴールデン DDL ブートストラップ。

---

## ハイライト

- **go-wind エコシステムとワイヤ互換**：契約はバイト一致を維持（MANIFEST ゲート）、ログインパスワードは同じ AES-128-CBC エンベロープ、JWT claims は同族、Redis トークンファミリー配置（`gwc:at/rt/bl:`）も同構造 —— 既存のフロントエンドも呼び出し側も無変更で使い続けられる
- **契約駆動・手書きルートゼロ**：ルートテーブル / バインディングプラン / サービス trait / マウントグルーはすべて契約からビルド時に決定論的生成。BFF の 51 プロキシ面は生成パススルーテーブル —— 51/51 の契約面がすべてマウント済み
- **OIDC / OAuth 2.0 プロトコルフロー完全版**：Discovery / JWKS、PKCE 強制 + リダイレクトホワイトリストの authorize、サーバーレンダリングの組み込みログインページ、3 種のトークングラント（authorization_code + PKCE / refresh_token ローテーション / client_credentials M2M）、userinfo のスコープ刈り込み、back-channel 通知付き logout
- **ゴールデン DDL ブートストラップ**：56 テーブルの `schema.sql` がエンティティの唯一事実源。空 DB は初回起動で自動構築 + 冪等シード（権限グループ 5 / 権限ポイント 5 / ロール 3 + メタデータ / デフォルト管理者 / メニュー 61 件）
- **細粒度認可**：フェイルクローズドの `(path, method)` RBAC ポリシーゲート（OPA ランタイム不使用 —— ホットリロード付き自作マッチャー）、permission policies、リレーションタプル（Check / BulkWrite / Export）、JIT 権限昇格の承認状態機械、ルールエバリュエータ + リコンサイラ駆動の動的グループ
- **クレデンシャル & セルフサービス一式**：認証コードによる登録 / パスワードリセット / メール再紐付け、OTP ログイン、impersonation、トークンの block / unblock / revoke / validate、TOTP MFA（手書き RFC 6238、バックアップコード）、プログレッシブキャプチャ付きログインロックアウト、すべてのパスワード設定経路に接線されたパスワードポリシー強制
- **SCIM 2.0 + 送信フックエンジン**：SCIM トークン管理、プロビジョニングターゲット、アイデンティティテーブルに対するユーザー / グループプロビジョニング。配信台帳（`sys_hook_deliveries`）付き webhook ディスパッチエンジン
- **スモークで証明可能**：`scripts/oidc-smoke.sh`（10 セクションの OIDC 全フロー検収）と `scripts/e2e-test.sh`（9 条の再現可能な E2E アサーション）がどちらもグリーン

### なぜ契約をバイト一致に保つのか

**目的はプラグアンドプレイの互換性であり、新しい方言の発明ではないから。** go-wind IAM 契約を前提に築かれたフロントエンド・統合・運用の知見はそのまま適用できる：同じルート、同じエラーエンベロープ、同じパスワードエンベロープ、同じトークンセマンティクス。RushWind IAM を選んでも、呼び出し側は何も移行する必要がない。

---

## ここから始める

- **バックエンド開発に参加する場合**（人間でも AI コーディングエージェントでも）：[backend/AGENTS.md](./backend/AGENTS.md) が唯一の事実源 —— トポロジ、レイヤリング規約、認証チェーン、設定、ジェネレータ、宣言済みシームはすべてここに。
- **まず動かしたい場合**：下の[クイックスタート](#クイックスタート)から、2 つのスモークスイートへ。

---

## リポジトリ

| プラットフォーム | URL |
|------|------|
| GitHub | <https://github.com/tx7do/rushwind-iam> |

---

## クイックスタート

### 必要環境

| ツール | バージョン |
|------|------|
| Rust | stable（ワークスペース `rust-version = 1.81`） |
| buf | 最新版、**PATH 必須**（proto クレートの `build.rs` が呼び出す）：`curl -fsSL https://buf.build/install.sh \| sh`、または [GitHub releases](https://github.com/bufbuild/buf/releases) の単一バイナリ |
| PostgreSQL | 12+ |
| Redis | 7+ |
| bash + jq + openssl | スモークスイート用（Windows は Git Bash 推奨。e2e は Redis コンテナ内の認証コード読み取りにも使用） |

### ローカルミドルウェアの起動

```shell
docker run -d --name rw-iam-pg    -p 5432:5432 -e POSTGRES_PASSWORD='*Abcd123456' -e POSTGRES_DB=gw_iam postgres:16
docker run -d --name rw-iam-redis -p 6379:6379 redis:7 redis-server --requirepass '*Abcd123456'
```

クレデンシャルは内蔵 yaml デフォルトと一字一句一致するため、下のオーバーライドが新しく運ぶ情報はアドレスだけ（yaml デフォルトはコンテナホスト名 `postgres` / `redis` を使用）。Redis の `--requirepass` は省略不可：設定はパスワード込みであり、パスワードなしの Redis は WRONGPASS/NOAUTH を返す。

### バックエンドの起動

> 設定は内蔵 YAML + 環境変数オーバーライド。空 DB では core-service が自動ブートストラップ：ゴールデン DDL（56 テーブル）+ 辞書/i18n シード + ドメインシード（code 単位で冪等）—— **必ず core-service を先に起動、BFF はその gRPC に依存**。

```shell
cd backend

export RUSHWIND_DATABASE_SOURCE="postgres://postgres:*Abcd123456@127.0.0.1:5432/gw_iam?sslmode=disable"
export RUSHWIND_REDIS_ADDR="127.0.0.1:6379"
export RUSHWIND_REDIS_PASSWORD="*Abcd123456"
export OIDC_ISSUER="http://127.0.0.1:7790"    # 未設定 = OIDC プロトコル面はアセンブルされない

cargo run -p core-service   # 先に起動：gRPC :7791 + プロトコル REST :7790（空 DB は自動でテーブル作成 + シード）
cargo run -p admin-api      # 管理 BFF：REST :5600 + SSE :5601 /events（CORE_GRPC_ADDR のデフォルトは http://127.0.0.1:7791）
```

- 環境変数の全リスト（`jwt_signing_key` / `OIDC_SIGNING_KEY_FILE` / `CORE_GRPC_ADDR` / `RUST_LOG` …）は [backend/AGENTS.md](./backend/AGENTS.md) を参照
- 署名鍵は**デモ鍵**：HS256 の `jwt_signing_key` デフォルト値と内蔵 OIDC devkey（`OIDC_SIGNING_KEY_FILE` 未設定時に警告付きで有効化）はソースに同梱され、機密性はない —— 実運用デプロイ前に必ず両方交換

### バックエンドの動作確認

```shell
# core の生存確認（常時マウント）
curl -s http://127.0.0.1:7790/healthz

# トークンなしでゲート付きルートを叩く → 統一 4 フィールドエラーエンベロープ（code / reason / message / metadata）
curl -s http://127.0.0.1:5600/admin/v1/users

# 管理者ログイン —— パスワードは AES-128-CBC エンベロープで運ばれる
# （"Abcd@1234" をファミリーデモ鍵でエンベロープ = 5iATn4qtWi3ej5hNxxBcEA==）
curl -s -X POST http://127.0.0.1:5600/admin/v1/login \
     -H 'Content-Type: application/json' \
     -d '{"username":"admin","password":"5iATn4qtWi3ej5hNxxBcEA=="}'

# OIDC discovery（OIDC_ISSUER の設定が必要）
curl -s http://127.0.0.1:7790/.well-known/openid-configuration
```

シードされた管理者は **`admin` / `Abcd@1234`**、`platform:admin` ロールに紐付け。ログインには追加で `sys:access_backend` 権限が必要 —— 作ったテストユーザーにこれがないと 403 になる。

### 契約同期

proto 契約はスクリプトで上流 go-wind-iam 契約ソースから同期され、MANIFEST チェックサムゲートで守られる：

```shell
bash backend/api/sync-protos.sh          # protos を同期し MANIFEST を再構築
bash backend/api/sync-protos.sh --check  # 検証ゲート（CI と同款）
```

`backend/api/protos/` の**手編集禁止** —— 契約の進化は go-wind-iam ソースリポジトリで行い、ここでは再同期する。

### スモークスイート

```shell
cd backend
bash scripts/oidc-smoke.sh   # 10 セクションの OIDC 検収：Discovery/JWKS → authorize+PKCE → 組み込みログインページ → トークングラント → リプレイ拒否 → userinfo → refresh ローテーション → M2M → secret reset
bash scripts/e2e-test.sh     # ログイン → 登録チェーン（コードは Redis から取得）→ OTP ログイン → パスワードポリシー → リスク台帳 → impersonation（9 条の再現可能アサーション）
```

`e2e-test.sh` は `REDIS_CONTAINER`（デフォルト `redis-server`）で Redis コンテナ名を受け取り、認証コードを Redis から読む —— メール/SMS チャネルは外部シームであり、コードは tracing + Redis を流れる。

### 品質ゲート

```shell
cd backend
cargo test --workspace
bash api/sync-protos.sh --check
cargo fmt -p proto -p auth -p store -p oidc -p core-service -p admin-api -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

---

## 技術スタック

<table>
<tr><th>レイヤー</th><th>技術</th></tr>
<tr><td><strong>バックエンドフレームワーク</strong></td><td><code>Rust</code>（edition 2021 / MSRV 1.81）· <code>RushWind</code> フレームワーク（git rev ピン留め）· <code>tokio</code></td></tr>
<tr><td><strong>契約パイプライン</strong></td><td><code>Protobuf</code> · <code>buf</code>（オプションはバイト忠実）· <code>prost 0.14 / pbjson 0.9</code>（protojson 互換：64bit 整数は文字列で入出力、EmitUnpopulated）· <code>tonic</code> gRPC 面</td></tr>
<tr><td><strong>ストレージ</strong></td><td><code>SeaORM 2.0</code> · <code>PostgreSQL 12+</code> · <code>Redis 7+</code>（トークンファミリー / セッション / 認証コード / MFA チャレンジ / 設定台帳）</td></tr>
<tr><td><strong>認証</strong></td><td><code>JWT HS256</code>（rushwind-authn-jwt）· <code>opaque refresh</code>（Redis verify-and-revoke ローテーション）· <code>(path, method) RBAC</code> ポリシーマッチャー（フェイルクローズド、OPA ランタイム不使用）</td></tr>
<tr><td><strong>OIDC</strong></td><td>自社開発 <code>crates/oidc</code>：RS256 コンパクト JWT / JWKS / PKCE / Discovery / logout token（<code>rsa + sha2 + pkcs8</code>、RFC 7636 公式ベクトルをピン留め）</td></tr>
<tr><td><strong>暗号</strong></td><td><code>bcrypt</code>（パスワードハッシュ）· <code>AES-128-CBC</code>（ログインエンベロープ）· <code>AES-256-GCM</code>（TOTP secret の保存）· <code>sha256</code>（client / SCIM シークレット）</td></tr>
<tr><td><strong>リアルタイム</strong></td><td><code>SSE</code> ハブ（:5601 <code>/events</code>、ユーザー単位でストリーム所有権を検証）</td></tr>
<tr><td><strong>ジェネレータ</strong></td><td><code>gen-entities.py</code>（ゴールデン DDL → エンティティツリー）· <code>gen-repos.py</code>（ドメイン仕様 → repo クアドラプル）· <code>gen-proxies.py</code>（BFF trait → プロキシテーブル）· <code>gen-menus-seed.py</code>（Go DefaultMenus → メニューシード）</td></tr>
<tr><td><strong>品質ゲート</strong></td><td><code>cargo fmt / clippy / test</code>（fmt はパッケージリスト単位）· 契約同期ゲート（<code>MANIFEST.sha256</code>）· スモークスイート（<code>oidc-smoke.sh</code> / <code>e2e-test.sh</code>）</td></tr>
</table>

---

## セキュリティモデル

| 関心事項 | 実装 |
|------|-----|
| **パスワード扱い** | フロントエンドのパスワードは AES-128-CBC エンベロープで運ばれ（Go/フロントエンドと同じ鍵）、保存時は bcrypt。クレデンシャル未命中は常にダミーハッシュ経路を通る —— 存在性がタイミングで漏れない |
| **トークン** | HS256 access JWT + opaque 64-hex refresh。Redis トークンファミリー `gwc:at/rt/bl:<ct>:<uid>:<jti>`。リフレッシュは verify-and-revoke の Lua アトミックローテーション（旧ペアは即死、リプレイ拒否）。refresh Cookie は HttpOnly で Path はリフレッシュエンドポイントに絞られる |
| **OIDC プロトコル** | PKCE 強制、リダイレクト URI はホワイトリストと完全一致、open-redirect 防御。client secret は sha256 保存・平文は最初の 1 回のみ（`secret:reset` で旧シークレットは即時無効化）。refresh ローテーションはスコープを決して拡大しない |
| **MFA** | TOTP 登録（start → confirm）、challenge/verify の半ログイン状態（Redis、5 分、3 回失敗で失効）、disable には step-up TOTP が必要、バックアップコードはバッチごと bcrypt 発行。TOTP secret は AES-256-GCM で暗号化保存 |
| **ブルートフォース** | IP + ユーザー名の二軸ログインロックアウト（5 回 / 15 分）と管理側アンロック RPC。最初の失敗からプログレッシブキャプチャが発動（`X-Captcha-Id` / `X-Captcha-Value`） |
| **アクセス制御** | `(path, method)` RBAC ポリシーゲート、フェイルクローズド：スナップショットは core から取得し、起動時にロード、ロール変更でホットリロード。テンプレート権限エンドポイントは `platform:admin` に全集合、テナント管理者テンプレートに全集合 − エンドポイントブラックリスト（Go `TenantManagerDeniedApiPrefixes` と整合）を紐付け |
| **監査** | 6 監査ドメイン（api / login / operation / data-access / permission / policy-evaluation）、BFF が fire-and-forget で書き込み。操作者帰属は bearer payload から取得。`X-Request-ID` 欠落時は生成 UUID で補填 |
| **リスク** | ログインクレデンシャル失敗（HIGH）と非アクティブアカウント試行（MEDIUM）を `sys_risk_events` に記録（フェイルオープン）。スコアリング / ブロックエンジン側は宣言済みシーム |
| **ログインゲート** | バックエンドのログインは資格情報が正しくても `sys:access_backend` 権限が必須 |

> **注意**：署名鍵（`jwt_signing_key`、OIDC devkey）はソースと一緒に配られるデモ値。実際のデプロイ前には必ず両方交換すること。

---

## 機能面

> 51 の BFF 契約面はすべてマウント済み。以下に面ごとに述べるのは、今日実際に実装されている振る舞い。宣言済みシームは[現在のステータス](#現在のステータス)を参照。

### アイデンティティ & 組織

| 機能 | 説明 |
|------|-----|
| ユーザー | ユーザードメイン + クレデンシャル（create / change / reset —— reset は行欠け時に識別子からクレデンシャル行を upsert、招待登録のセマンティクス）、デフォルト状態 NORMAL、論理削除（状態を DELETE に、`deleted_at` 記録） |
| テナント | テナントドメイン + テナント管理者テンプレート（エンドポイントブラックリストは Go 側と整合）；テナント設定 **export**（テナント/ロール/アプリ/IdP/組織/ポジションのスナップショット、`include_secrets=false` で idp 設定をマスク）と **import**（トランザクション方式のマージ：ロールは code 単位、アプリは client_id 単位、IdP は name 単位の upsert；`dry_run` は集計のみでロールバック） |
| ごみ箱 | 複数エンティティ横断のごみ箱：ILIKE フィルタ付き list、restore（`deleted_at` をクリアし状態復帰）、purge（物理削除） |
| 組織/ポジション/言語/辞書 | 組織ユニット、ポジション、言語、辞書タイプ + エントリは共有契約面を使用 |
| メニュー | Go `DefaultMenus` 由来の 61 件をシード；admin portal は実ツリーから `routes` / `perm-codes` / `initial-context` を集約 |
| アプリケーション | OIDC client 管理：`client_id` = slug + ランダム接尾辞、secret は sha256 保存で平文は 1 回のみ、`secret:reset` で旧シークレット即時無効化、`client_id` は変更不可 |
| 招待 | 招待トークン（`invite:<token>`、7 日 TTL、GETDEL の一回限り消費）；accept でユーザー作成 + 平文クレデンシャル設定 + アカウント有効化；メール応答は常に成功（チャネルシームがログに記録） |

### 認証 & セッション

| 機能 | 説明 |
|------|-----|
| ログインチェーン | パスワードログイン（AES エンベロープ → bcrypt、グラントピン止め、refresh キーセマンティクス）、OTP ログイン（アカウントをメール/電話/ユーザー名の 3 方式で特定）、impersonation（操作者ゲート + 対象状態ゲート）—— すべて 1 つの `finish_login` 収束を共用：ロックアウト計数、監査書き込み、refresh Cookie ペア |
| 登録セルフサービス | オープン登録とコード必須登録（メール占有事前チェック、ユーザー名衝突は接尾辞で解決、`REGISTER_DEFAULT_ROLE_CODES` でデフォルトロール、USERNAME/EMAIL の二重クレデンシャル行）；コードによるパスワードリセット；セルフサービスのメール再紐付け（confirm でコード検証） |
| 認証コード | シーン分離（register / reset_password / email_bind / login_otp）：6 桁、10 分 TTL、5 回失敗で失効、60 秒再送スロットル、同一 IP 時間あたり 20 回。レート制限が先に走る —— ヒットしても再送ウィンドウを消費しない |
| ロックアウト & キャプチャ | IP + ユーザー名のロックアウト（5 回 / 15 分）と get/unlock RPC。最初の失敗からプログレッシブキャプチャを強制 |
| TOTP MFA | 登録（base32 secret + otpauth URL、暗号化保存は PENDING、30 秒クールダウン）、confirm、challenge/verify、step-up 付き disable、バックアップコードのバッチ発行；BFF プロキシ面も完備 |
| セッション | オンラインセッションのビューと revoke を Redis トークンファミリーから直接組み立て（`list/revoke` × my / all / user / others）；自分の OAuth 同意アプリ（list / revoke） |
| トークン管理 | `block_token`（token または jti、TTL、応答に `blocked_until`）、`unblock_token`、`revoke_token_by_id`（ペア取り消し）、`validate_api_token`（sha256 照合 + enabled/expiry ゲート + scopes） |
| パスワードポリシー | Redis 設定面（`min_length` デフォルト 8）を user create/update、credential create/change/reset、すべての登録/リセットのパスワード設定経路に接線 |
| プロフィール | `get` / `update`、パスワード変更、認可アプリ面（consent / close） |

### OIDC / OAuth 2.0 プロトコル面（core REST :7790）

| 機能 | 説明 |
|------|-----|
| Discovery & JWKS | `/.well-known/openid-configuration` + JWKS。ローテーション用に前署名鍵ファイルをサポート |
| Authorize | リダイレクトホワイトリスト完全一致、PKCE 強制、open-redirect 防御 |
| 組み込みログインページ | サーバーレンダリング HTML —— フロントエンドゼロデプロイで参照フローが通る |
| トークングラント | `authorization_code` + PKCE、`refresh_token`（ローテーション、リプレイ拒否、スコープは決して拡大しない）、`client_credentials`（M2M） |
| Userinfo & logout | Userinfo はスコープで刈り込み；logout はセッションをクリアし back-channel logout を fire-and-forget 発火 |
| ブラウザセッション | `iam_session` Cookie（8 時間）。セッション配下の refresh 登録はキック時に連帯失効；refresh 登録は 8 時間 |
| ハウスキーピング | `oidc:auth-code-cleanup` 周期タスクが期限切れ認可コードを掃除 |

### 細粒度認可

| 機能 | 説明 |
|------|-----|
| RBAC ポリシーゲート | ロール → エンドポイントポリシースナップショットに `(path, method)` でマッチング（セグメント単位テンプレート）、フェイルクローズド、ロール sync 後にホットリロード；OPA ランタイム不使用 |
| Permission policies | エンジン定義 CRUD（ReBAC スタイルポリシー） |
| リレーションタプル | CRUD + Check / BulkWrite / Export / ListUsersForObject |
| JIT 権限昇格 | 申請 → 承認 → 有効の状態機械（重複防止、デフォルト 60 分、上限 24 時間）：`Approve` / `Revoke` / `ListActiveForUser` / `Expire` / `SyncTemporaryRole`。一時バインディングは `source=JIT` で落ちる。期限切れは周期タスクが回収 |
| 動的グループ | ルール JSON（`{"match":"all|any","conditions":[...]}`）を評価。フィールド別名とネストした `in_group_codes` は DYNAMIC バインディングから逆引き；Reconcile / ReconcileAll / Preview / ListGroupsForUser / ReconcileUser。メンバー行は `source=DYNAMIC` を記録 |

### SCIM & フェデレーション

| 機能 | 説明 |
|------|-----|
| SCIM トークン | sha256 保存 + プレフィックス表示、平文は 1 回のみ、SCIM REST フロントの検証用に `VerifyScimToken` を公開 |
| プロビジョニングターゲット | 送信プロビジョニングのターゲット CRUD |
| SCIM 2.0 ユーザー/グループ | ユーザー/グループプロビジョニングは `sys_users` / `sys_org_units` に委譲、外部 ID マッピングは `sys_scim_external_ids` |
| フェデレーション | IdP ドメインは契約レベルで実装済み；authorize/callback フローは宣言済みシーム |

### メッセージ・通知・監査 & 運用

| 機能 | 説明 |
|------|-----|
| 内部メッセージ | メッセージ CRUD + 送信（受信者行へファンアウト）+ 取り消し（REVOKED に）、受信箱の既読/状態一括操作とカウント |
| 通知チャネル | チャネル CRUD + テスト送信（`send_test` / `send_test_email`）；配信台帳の list/get |
| 通知テンプレート | テンプレート CRUD + 試しレンダリング（`render_notification_template`） |
| 通知設定 | 自分の設定（get / update）と自分のカテゴリ |
| 監視アラート | アラートルール CRUD；`evaluate` はスタブ、エンジン側を待つ |
| 監査ログ | 6 ドメイン、core の create/list/get + BFF の fire-and-forget 書き込み層 |
| 周期タスク | `sys_tasks` レジストリを起動時にシード、手書き 5 フィールド cron マッチャー（`*` / `*/n` / リスト / 範囲 / ステップ）、30 秒 tick + 分スタンプ重複排除；タスクの有効フラグは毎 tick ホット読み込み —— コンソールのトグルは即時反映。内蔵：`oidc:auth-code-cleanup`、`audit:token-cleanup`、`dynamic_group_reconcile`、`privilege_elevation_expire` |
| Hooks | 送信 webhook エンジン：設定台帳 → ディスパッチ（spawn-blocking HTTP）→ `sys_hook_deliveries`（エラー原文 + 所要時間）；`user.created`、`elevation.approved/revoked/expired`、`dynamic_group.reconciled` に接線済み |
| API トークン & ログインポリシー | マシントークン検証面；ログインポリシー設定面 |
| ヘルス | プロトコル REST（:7790）に `healthz` / `readyz` |

---

## プロジェクト構成

```text
rushwind-iam/
└── backend/
    ├── api/                          # 契約レイヤー（ビジネスロジックなし）
    │   ├── protos/                   #   ★ proto スナップショット —— バイトフリーズ、MANIFEST.sha256 ゲート、手編集禁止
    │   │   └── <domain>/service/v1/  #   13 契約ドメイン + admin BFF 面
    │   ├── buf.yaml / buf.lock       #   buf ワークスペース（Go IAM と同源、deps は commit ピン留め）
    │   ├── MANIFEST.sha256           #   契約マニフェストゲート（手編集防止）
    │   └── sync-protos.sh            #   契約同期 / --check 検証ゲート（ソース：go-wind-iam）
    ├── crates/
    │   ├── proto/                    # 契約クレート：build.rs パイプライン + auth_free.rs 認証免除ホワイトリスト（コーパスゲート）
    │   ├── store/                    # 共有データレイヤー：entities（生成、56 テーブル）/ paging / bootstrap / auth / crypto
    │   ├── auth/                     # HS256 認証ゲートクレート（4 フィールドエラーエンベロープ）
    │   └── oidc/                     # OIDC 純正ライブラリ：discovery / keys / pkce / token / devkey
    ├── vendor/                       # フレームワーク局所パッチ（rushwind-gen-http / rushwind-http-binding）—— 上流統合後に撤去
    ├── services/
    │   ├── core-service/src/
    │   │   ├── server/               #   ★ tonic レジストリ（1 ドメイン 1 add_service）+ protocol.rs（OIDC REST :7790）
    │   │   ├── service/              #   ビジネスロジック、1 ファイル 1 サービス（+ seed.rs / verification_code.rs / hook_engine.rs / periodic_tasks.rs / password_policy.rs / dynamic_group_rule.rs）
    │   │   ├── data/                 #   リポジトリレイヤー（生成クアドラプル、C: ConnectionTrait ジェネリック）
    │   │   └── token.rs              #   Redis トークンファミリー + Lua ローテーション
    │   └── admin-api/src/
    │       ├── server/rest.rs        #   REST ルートパック（mount_services!）
    │       ├── services/proxies.rs   #   生成パススループロキシテーブル（51 面）
    │       ├── services/             #   手書き面：authentication.rs / admin_portal.rs / hand_faces.rs / behaviors.rs
    │       └── token.rs              #   HttpOnly refresh Cookie ペア
    ├── scripts/                      # gen-entities.py / gen-repos.py / gen-proxies.py / gen-menus-seed.py / normalize-schema.py + oidc-smoke.sh / e2e-test.sh
    └── sql/
        ├── schema.sql                # ★ ゴールデン DDL（56 テーブル）—— エンティティの事実源
        └── seed.sql                  # 辞書 / i18n（Go default-data.sql と整合）
```

ひとことで言えば：**`api/protos/`、proto 生成面、`store::entities`、repo クアドラプル、`proxies.rs` は生成物 —— 手編集禁止；あなたが書くものは core の `service/`、BFF 手書き面、`crates/oidc`、手動マウントのプロトコル REST に住む。**

---

## アーキテクチャ

### 契約駆動の生成チェーン

```text
go-wind-iam                        上流契約ソース
        │  bash api/sync-protos.sh（バイト同期 + MANIFEST.sha256 ゲート）
        ▼
backend/api/protos/                13 契約ドメイン + admin BFF 面（バイトフリーズスナップショット）
        │  1 つの buf ワークスペースが 1 つのアノテーション付き descriptor をコンパイル
        ▼
crates/proto（build.rs、ビルド時）
        ├── prost / pbjson 型（protojson 互換コーデック、契約コーパステストでピン留め）
        ├── tonic gRPC server + client 面
        └── admin BFF 面：ルートテーブル / バインディングプラン / サービス trait / マウントグルー
        ▼
services/core-service              生成 trait 上の手書きビジネス実装
services/admin-api                 生成 proxies.rs パススルー + 手書き面（ログイン収束、集約面、設定台帳）
```

BFF proto はドメインメッセージを直接 import するため、プロキシメソッドは同名同型 —— 転送はゼロマッピング。認証免除エンドポイントは契約内で宣言（`auth_free.rs`、Go `AddWhiteList` と項目単位で整合、コーパステストが双方向でピン留め）。

### リクエストの経路

```text
browser → BFF edge（クレデンシャル付き CORS / リクエストバジェット）
        → 認証ゲート（HS256 検証；RefreshToken は意図的に認証免除にしない —— フロントエンドが能動的にリフレッシュ）
        → 生成 handler → proxies.rs パススルー（操作者/テナントメタデータは x-user-id / x-tenant-id 経由；x-forwarded-for を透過）
        → core-service service 層（context 抽出は x-md-global-tenant-id を優先）→ repo 層 → PostgreSQL / Redis
```

OIDC プロトコルトラフィックは完全に BFF を経由しない：browser → core :7790 プロトコル REST → Redis セッション/トークンストア。

### 1 つのライフサイクル、4 つのトランスポート

| チャネル | ポート | 用途 |
|------|------|------|
| REST（admin BFF） | :5600 | 管理面の全サーフェス（51 面） |
| SSE（admin BFF） | :5601 `/events` | サーバープッシュ；トークンは Bearer / `X-Token` / `?token=`、`?stream=<userId>` でクロスユーザー購読を防止 |
| REST（OIDC プロトコル） | :7790 | Discovery / JWKS / authorize / token / userinfo / logout + 組み込みログインページ + healthz/readyz |
| gRPC（内部） | :7791 | BFF が転送するドメイン面 —— 決して外部に露出しない |

### 生成コード vs 手書きコード

| 場所 | 産出元 | 手編集可否 |
|------|---------|-------|
| `backend/api/protos/**` | `sync-protos.sh` が go-wind-iam から（MANIFEST ゲート） | ❌ ソース変更後は再同期 |
| `crates/proto` 生成面 | ビルド時 `build.rs`（buf が PATH 必須） | ❌ |
| `crates/store/src/entities` | `scripts/gen-entities.py` がゴールデン DDL から | ❌ |
| `crates/store` repo クアドラプル | `scripts/gen-repos.py` | ❌ |
| `services/admin-api/src/services/proxies.rs` | `scripts/gen-proxies.py` | ❌ |
| `sql/schema.sql` | Go 側マイグレーションの pg_dump 正規化フォーマット | ✅ スキーマの事実源 —— 変更後にエンティティを再生成 |
| core `service/**` | 生成 trait 上の手書きビジネスロジック | ✅ |
| BFF 手書き面（`authentication.rs` / `admin_portal.rs` / `hand_faces.rs` / `behaviors.rs`） | 手書き BFF 関心事（ログイン収束 / portal 集約 / 設定台帳 / パッケージ形状ブリッジ） | ✅ |
| core プロトコル REST（`server/protocol.rs`） | 手動マウント、Go `protocol_server.go` をミラー | ✅ OIDC 規範パスのみ |
| `backend/vendor/**` | `rushwind-gen-http` / `rushwind-http-binding` の局所パッチ（`{data.id}` ルートテンプレートの位置化） | 一時的 —— 上流統合後に撤去 |

---

## 現在のステータス

**実装済み**（Phase 0–5：全機能面 + authentication ドメイン補完）

- 契約パイプライン：proto バイト同期（MANIFEST ゲート）→ アノテーション付き descriptor → ビルド時生成のルート / trait / マウント / プロキシ；ゴールデン DDL 56 テーブル + 冪等ブートストラップ + シード
- 2 サービストポロジ：admin BFF（REST :5600 + SSE :5601）→ core（gRPC :7791 + OIDC プロトコル REST :7790）、51/51 の BFF 契約面がマウント済み
- OIDC プロトコルフローがエンドツーエンドで（Discovery → authorize+PKCE → ログインページ → グラント → userinfo → logout+back-channel）、アプリケーション管理とブラウザセッションも完備
- 認証スイート：登録 / 認証コード / パスワードリセット / メール再紐付け / OTP ログイン / impersonation / トークン管理 / TOTP MFA / ロックアウト+キャプチャ / パスワードポリシー強制 / リスクイベント書き込み
- 細粒度認可：RBAC ポリシーゲート（フェイルクローズド）、permission policies、リレーションタプル、JIT 昇格、動的グループ
- SCIM（tokens / targets / users / groups）、テナント設定 export/import、招待、ごみ箱、内部メッセージ、通知チャネル/テンプレート/設定、6 ドメイン監査、cron マッチャー付き周期タスク、フックディスパッチエンジン
- スモーク全グリーン：`oidc-smoke.sh`（10 セクション）と `e2e-test.sh`（9 アサーション）、どちらも再現可能

**宣言済みシーム**（Unimplemented / スタブ —— 拡張面）

- プロトコルレベル：SAML IdP、CAS、CIBA、Device Flow、WebAuthn/Passkey、Federation authorize/callback、SCIM 送信 push と SCIM REST server 面、LDAP Server / Directory Sync エンジン、RADIUS
- エンジン：リスクスコアリング / ブロック実行側（書き込み側とポリシー設定面は実装済み）、監視アラート evaluate
- チャネル：メール/SMS 送出（認証コードとメールは tracing + Redis を流れる；フローはエンドツーエンドで使えるが外には出ない）；trusted devices 登録面（空リストが正しいセマンティクス）
- 静的なレスポンスマスキング：契約は `redact.v3` アノテーションを保持、フレームワークの plan-builder は `redact` v1 のみ認識 —— フレームワークが v3 をサポートした時点で接線

---

## 関連プロジェクト

- **[go-wind-iam](https://github.com/tx7do/go-wind-iam)** —— Go/Kratos 実装。本リポジトリがバイト同期している契約ソース
- **[rushwind](https://github.com/tx7do/rushwind)** —— RushWind フレームワーク monorepo：gen-http / http-binding / authn / transport-axum クレートと承認フローエンジンコア
- **[rushwind-cms](https://github.com/tx7do/rushwind-cms)** —— 本リポジトリがメソドロジーを整合させるベーススキャフォールド
- **[rushwind-admin](https://github.com/tx7do/rushwind-admin)** / **[rushwind-shop](https://github.com/tx7do/rushwind-shop)** / **[rushwind-toolkit](https://github.com/tx7do/rushwind-toolkit)** —— RushWind ファミリーの兄弟プロジェクト
- **[rust-utils](https://github.com/tx7do/rust-utils)** —— Rust ユーティリティライブラリ

---

## コミュニティ & コントリビューション

RushWind IAM へのコントリビューションを歓迎します。コードを書く前に [backend/AGENTS.md](./backend/AGENTS.md) を読んでください —— バックエンド仕様はレイヤリング規約、契約ワークフロー、ジェネレータチェーンの唯一の事実源です。バグ報告、機能要望、利用の質問は [Issues](../../issues) へ。

---

## お問い合わせ

- WeChat：`yang_lin_bo`（備考：`rushwind-iam`）

## 謝辞

[![JetBrains](https://resources.jetbrains.com/storage/products/company/brand/logos/jb_beam.svg)](https://jb.gg/OpenSource)

JetBrains による無料のオープンソースライセンス提供に感謝します。

## Star History

<a href="https://www.star-history.com/?repos=tx7do%2Frushwind-iam&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=tx7do%2Frushwind-iam&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=tx7do%2Frushwind-iam&type=date&theme=light&legend=top-left" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=tx7do%2Frushwind-iam&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

**「其の疾きこと風の如し。」** —— 孫子『孫子兵法』

</div>
