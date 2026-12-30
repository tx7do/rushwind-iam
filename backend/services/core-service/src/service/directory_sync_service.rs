//! The directory sync service (identity domain) — LDAP/AD directory
//! connector management and sync trigger. Both methods are stubs
//! awaiting the directory-connector seam (external LDAP/AD integration).

use std::sync::Arc;

use tonic::{Request, Response, Status};

use crate::state::AppState;

use identity_v1::directory_sync_service_server::DirectorySyncService as DirectorySyncServiceTrait;
use identity_v1::{ListDirectoryConnectorsResponse, SyncDirectoryRequest, SyncDirectoryResponse};
use proto::proto::identity::service::v1 as identity_v1;

pub struct DirectorySyncService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl DirectorySyncServiceTrait for DirectorySyncService {
    async fn list_directory_connectors(
        &self,
        _request: Request<pbjson_types::Empty>,
    ) -> Result<Response<ListDirectoryConnectorsResponse>, Status> {
        // 目录连接器需外部 LDAP/AD 集成（pkg/directory 接缝）。
        Ok(Response::new(ListDirectoryConnectorsResponse::default()))
    }

    async fn sync_directory(
        &self,
        _request: Request<SyncDirectoryRequest>,
    ) -> Result<Response<SyncDirectoryResponse>, Status> {
        Err(Status::unimplemented(
            "directory sync requires LDAP/AD integration",
        ))
    }
}
