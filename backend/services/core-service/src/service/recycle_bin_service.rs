//! The recycle bin service (monitor domain) — the soft-delete face
//! (the reference's recycle_bin_service.go): list deleted rows across
//! the core entities, restore (deleted_at/deleted_by cleared), purge
//! (hard delete). The reference's entity-type enum maps to the
//! soft-delete-capable tables; restore/purge are per-id.

use std::sync::Arc;

use sea_orm::{ConnectionTrait as _, DatabaseConnection, Statement};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, AppState};
use monitor_v1::recycle_bin_service_server::RecycleBinService as RecycleBinServiceTrait;
use monitor_v1::RecycleEntityType as RecycleEntity;
use monitor_v1::{
    ListRecycleBinRequest, ListRecycleBinResponse, PurgeRecycleBinItemRequest, RecycleBinItem,
    RestoreRecycleBinItemRequest,
};
use proto::proto::monitor::service::v1 as monitor_v1;

/// 实体枚举 → (表名, 名称列)。
/// (表名, 名称列)；sys_tenants 本身无 tenant_id 列——用 id。
fn entity_table(v: i32) -> Option<(&'static str, &'static str, &'static str)> {
    match RecycleEntity::try_from(v).ok()? {
        RecycleEntity::RecycleEntityUser => Some(("sys_users", "username", "tenant_id")),
        RecycleEntity::RecycleEntityRole => Some(("sys_roles", "name", "tenant_id")),
        RecycleEntity::RecycleEntityTenant => Some(("sys_tenants", "name", "id")),
        RecycleEntity::RecycleEntityApplication => Some(("iam_applications", "name", "tenant_id")),
        _ => None,
    }
}

fn quote_ident(name: &str) -> String {
    name.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
        .then(|| name.to_string())
        .ok_or(())
        .unwrap_or_else(|_| "sys_users".to_string())
}

async fn list_deleted(
    db: &DatabaseConnection,
    table: &str,
    name_col: &str,
    tenant_col: &str,
    keyword: Option<&str>,
    limit: u64,
) -> Result<Vec<(i64, String, Option<i64>, Option<i64>, Option<String>)>, Status> {
    let name_col = quote_ident(name_col);
    let table = quote_ident(table);
    let tenant_col = quote_ident(tenant_col);
    let filter = match keyword.filter(|k| !k.is_empty()) {
        Some(k) => {
            let escaped = k.replace('\'', "''");
            format!(" AND {name_col} ILIKE '%{escaped}%'")
        }
        None => String::new(),
    };
    let sql = format!(
        "SELECT id, {name_col} AS name, {tenant_col}, deleted_by, deleted_at \
         FROM {table} WHERE deleted_at IS NOT NULL{filter} ORDER BY deleted_at DESC LIMIT {limit}"
    );
    let rows = db
        .query_all_raw(Statement::from_string(
            sea_orm::DatabaseBackend::Postgres,
            sql,
        ))
        .await
        .map_err(db_status)?;
    let mut out = Vec::new();
    for row in rows {
        let id: i64 = row
            .try_get("", "id")
            .map_err(|e| Status::internal(format!("row decode: {e}")))?;
        let name: String = row.try_get("", "name").unwrap_or_default();
        let tenant_id: Option<i64> = row.try_get("", "tenant_id").ok();
        let deleted_by: Option<i64> = row.try_get("", "deleted_by").ok();
        let deleted_at: Option<chrono::DateTime<chrono::FixedOffset>> =
            row.try_get("", "deleted_at").ok();
        out.push((
            id,
            name,
            tenant_id,
            deleted_by,
            deleted_at.map(|d| d.to_rfc3339()),
        ));
    }
    Ok(out)
}

pub struct RecycleBinService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl RecycleBinServiceTrait for RecycleBinService {
    async fn list_recycle_bin(
        &self,
        request: Request<ListRecycleBinRequest>,
    ) -> Result<Response<ListRecycleBinResponse>, Status> {
        let req = request.into_inner();
        let limit = if req.limit > 0 { req.limit as u64 } else { 100 };
        let mut items = Vec::new();
        let mut total = 0i64;
        let scan: Vec<i32> = match req.entity_type {
            None | Some(0) => vec![1, 2, 3, 4], // 全实体扫描
            Some(et) => vec![et],
        };
        for et in scan {
            let Some((table, name_col, tenant_col)) = entity_table(et) else {
                continue;
            };
            for (id, name, tenant_id, deleted_by, deleted_at) in list_deleted(
                &self.state.db,
                table,
                name_col,
                tenant_col,
                req.keyword.as_deref(),
                limit,
            )
            .await?
            {
                total += 1;
                items.push(RecycleBinItem {
                    entity_type: et,
                    id,
                    name,
                    tenant_id: tenant_id.unwrap_or(0),
                    extra: String::new(),
                    deleted_at: deleted_at.and_then(|d| crate::state::ts_to_proto(d.parse().ok()?)),
                    deleted_by: deleted_by.unwrap_or(0),
                });
            }
        }
        Ok(Response::new(ListRecycleBinResponse { total, items }))
    }

    async fn restore_recycle_bin_item(
        &self,
        request: Request<RestoreRecycleBinItemRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some((table, _, _)) = entity_table(req.entity_type) else {
            return Err(bad("unsupported entity_type"));
        };
        let table = quote_ident(table);
        self.state
            .db
            .execute_raw(Statement::from_string(
                sea_orm::DatabaseBackend::Postgres,
                format!(
                    "UPDATE {table} SET deleted_at = NULL, deleted_by = NULL, \
                     status = CASE WHEN '{table}' IN ('sys_users') THEN 'NORMAL' ELSE status END \
                     WHERE id = {} AND deleted_at IS NOT NULL",
                    req.id
                ),
            ))
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn purge_recycle_bin_item(
        &self,
        request: Request<PurgeRecycleBinItemRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some((table, _, _)) = entity_table(req.entity_type) else {
            return Err(bad("unsupported entity_type"));
        };
        let table = quote_ident(table);
        self.state
            .db
            .execute_raw(Statement::from_string(
                sea_orm::DatabaseBackend::Postgres,
                format!(
                    "DELETE FROM {table} WHERE id = {} AND deleted_at IS NOT NULL",
                    req.id
                ),
            ))
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}
