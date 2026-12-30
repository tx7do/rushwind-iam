//! The service layer — one file per gRPC service, mirroring the
//! reference's `internal/service` one-file-per-service layout. Queries
//! ride the data layer ([`crate::data`]) and the shared store crate.

pub mod api_service;
pub mod application_service;
pub mod audit_log_services;
pub mod audit_log_services2;
pub mod authentication_service;
pub mod consent_service;
pub mod constants;
pub mod context;
pub mod dict_entry_service;
pub mod dict_type_service;
pub mod directory_sync_service;
pub mod dynamic_group_rule;
pub mod federation_services;
pub mod hook_engine;
pub mod language_service;
pub mod menu_service;
pub mod mfa_service;
pub mod msg_services;
pub mod notification_services;
pub mod oidc_ext;
pub mod oidc_service;
pub mod ops_services;
pub mod org_unit_service;
pub mod password_policy;
pub mod periodic_tasks;
pub mod permission_domain_services;
pub mod permission_service;
pub mod recycle_bin_service;
pub mod role_service;
pub mod scim_service;
pub mod seed;
pub mod tenant_service;
pub mod user_credential_service;
pub mod user_profile_service;
pub mod user_service;
pub mod verification_code;
