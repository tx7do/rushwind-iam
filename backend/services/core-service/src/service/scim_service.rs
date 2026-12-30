//! The SCIM service (identity domain) — token management (the admin
//! console face + the inbound SCIM REST verifier), SCIM 2.0 user/group
//! CRUD delegating to the user / org-unit stores, and the outbound
//! provisioning target registry. The outbound push itself is the
//! external-client seam (an HTTP SCIM client to foreign endpoints).

use std::sync::Arc;

use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect,
    Set,
};
use sha2::{Digest, Sha256};
use tonic::{Request, Response, Status};

use crate::state::{db_status, not_found, ts_from_proto, ts_to_proto, AppState};
use store::entities::{
    sys_org_units, sys_scim_external_ids, sys_scim_provision_targets, sys_scim_tokens,
    sys_user_org_units, sys_users,
};

use id_v1::scim_service_server::ScimService as ScimServiceTrait;
use id_v1::{
    CreateProvisionTargetRequest, CreateScimGroupRequest, CreateScimTokenRequest,
    CreateScimTokenResponse, CreateScimUserRequest, DeleteProvisionTargetRequest,
    DeleteScimGroupRequest, DeleteScimTokenRequest, DeleteScimUserRequest, GetScimGroupRequest,
    GetScimUserRequest, ListProvisionTargetsRequest, ListProvisionTargetsResponse,
    ListScimGroupsRequest,
    ListScimGroupsResponse, ListScimTokensResponse, ListScimUsersRequest, ListScimUsersResponse,
    ProvisionTarget, PushAllToTargetRequest, PushGroupToTargetsRequest, PushProvisionResponse,
    PushUserToTargetsRequest, ScimGroup, ScimToken, ScimUser, SetProvisionTargetEnabledRequest,
    SetScimTokenEnabledRequest, UpdateScimGroupRequest, UpdateScimUserRequest,
    VerifyScimTokenRequest, VerifyScimTokenResponse,
};
use proto::proto::identity::service::v1 as id_v1;

fn token_proto(r: sys_scim_tokens::Model) -> ScimToken {
    ScimToken {
        id: r.id,
        tenant_id: r.tenant_id.unwrap_or(0),
        name: r.name,
        token_prefix: r.token_prefix.unwrap_or_default(),
        enabled: r.enabled,
        last_used_at: r.last_used_at.and_then(ts_to_proto),
        expires_at: r.expires_at.and_then(ts_to_proto),
        created_at: r.created_at.and_then(ts_to_proto),
    }
}

fn target_proto(r: sys_scim_provision_targets::Model) -> ProvisionTarget {
    ProvisionTarget {
        id: r.id,
        tenant_id: r.tenant_id.unwrap_or(0),
        name: r.name,
        base_url: r.base_url,
        enabled: r.enabled,
        last_synced_at: r.last_synced_at.and_then(ts_to_proto),
        last_error: r.last_error.unwrap_or_default(),
        org_unit_id: r.org_unit_id,
        created_at: r.created_at.and_then(ts_to_proto),
    }
}

fn external_id_of(
    rows: &[sys_scim_external_ids::Model],
    resource_type: &str,
    resource_id: i64,
) -> String {
    rows.iter()
        .find(|r| r.resource_type == resource_type && r.resource_id == resource_id)
        .map(|r| r.external_id.clone())
        .unwrap_or_else(|| resource_id.to_string())
}

fn user_to_scim(
    u: sys_users::Model,
    external: &str,
    email: Option<String>,
    mobile: Option<String>,
) -> ScimUser {
    ScimUser {
        id: u.id.to_string(),
        external_id: external.to_string(),
        user_name: u.username.clone().unwrap_or_default(),
        display_name: u
            .nickname
            .clone()
            .or(u.realname.clone())
            .unwrap_or_default(),
        given_name: String::new(),
        family_name: String::new(),
        email: email.unwrap_or_default(),
        mobile: mobile.unwrap_or_default(),
        title: String::new(),
        locale: String::new(),
        active: u.status.as_deref().unwrap_or("NORMAL") == "NORMAL",
        created_at: u.created_at.and_then(ts_to_proto),
        updated_at: u.updated_at.and_then(ts_to_proto),
    }
}

