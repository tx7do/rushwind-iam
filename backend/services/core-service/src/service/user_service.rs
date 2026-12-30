//! The user service (identity domain) — the reference's user_service.go,
//! CRUD face. Org/position/role enrichment rides the join tables;
//! exotic queries (org/position ID resolution) land with their callers.

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::service::constants::{
    gender_from_str, gender_to_str, user_status_from_str, user_status_to_str,
};
use crate::service::context::operator_of;
use crate::service::hook_engine;
use crate::state::{bad, db_status, not_found, AppState};
use store::entities::sys_users;
use store::paging::fetch_paged;

use proto::proto::permission::service::v1 as perm_v1;

use identity_v1::delete_user_request::QueryBy as DeleteBy;
use identity_v1::get_user_request::QueryBy;
use identity_v1::{
    CloseAccountRequest, CountUserResponse, CreateUserRequest, DeleteUserRequest, GetUserRequest,
    ListUserResponse, UpdateUserRequest, User, UserExistsRequest, UserExistsResponse,
};
use proto::proto::identity::service::v1 as identity_v1;

/// entity → proto（显式字段映射；enrichment 列表字段留默认——由调用方
/// 按需的聚合查询填充）。
pub(crate) fn user_proto(r: sys_users::Model) -> User {
    User {
        id: Some(r.id),
        tenant_id: r.tenant_id,
        username: r.username,
        nickname: r.nickname,
        realname: r.realname,
        avatar: r.avatar,
        email: r.email,
        mobile: r.mobile,
        telephone: r.telephone,
        gender: r.gender.as_deref().map(gender_from_str),
        address: r.address,
        region: r.region,
        description: r.description,
        remark: r.remark,
        last_login_at: r.last_login_at.and_then(crate::state::ts_to_proto),
        last_login_ip: r.last_login_ip,
        status: r.status.as_deref().map(user_status_from_str),
        extra_attributes: r.extra_attributes,
        locked_until: r.locked_until.and_then(crate::state::ts_to_proto),
        created_by: r.created_by,
        updated_by: r.updated_by,
        deleted_by: r.deleted_by,
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
        deleted_at: r.deleted_at.and_then(crate::state::ts_to_proto),
        ..Default::default()
    }
}

/// proto → ActiveModel（写路径的字段搬运；created/deleted 审计列由
/// 调用方决定）。
fn user_active(data: &User) -> sys_users::ActiveModel {
    sys_users::ActiveModel {
        tenant_id: Set(data.tenant_id),
        username: Set(data.username.clone()),
        nickname: Set(data.nickname.clone()),
        realname: Set(data.realname.clone()),
        avatar: Set(data.avatar.clone()),
        email: Set(data.email.clone()),
        mobile: Set(data.mobile.clone()),
        telephone: Set(data.telephone.clone()),
        gender: Set(data.gender.map(gender_to_str).map(str::to_string)),
        address: Set(data.address.clone()),
        region: Set(data.region.clone()),
        description: Set(data.description.clone()),
        remark: Set(data.remark.clone()),
        extra_attributes: Set(data.extra_attributes.clone()),
        // 状态缺省 NORMAL（ent 默认 ACTIVE 语义；邀请注册等链路不带
        // status 字段落户，空串会被登录链的 active 门拦下）。
        status: Set(Some(
            user_status_to_str(
                data.status
                    .unwrap_or(identity_v1::user::Status::Normal as i32),
            )
            .to_string(),
        )),
        ..Default::default()
    }
}

/// 角色/组织/职位聚合（BFF perm-codes 链读 roles 码列表）。
async fn user_proto_with_roles<C>(db: &C, r: sys_users::Model) -> Result<User, tonic::Status>
where
    C: sea_orm::ConnectionTrait,
{
    use store::entities::{sys_roles, sys_user_roles};
    let mut user = user_proto(r);
    let bindings = sys_user_roles::Entity::find()
        .filter(sys_user_roles::Column::UserId.eq(user.id.unwrap_or(0)))
        .all(db)
        .await
        .map_err(crate::state::db_status)?;
    let role_ids: Vec<i64> = bindings.iter().map(|b| b.role_id).collect();
    if !role_ids.is_empty() {
        let roles = sys_roles::Entity::find()
            .filter(sys_roles::Column::Id.is_in(role_ids))
            .all(db)
            .await
            .map_err(crate::state::db_status)?;
        user.role_ids = roles.iter().map(|r| r.id).collect();
        user.roles = roles.iter().filter_map(|r| r.code.clone()).collect();
        user.role_names = roles.iter().filter_map(|r| r.name.clone()).collect();
    }
    Ok(user)
}

