//! Config loading — parses the embedded yaml defaults
//! (`assets/data.yaml`, `assets/auth.yaml`) with env overrides, plus the
//! gRPC listener address (`CORE_GRPC_ADDR`, default :7791 — the reference
//! resolves core via registry; the port keeps a static default for
//! direct-dial deployments) and the OIDC protocol face's issuer/signing
//! key (`OIDC_ISSUER` / `OIDC_SIGNING_KEY_FILE`, Phase 2).

use rushwind_bootstrap::DurationWire;
use serde::Deserialize;

const DATA_YAML: &str = include_str!("../assets/data.yaml");
const AUTH_YAML: &str = include_str!("../assets/auth.yaml");

#[derive(Debug, Clone)]
pub struct Config {
    pub grpc_addr: String,
    pub database_source: String,
    pub redis_addr: String,
    pub redis_password: String,
    /// HS256 shared secret (verify + mint).
    pub jwt_key: String,
    /// Per-client expiries, read off the authenticator's admin / app
    /// sections (the reference's per-client profiles).
    pub admin_access_secs: i64,
    pub admin_refresh_secs: i64,
    pub app_access_secs: i64,
    pub app_refresh_secs: i64,
    /// The OIDC protocol face (Phase 2): the issuer URL and the signing
    /// key PEM path; an unconfigured issuer keeps the protocol face off.
    pub oidc_issuer: String,
    pub oidc_signing_key_file: String,
    pub oidc_prev_signing_key_file: String,
}

#[derive(Debug, Default, Deserialize)]
struct DataFile {
    data: Option<DataSection>,
}

#[derive(Debug, Default, Deserialize)]
struct DataSection {
    database: Option<DatabaseSection>,
    redis: Option<RedisSection>,
}

#[derive(Debug, Default, Deserialize)]
struct DatabaseSection {
    #[serde(default)]
    source: String,
}

#[derive(Debug, Default, Deserialize)]
struct RedisSection {
    #[serde(default)]
    addr: String,
    #[serde(default)]
    password: String,
}

#[derive(Debug, Deserialize)]
struct AuthFile {
    authenticator: Option<AuthenticatorSection>,
}

#[derive(Debug, Default, Deserialize)]
struct AuthenticatorSection {
    #[serde(default)]
    admin: Option<ClientSection>,
    #[serde(default)]
    app: Option<ClientSection>,
}

#[derive(Debug, Default, Deserialize)]
struct ClientSection {
    #[serde(default)]
    #[allow(dead_code)]
    method: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    access_token_expires: Option<DurationWire>,
    #[serde(default)]
    refresh_token_expires: Option<DurationWire>,
    #[serde(default)]
    #[allow(dead_code)]
    aes_key: String,
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let data: DataFile =
            serde_yaml::from_str(DATA_YAML).map_err(|e| format!("parse data.yaml: {e}"))?;
        let auth: AuthFile =
            serde_yaml::from_str(AUTH_YAML).map_err(|e| format!("parse auth.yaml: {e}"))?;
        let section = data.data.unwrap_or_default();
        let database = section.database.unwrap_or_default();
        let redis = section.redis.unwrap_or_default();
        let clients = auth.authenticator.unwrap_or_default();
        let admin = clients.admin.unwrap_or_default();
        let app = clients.app.unwrap_or_default();

        let secs = |d: &Option<DurationWire>, fallback: i64| {
            d.as_ref().map(|x| x.0.as_secs() as i64).unwrap_or(fallback)
        };

        Ok(Self {
            grpc_addr: std::env::var("CORE_GRPC_ADDR").unwrap_or_else(|_| "0.0.0.0:7791".into()),
            database_source: std::env::var("RUSHWIND_DATABASE_SOURCE").unwrap_or(database.source),
            redis_addr: std::env::var("RUSHWIND_REDIS_ADDR").unwrap_or(redis.addr),
            redis_password: std::env::var("RUSHWIND_REDIS_PASSWORD").unwrap_or(redis.password),
            jwt_key: std::env::var("jwt_signing_key").unwrap_or(admin.key.clone()),
            admin_access_secs: secs(&admin.access_token_expires, 5400),
            admin_refresh_secs: secs(&admin.refresh_token_expires, 43200),
            app_access_secs: secs(&app.access_token_expires, 900),
            app_refresh_secs: secs(&app.refresh_token_expires, 0),
            oidc_issuer: std::env::var("OIDC_ISSUER").unwrap_or_default(),
            oidc_signing_key_file: std::env::var("OIDC_SIGNING_KEY_FILE").unwrap_or_default(),
            oidc_prev_signing_key_file: std::env::var("OIDC_PREV_SIGNING_KEY_FILE")
                .unwrap_or_default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_carry_the_iam_ports_and_profiles() {
        // The embedded assets parse and carry the IAM defaults (gw_iam
        // database, both client profiles with the reference expiries).
        let cfg = {
            // The loader reads env only for overrides; defaults come from
            // the embedded files. Clear the override vars for determinism.
            for var in [
                "CORE_GRPC_ADDR",
                "RUSHWIND_DATABASE_SOURCE",
                "RUSHWIND_REDIS_ADDR",
                "RUSHWIND_REDIS_PASSWORD",
                "jwt_signing_key",
                "OIDC_ISSUER",
                "OIDC_SIGNING_KEY_FILE",
                "OIDC_PREV_SIGNING_KEY_FILE",
            ] {
                std::env::remove_var(var);
            }
            Config::load().unwrap()
        };
        assert_eq!(cfg.grpc_addr, "0.0.0.0:7791");
        assert!(cfg.database_source.ends_with("/gw_iam?sslmode=disable"));
        assert_eq!(cfg.admin_access_secs, 5400);
        assert_eq!(cfg.admin_refresh_secs, 43200);
        assert_eq!(cfg.app_access_secs, 900);
        assert_eq!(cfg.app_refresh_secs, 0);
        // OIDC face off until configured (Phase 2).
        assert!(cfg.oidc_issuer.is_empty());
    }
}