fn org_to_scim(
    o: sys_org_units::Model,
    external: &str,
    member_ids: Vec<String>,
) -> ScimGroup {
    ScimGroup {
        id: o.id.to_string(),
        external_id: external.to_string(),
        display_name: o.name,
        member_ids,
        created_at: o.created_at.and_then(ts_to_proto),
        updated_at: o.updated_at.and_then(ts_to_proto),
    }
}

pub struct ScimService {
    pub state: Arc<AppState>,
}

impl ScimService {
    fn hash_token(plain: &str) -> String {
        let mut h = Sha256::new();
        h.update(plain.as_bytes());
        hex::encode(h.finalize())
    }

    /// 随机明文 token（前缀 scim_ + 32 hex）。
    fn new_plain_token() -> (String, String) {
        use rand::RngCore;
        let mut bytes = [0u8; 24];
        rand::rng().fill_bytes(&mut bytes);
        let plain = format!("scim_{}", hex::encode(bytes));
        let prefix = plain[..12].to_string();
        (plain, prefix)
    }

    async fn external_rows(&self, tenant_id: i64) -> Vec<sys_scim_external_ids::Model> {
        sys_scim_external_ids::Entity::find()
            .filter(sys_scim_external_ids::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|r| tenant_id <= 0 || r.tenant_id.unwrap_or(0) == tenant_id)
            .collect()
    }

    async fn upsert_external_id(
        &self,
        tenant_id: i64,
        resource_type: &str,
        resource_id: i64,
        external_id: &str,
    ) {
        let active = sys_scim_external_ids::ActiveModel {
            tenant_id: Set((tenant_id > 0).then_some(tenant_id)),
            resource_type: Set(resource_type.to_string()),
            resource_id: Set(resource_id),
            external_id: Set(external_id.to_string()),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let _ = active.insert(&self.state.db).await;
    }

    /// 最小 SCIM filter：`userName eq "x"` / `displayName eq "x"`。
    fn parse_filter(filter: &str) -> Option<(String, String)> {
        let f = filter.trim();
        let (field, rest) = f.split_once(char::is_whitespace)?;
        let (op, value) = rest.split_once(char::is_whitespace)?;
        if !op.eq_ignore_ascii_case("eq") {
            return None;
        }
        Some((
            field.trim().to_ascii_lowercase(),
            value.trim().trim_matches('"').to_string(),
        ))
    }
}

#[async_trait::async_trait]
impl ScimServiceTrait for ScimService {
    // ── token 管理 ──────────────────────────────────────────────────

    async fn create_scim_token(
        &self,
        request: Request<CreateScimTokenRequest>,
    ) -> Result<Response<CreateScimTokenResponse>, Status> {
        let req = request.into_inner();
        let (plain, prefix) = Self::new_plain_token();
        let active = sys_scim_tokens::ActiveModel {
            tenant_id: Set((req.tenant_id > 0).then_some(req.tenant_id)),
            name: Set(req.name),
            token_hash: Set(Self::hash_token(&plain)),
            token_prefix: Set(Some(prefix)),
            enabled: Set(true),
            expires_at: Set(req.expires_at.as_ref().and_then(ts_from_proto)),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(CreateScimTokenResponse {
            token: Some(token_proto(row)),
            plain_token: plain,
        }))
    }

    async fn list_scim_tokens(
        &self,
        _request: Request<pbjson_types::Empty>,
    ) -> Result<Response<ListScimTokensResponse>, Status> {
        let rows = sys_scim_tokens::Entity::find()
            .filter(sys_scim_tokens::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(ListScimTokensResponse {
            items: rows.into_iter().map(token_proto).collect(),
        }))
    }