pub struct UserService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl identity_v1::user_service_server::UserService for UserService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListUserResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_users::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListUserResponse {
            items: rows.into_iter().map(user_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountUserResponse>, Status> {
        let total = sys_users::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(CountUserResponse {
            count: total as i64,
        }))
    }

    async fn get(&self, request: Request<GetUserRequest>) -> Result<Response<User>, Status> {
        let req = request.into_inner();
        let row = match req.query_by {
            Some(QueryBy::Id(id)) => sys_users::Entity::find_by_id(id).one(&self.state.db).await,
            Some(QueryBy::Username(username)) => {
                sys_users::Entity::find()
                    .filter(sys_users::Column::Username.eq(username))
                    .one(&self.state.db)
                    .await
            }
            Some(QueryBy::Email(email)) => {
                sys_users::Entity::find()
                    .filter(sys_users::Column::Email.eq(email))
                    .one(&self.state.db)
                    .await
            }
            Some(QueryBy::Mobile(mobile)) => {
                sys_users::Entity::find()
                    .filter(sys_users::Column::Mobile.eq(mobile))
                    .one(&self.state.db)
                    .await
            }
            None => return Err(bad("query_by required")),
        }
        .map_err(db_status)?
        .ok_or_else(|| not_found("user"))?;
        let user = user_proto_with_roles(&self.state.db, row).await?;
        Ok(Response::new(user))
    }

    async fn create(&self, request: Request<CreateUserRequest>) -> Result<Response<User>, Status> {
        let operator = operator_of(request.metadata());
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = user_active(&data);
        // 密码可选（走 credential 表）；空密码 = 仅档案，不建登录凭证。
        if let Some(password) = req.password.filter(|p| !p.is_empty()) {
            let plain = store::crypto::decrypt_login_credential(&password)
                .map_err(|_| bad("invalid credential format"))?;
            crate::service::password_policy::validate(&self.state, &plain).await?;
            let hashed = store::crypto::hash_password(&plain).map_err(Status::internal)?;
            let user = active.insert(&self.state.db).await.map_err(db_status)?;
            // 改密即全端踢出（旧令牌族吊销）。
            for ct in [
                crate::token::ClientType::Admin,
                crate::token::ClientType::App,
            ] {
                let _ = self.state.tokens(ct).revoke_user_tokens(user.id).await;
            }
            let credential = store::entities::sys_user_credentials::ActiveModel {
                tenant_id: Set(user.tenant_id),
                user_id: Set(Some(user.id)),
                identity_type: Set(Some("USERNAME".to_string())),
                identifier: Set(user.username.clone()),
                credential_type: Set(Some("PASSWORD_HASH".to_string())),
                credential: Set(Some(hashed)),
                is_primary: Set(Some(true)),
                status: Set(Some("ENABLED".to_string())),
                created_at: Set(Some(store::now())),
                ..Default::default()
            };
            credential.insert(&self.state.db).await.map_err(db_status)?;
            hook_engine::emit(
                &self.state,
                "user.created",
                user.tenant_id.unwrap_or(0),
                operator,
                user.id,
            );
            let user = user_proto_with_roles(&self.state.db, user).await?;
            return Ok(Response::new(user));
        }
        let user = active.insert(&self.state.db).await.map_err(db_status)?;
        hook_engine::emit(
            &self.state,
            "user.created",
            user.tenant_id.unwrap_or(0),
            operator,
            user.id,
        );
        let user = user_proto_with_roles(&self.state.db, user).await?;
        Ok(Response::new(user))
    }

