//! The data layer — one repo file per reference repo, mirroring the
//! reference's `internal/data` layout. The sea-orm entity tree and the
//! paging pipeline live in the shared `store` crate. The four-piece
//! sections are generated (`scripts/gen-repos.py`); domain-specific
//! queries ride the service layer.

pub mod application_repo;
pub mod audit_repo;
pub mod authentication_repo;
pub mod dict_repo;
pub mod identity_repo;
pub mod internal_message_repo;
pub mod misc_repo;
pub mod notification_repo;
pub mod permission_repo;
pub mod resource_repo;