    async fn delete_scim_token(
        &self,
        request: Request<DeleteScimTokenRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = sys_scim_tokens::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("scim token"))?;
        let mut active: sys_scim_tokens::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn set_scim_token_enabled(
        &self,
        request: Request<SetScimTokenEnabledRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = sys_scim_tokens::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("scim token"))?;
        let mut active: sys_scim_tokens::ActiveModel = row.into();
        active.enabled = Set(req.enabled);
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn verify_scim_token(
        &self,
        request: Request<VerifyScimTokenRequest>,
    ) -> Result<Response<VerifyScimTokenResponse>, Status> {
        let req = request.into_inner();
        let hash = Self::hash_token(&req.token);
        let rows = sys_scim_tokens::Entity::find()
            .filter(sys_scim_tokens::Column::TokenHash.eq(hash))
            .filter(sys_scim_tokens::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let now = store::now();
        let hit = rows
            .into_iter()
            .find(|r| r.enabled && r.expires_at.map(|e| e > now).unwrap_or(true));
        Ok(Response::new(VerifyScimTokenResponse {
            valid: hit.is_some(),
            tenant_id: hit.as_ref().and_then(|r| r.tenant_id).unwrap_or(0),
            token_id: hit.as_ref().map(|r| r.id).unwrap_or(0),
        }))
    }

    // ── SCIM 2.0 Users（委托用户库）────────────────────────────────

    async fn list_scim_users(
        &self,
        request: Request<ListScimUsersRequest>,
    ) -> Result<Response<ListScimUsersResponse>, Status> {
        let req = request.into_inner();
        let mut q = sys_users::Entity::find()
            .filter(sys_users::Column::DeletedAt.is_null());
        if req.tenant_id > 0 {
            q = q.filter(sys_users::Column::TenantId.eq(req.tenant_id));
        }
        if let Some((field, value)) = Self::parse_filter(&req.filter) {
            q = match field.as_str() {
                "username" | "user_name" => {
                    q.filter(sys_users::Column::Username.eq(value))
                }
                "email" => q.filter(sys_users::Column::Email.eq(value)),
                _ => q,
            };
        }
        let total = q.clone().count(&self.state.db).await.map_err(db_status)?;
        let start = req.start_index.max(0) as u64;
        let count = req.count.clamp(0, 500) as u64;
        let rows = q
            .order_by_asc(sys_users::Column::Id)
            .offset(Some(start))
            .limit(Some(count))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let ext = self.external_rows(req.tenant_id).await;
        let items = rows
            .into_iter()
            .map(|u| {
                let external = external_id_of(&ext, "USER", u.id);
                user_to_scim(u, &external, None, None)
            })
            .collect();
        Ok(Response::new(ListScimUsersResponse {
            items,
            total: total as i32,
            start_index: req.start_index,
        }))
    }

    async fn get_scim_user(
        &self,
        request: Request<GetScimUserRequest>,
    ) -> Result<Response<ScimUser>, Status> {
        let req = request.into_inner();
        let Ok(uid) = req.id.parse::<i64>() else {
            return Err(not_found("scim user"));
        };
        let row = sys_users::Entity::find_by_id(uid)
            .filter(sys_users::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("scim user"))?;
        let ext = self.external_rows(req.tenant_id).await;
        let external = external_id_of(&ext, "USER", uid);
        Ok(Response::new(user_to_scim(
            row,
            &external,
            None,
            None,
        )))
    }

    async fn create_scim_user(
        &self,
        request: Request<CreateScimUserRequest>,
    ) -> Result<Response<ScimUser>, Status> {
        let req = request.into_inner();
        let Some(user) = req.user else {
            return Err(Status::invalid_argument("user required"));
        };
        let active = sys_users::ActiveModel {
            tenant_id: Set((req.tenant_id > 0).then_some(req.tenant_id)),
            username: Set(Some(user.user_name.clone())),
            nickname: Set((!user.display_name.is_empty()).then_some(user.display_name.clone())),
            email: Set((!user.email.is_empty()).then_some(user.email.clone())),
            mobile: Set((!user.mobile.is_empty()).then_some(user.mobile.clone())),
            status: Set(Some(if user.active { "NORMAL" } else { "DISABLED" }.to_string())),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        if !user.external_id.is_empty() {
            self.upsert_external_id(req.tenant_id, "USER", row.id, &user.external_id)
                .await;
        }
        Ok(Response::new(user_to_scim(
            row,
            &user.external_id,
            None,
            None,
        )))
    }

    async fn update_scim_user(
        &self,
        request: Request<UpdateScimUserRequest>,
    ) -> Result<Response<ScimUser>, Status> {
        let req = request.into_inner();
        let Ok(uid) = req.id.parse::<i64>() else {
            return Err(not_found("scim user"));
        };
        let Some(user) = req.user else {
            return Err(Status::invalid_argument("user required"));
        };
        let row = sys_users::Entity::find_by_id(uid)
            .filter(sys_users::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("scim user"))?;
        let mut active: sys_users::ActiveModel = row.into();
        if !user.user_name.is_empty() {
            active.username = Set(Some(user.user_name.clone()));
        }
        if !user.display_name.is_empty() {
            active.nickname = Set(Some(user.display_name.clone()));
        }
        if !user.email.is_empty() {
            active.email = Set(Some(user.email.clone()));
        }
        if !user.mobile.is_empty() {
            active.mobile = Set(Some(user.mobile.clone()));
        }
        active.status = Set(Some(if user.active { "NORMAL" } else { "DISABLED" }.to_string()));
        active.updated_at = Set(Some(store::now()));
        let updated = active.update(&self.state.db).await.map_err(db_status)?;
        if !user.external_id.is_empty() {
            self.upsert_external_id(req.tenant_id, "USER", uid, &user.external_id)
                .await;
        }
        Ok(Response::new(user_to_scim(
            updated,
            &user.external_id,
            None,
            None,
        )))
    }

    async fn delete_scim_user(
        &self,
        request: Request<DeleteScimUserRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Ok(uid) = req.id.parse::<i64>() else {
            return Err(not_found("scim user"));
        };
        let row = sys_users::Entity::find_by_id(uid)
            .filter(sys_users::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("scim user"))?;
        let mut active: sys_users::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    // ── SCIM 2.0 Groups（委托组织库）───────────────────────────────

    async fn list_scim_groups(
        &self,
        request: Request<ListScimGroupsRequest>,
    ) -> Result<Response<ListScimGroupsResponse>, Status> {
        let req = request.into_inner();
        let mut q = sys_org_units::Entity::find()
            .filter(sys_org_units::Column::DeletedAt.is_null());
        if req.tenant_id > 0 {
            q = q.filter(sys_org_units::Column::TenantId.eq(req.tenant_id));
        }
        if let Some((field, value)) = Self::parse_filter(&req.filter) {
            if field == "displayname" {
                q = q.filter(sys_org_units::Column::Name.eq(value));
            }
        }
        let total = q.clone().count(&self.state.db).await.map_err(db_status)?;
        let start = req.start_index.max(0) as u64;
        let count = req.count.clamp(0, 500) as u64;
        let rows = q
            .order_by_asc(sys_org_units::Column::Id)
            .offset(Some(start))
            .limit(Some(count))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let members = sys_user_org_units::Entity::find()
            .filter(sys_user_org_units::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let ext = self.external_rows(req.tenant_id).await;
        let items = rows
            .into_iter()
            .map(|o| {
                let external = external_id_of(&ext, "GROUP", o.id);
                let member_ids: Vec<String> = members
                    .iter()
                    .filter(|m| m.org_unit_id == o.id)
                    .map(|m| m.user_id.to_string())
                    .collect();
                org_to_scim(o, &external, member_ids)
            })
            .collect();
        Ok(Response::new(ListScimGroupsResponse {
            items,
            total: total as i32,
            start_index: req.start_index,
        }))
    }

    async fn get_scim_group(
        &self,
        request: Request<GetScimGroupRequest>,
    ) -> Result<Response<ScimGroup>, Status> {
        let req = request.into_inner();
        let Ok(gid) = req.id.parse::<i64>() else {
            return Err(not_found("scim group"));
        };
        let row = sys_org_units::Entity::find_by_id(gid)
            .filter(sys_org_units::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("scim group"))?;
        let members = sys_user_org_units::Entity::find()
            .filter(sys_user_org_units::Column::OrgUnitId.eq(gid))
            .filter(sys_user_org_units::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let ext = self.external_rows(req.tenant_id).await;
        let external = external_id_of(&ext, "GROUP", gid);
        let member_ids: Vec<String> = members.iter().map(|m| m.user_id.to_string()).collect();
        Ok(Response::new(org_to_scim(row, &external, member_ids)))
    }

    async fn create_scim_group(
        &self,
        request: Request<CreateScimGroupRequest>,
    ) -> Result<Response<ScimGroup>, Status> {
        let req = request.into_inner();
        let Some(group) = req.group else {
            return Err(Status::invalid_argument("group required"));
        };
        let active = sys_org_units::ActiveModel {
            tenant_id: Set((req.tenant_id > 0).then_some(req.tenant_id)),
            name: Set(group.display_name.clone()),
            status: Set("ON".to_string()),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        if !group.external_id.is_empty() {
            self.upsert_external_id(req.tenant_id, "GROUP", row.id, &group.external_id)
                .await;
        }
        Ok(Response::new(org_to_scim(row, &group.external_id, Vec::new())))
    }

    async fn update_scim_group(
        &self,
        request: Request<UpdateScimGroupRequest>,
    ) -> Result<Response<ScimGroup>, Status> {
        let req = request.into_inner();
        let Ok(gid) = req.id.parse::<i64>() else {
            return Err(not_found("scim group"));
        };
        let Some(group) = req.group else {
            return Err(Status::invalid_argument("group required"));
        };
        let row = sys_org_units::Entity::find_by_id(gid)
            .filter(sys_org_units::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("scim group"))?;
        let mut active: sys_org_units::ActiveModel = row.into();
        if !group.display_name.is_empty() {
            active.name = Set(group.display_name.clone());
        }
        active.updated_at = Set(Some(store::now()));
        let updated = active.update(&self.state.db).await.map_err(db_status)?;
        if !group.external_id.is_empty() {
            self.upsert_external_id(req.tenant_id, "GROUP", gid, &group.external_id)
                .await;
        }
        let members = sys_user_org_units::Entity::find()
            .filter(sys_user_org_units::Column::OrgUnitId.eq(gid))
            .filter(sys_user_org_units::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let member_ids: Vec<String> = members.iter().map(|m| m.user_id.to_string()).collect();
        Ok(Response::new(org_to_scim(
            updated,
            &group.external_id,
            member_ids,
        )))
    }

    async fn delete_scim_group(
        &self,
        request: Request<DeleteScimGroupRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Ok(gid) = req.id.parse::<i64>() else {
            return Err(not_found("scim group"));
        };
        let row = sys_org_units::Entity::find_by_id(gid)
            .filter(sys_org_units::Column::DeletedAt.is_null())
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("scim group"))?;
        let mut active: sys_org_units::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    // ── 出向推送目标（Outbound Provisioning）───────────────────────

    async fn create_provision_target(
        &self,
        request: Request<CreateProvisionTargetRequest>,
    ) -> Result<Response<ProvisionTarget>, Status> {
        let req = request.into_inner();
        let active = sys_scim_provision_targets::ActiveModel {
            tenant_id: Set((req.tenant_id > 0).then_some(req.tenant_id)),
            name: Set(req.name),
            base_url: Set(req.base_url),
            token: Set(Some(req.token)),
            enabled: Set(req.enabled),
            org_unit_id: Set(req.org_unit_id),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(target_proto(row)))
    }

    async fn list_provision_targets(
        &self,
        _request: Request<ListProvisionTargetsRequest>,
    ) -> Result<Response<ListProvisionTargetsResponse>, Status> {
        let rows = sys_scim_provision_targets::Entity::find()
            .filter(sys_scim_provision_targets::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(ListProvisionTargetsResponse {
            items: rows.into_iter().map(target_proto).collect(),
        }))
    }

    async fn delete_provision_target(
        &self,
        request: Request<DeleteProvisionTargetRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = sys_scim_provision_targets::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("provision target"))?;
        let mut active: sys_scim_provision_targets::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn set_provision_target_enabled(
        &self,
        request: Request<SetProvisionTargetEnabledRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = sys_scim_provision_targets::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("provision target"))?;
        let mut active: sys_scim_provision_targets::ActiveModel = row.into();
        active.enabled = Set(req.enabled);
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    // push_user / push_group / push_all：出向 SCIM HTTP 客户端接缝
    //（外部端点推送未移植——登记扩展点）。
    async fn push_user_to_targets(
        &self,
        _request: Request<PushUserToTargetsRequest>,
    ) -> Result<Response<PushProvisionResponse>, Status> {
        Err(Status::unimplemented(
            "outbound SCIM push requires the external client seam",
        ))
    }

    async fn push_group_to_targets(
        &self,
        _request: Request<PushGroupToTargetsRequest>,
    ) -> Result<Response<PushProvisionResponse>, Status> {
        Err(Status::unimplemented(
            "outbound SCIM push requires the external client seam",
        ))
    }

    async fn push_all_to_target(
        &self,
        _request: Request<PushAllToTargetRequest>,
    ) -> Result<Response<PushProvisionResponse>, Status> {
        Err(Status::unimplemented(
            "outbound SCIM push requires the external client seam",
        ))
    }
}