    async fn update(
        &self,
        request: Request<UpdateUserRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let operator_of_upd = operator_of(request.metadata());
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_users::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user"))?;
        let mut active: sys_users::ActiveModel = row.into();
        let src = user_active(&data);
        // update_mask 为空 → 全量覆盖显式字段；非空 → 仅 data 携带的字段
        // （protojson 解码已把未出现字段留在 None/Set 之外）。
        let fields = data_field_set(&data, req.update_mask.as_ref());
        if fields.username {
            active.username = src.username;
        }
        if fields.nickname {
            active.nickname = src.nickname;
        }
        if fields.realname {
            active.realname = src.realname;
        }
        if fields.avatar {
            active.avatar = src.avatar;
        }
        if fields.email {
            active.email = src.email;
        }
        if fields.mobile {
            active.mobile = src.mobile;
        }
        if fields.telephone {
            active.telephone = src.telephone;
        }
        if fields.gender {
            active.gender = src.gender;
        }
        if fields.address {
            active.address = src.address;
        }
        if fields.region {
            active.region = src.region;
        }
        if fields.description {
            active.description = src.description;
        }
        if fields.remark {
            active.remark = src.remark;
        }
        if fields.status {
            active.status = src.status;
        }
        if fields.extra_attributes {
            active.extra_attributes = src.extra_attributes;
        }
        if let Some(password) = req.password.filter(|p| !p.is_empty()) {
            let plain = store::crypto::decrypt_login_credential(&password)
                .map_err(|_| bad("invalid credential format"))?;
            crate::service::password_policy::validate(&self.state, &plain).await?;
            let hashed = store::crypto::hash_password(&plain).map_err(Status::internal)?;
            // 换密走 credential 表（USERNAME 行），未建凭证的用户跳过。
            if let Some(cred) = store::entities::sys_user_credentials::Entity::find()
                .filter(
                    sea_orm::Condition::all()
                        .add(store::entities::sys_user_credentials::Column::UserId.eq(req.id))
                        .add(
                            store::entities::sys_user_credentials::Column::IdentityType
                                .eq("USERNAME"),
                        ),
                )
                .one(&self.state.db)
                .await
                .map_err(db_status)?
            {
                let mut cred: store::entities::sys_user_credentials::ActiveModel = cred.into();
                cred.credential = Set(Some(hashed));
                cred.updated_at = Set(Some(store::now()));
                cred.update(&self.state.db).await.map_err(db_status)?;
            }
        }
        active.updated_at = Set(Some(store::now()));
        let updated_id = active.id.clone().unwrap();
        active.update(&self.state.db).await.map_err(db_status)?;
        // 用户属性变更 → 动态组成员增量重算（参考 ReconcileUser 增量入口）。
        {
            let svc = crate::service::permission_domain_services::DynamicGroupService {
                state: std::sync::Arc::clone(&self.state),
            };
            let rreq = tonic::Request::new(perm_v1::ReconcileDynamicGroupUserRequest {
                user_id: updated_id,
            });
            tokio::spawn(async move {
                let _ = <crate::service::permission_domain_services::DynamicGroupService
                    as perm_v1::dynamic_group_service_server::DynamicGroupService>::reconcile_user(
                    &svc, rreq,
                )
                .await;
            });
        }
        let upd_tenant = updated_id; // hook 载荷（tenant 由引擎按需空置）
        hook_engine::emit(&self.state, "user.updated", 0, operator_of_upd, upd_tenant);
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<DeleteUserRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let operator_of_upd_del = operator_of(request.metadata());
        let req = request.into_inner();
        let id = match req.query_by {
            Some(DeleteBy::Id(id)) => id,
            Some(DeleteBy::Username(username)) => {
                let row = sys_users::Entity::find()
                    .filter(sys_users::Column::Username.eq(username))
                    .one(&self.state.db)
                    .await
                    .map_err(db_status)?
                    .ok_or_else(|| not_found("user"))?;
                row.id
            }
            None => return Err(bad("query_by required")),
        };
        // 软删除（删除 = 停车）：置 deleted_at/deleted_by，硬删除走回收站 purge。
        let row = sys_users::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user"))?;
        let tenant = row.tenant_id.unwrap_or(0);
        let mut active: sys_users::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.deleted_by = Set(req.deleted_by);
        active.status = Set(Some("DISABLED".to_string()));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        // 删户即全端踢出 + 事件出站。
        for ct in [
            crate::token::ClientType::Admin,
            crate::token::ClientType::App,
        ] {
            let _ = self.state.tokens(ct).revoke_user_tokens(id).await;
        }
        hook_engine::emit(&self.state, "user.deleted", tenant, operator_of_upd_del, id);
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn close_account(
        &self,
        request: Request<CloseAccountRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        // 自助注销：仅本人（管理员删户走 delete 面）。软删 + 状态
        // CLOSED + 凭据停用 + 旧令牌族全吊销。
        let uid = operator_of(request.metadata());
        let req = request.into_inner();
        if uid <= 0 || req.user_id != uid {
            return Err(crate::state::forbidden("can only close own account"));
        }
        let row = sys_users::Entity::find_by_id(req.user_id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("user"))?;
        let mut active: sys_users::ActiveModel = row.into();
        active.deleted_at = Set(Some(store::now()));
        active.deleted_by = Set(Some(uid));
        active.status = Set(Some("CLOSED".to_string()));
        active.updated_at = Set(Some(store::now()));
        if !req.remark.clone().unwrap_or_default().is_empty() {
            active.remark = Set(req.remark);
        }
        active.update(&self.state.db).await.map_err(db_status)?;
        // 凭据停用（登录链随即失效）
        let creds = store::entities::sys_user_credentials::Entity::find()
            .filter(store::entities::sys_user_credentials::Column::UserId.eq(uid))
            .filter(store::entities::sys_user_credentials::Column::DeletedAt.is_null())
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        for cred in creds {
            let mut c: store::entities::sys_user_credentials::ActiveModel = cred.into();
            c.status = Set(Some("DISABLED".to_string()));
            c.updated_at = Set(Some(store::now()));
            c.update(&self.state.db).await.map_err(db_status)?;
        }
        // 双族令牌吊销
        for ct in [
            crate::token::ClientType::Admin,
            crate::token::ClientType::App,
        ] {
            let _ = self.state.tokens(ct).revoke_user_tokens(uid).await;
        }
        hook_engine::emit(&self.state, "user.deleted", 0, uid, uid);
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn user_exists(
        &self,
        request: Request<UserExistsRequest>,
    ) -> Result<Response<UserExistsResponse>, Status> {
        let req = request.into_inner();
        let cond = match req.query_by {
            Some(proto::proto::identity::service::v1::user_exists_request::QueryBy::Id(id)) => {
                sea_orm::Condition::all().add(sys_users::Column::Id.eq(id))
            }
            Some(proto::proto::identity::service::v1::user_exists_request::QueryBy::Username(
                username,
            )) => sea_orm::Condition::all().add(sys_users::Column::Username.eq(username)),
            None => return Err(bad("query_by required")),
        };
        let exists = sys_users::Entity::find()
            .filter(cond)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .is_some();
        Ok(Response::new(UserExistsResponse { exist: exists }))
    }
}

/// update 路径的字段命中集——update_mask 显式列出、或 data 的对应字段
/// 非 None（protojson 未出现 = None）。
#[derive(Default)]
struct UserFieldSet {
    username: bool,
    nickname: bool,
    realname: bool,
    avatar: bool,
    email: bool,
    mobile: bool,
    telephone: bool,
    gender: bool,
    address: bool,
    region: bool,
    description: bool,
    remark: bool,
    status: bool,
    extra_attributes: bool,
}

fn data_field_set(data: &User, mask: Option<&pbjson_types::FieldMask>) -> UserFieldSet {
    let mut set = UserFieldSet {
        username: data.username.is_some(),
        nickname: data.nickname.is_some(),
        realname: data.realname.is_some(),
        avatar: data.avatar.is_some(),
        email: data.email.is_some(),
        mobile: data.mobile.is_some(),
        telephone: data.telephone.is_some(),
        gender: data.gender.is_some(),
        address: data.address.is_some(),
        region: data.region.is_some(),
        description: data.description.is_some(),
        remark: data.remark.is_some(),
        status: data.status.is_some(),
        extra_attributes: data.extra_attributes.is_some(),
    };
    // 显式 mask 收窄（protojson 蛇形字段名）。
    if let Some(mask) = mask {
        let paths: Vec<&str> = mask.paths.iter().map(String::as_str).collect();
        if !paths.is_empty() {
            let hit = |name: &str| paths.contains(&name);
            set = UserFieldSet {
                username: hit("username"),
                nickname: hit("nickname"),
                realname: hit("realname"),
                avatar: hit("avatar"),
                email: hit("email"),
                mobile: hit("mobile"),
                telephone: hit("telephone"),
                gender: hit("gender"),
                address: hit("address"),
                region: hit("region"),
                description: hit("description"),
                remark: hit("remark"),
                status: hit("status"),
                extra_attributes: hit("extra_attributes"),
            };
        }
    }
    set
}
