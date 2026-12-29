//! The menu service (resource domain) — CRUD over the route tree
//! (sys_menus). The tree assembly (children nesting) rides the BFF's
//! portal face; core serves flat rows.

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, EntityTrait, PaginatorTrait, Set};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::sys_menus;
use store::paging::fetch_paged;

use proto::proto::resource::service::v1 as resource_v1;
use resource_v1::menu::Type as MenuType;
use resource_v1::{
    CountMenuResponse, CreateMenuRequest, DeleteMenuRequest, GetMenuRequest, ListMenuResponse,
    Menu, UpdateMenuRequest,
};

fn menu_type_to_str(v: i32) -> &'static str {
    MenuType::try_from(v)
        .map(|t| t.as_str_name())
        .unwrap_or("MENU")
}

fn menu_type_from_str(s: &str) -> i32 {
    match s {
        "CATALOG" => MenuType::Catalog as i32,
        "BUTTON" => MenuType::Button as i32,
        "EMBEDDED" => MenuType::Embedded as i32,
        "LINK" => MenuType::Link as i32,
        _ => MenuType::Menu as i32,
    }
}

fn status_to_str(v: i32) -> &'static str {
    if v == 0 {
        "OFF"
    } else {
        "ON"
    }
}

fn status_from_str(s: &str) -> i32 {
    if s == "OFF" {
        0
    } else {
        1
    }
}

/// jsonb → MenuMeta 字段级映射（键与 Go 侧 seed 的 meta JSON 对齐）。
fn menu_meta(json: Option<&serde_json::Value>) -> Option<resource_v1::MenuMeta> {
    let v = json?;
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_owned);
    let b = |k: &str| v.get(k).and_then(|x| x.as_bool());
    let n = |k: &str| v.get(k).and_then(|x| x.as_i64()).map(|x| x as i32);
    Some(resource_v1::MenuMeta {
        title: s("title"),
        icon: s("icon"),
        active_icon: s("activeIcon"),
        active_path: s("activePath"),
        hide_in_menu: b("hideInMenu"),
        hide_in_tab: b("hideInTab"),
        hide_in_breadcrumb: b("hideInBreadcrumb"),
        hide_children_in_menu: b("hideChildrenInMenu"),
        keep_alive: b("keepAlive"),
        iframe_src: s("iframeSrc"),
        link: s("link"),
        order: n("order"),
        ..Default::default()
    })
}

/// entity → proto。meta 列（jsonb）字段级映射。
fn menu_proto(r: sys_menus::Model) -> Menu {
    let meta = menu_meta(r.meta.as_ref());
    Menu {
        id: Some(r.id),
        status: Some(status_from_str(&r.status)),
        r#type: r.r#type.as_deref().map(menu_type_from_str),
        path: r.path,
        redirect: r.redirect,
        alias: r.alias,
        name: r.name,
        component: r.component,
        meta,
        parent_id: r.parent_id,
        created_by: r.created_by,
        updated_by: r.updated_by,
        deleted_by: r.deleted_by,
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
        deleted_at: r.deleted_at.and_then(crate::state::ts_to_proto),
        ..Default::default()
    }
}

/// MenuMeta → jsonb 写路径（camelCase 键，与读路径对称）。
fn menu_meta_json(meta: Option<&resource_v1::MenuMeta>) -> Option<serde_json::Value> {
    let m = meta?;
    Some(serde_json::json!({
        "title": m.title,
        "icon": m.icon,
        "activeIcon": m.active_icon,
        "activePath": m.active_path,
        "hideInMenu": m.hide_in_menu,
        "hideInTab": m.hide_in_tab,
        "hideInBreadcrumb": m.hide_in_breadcrumb,
        "hideChildrenInMenu": m.hide_children_in_menu,
        "keepAlive": m.keep_alive,
        "iframeSrc": m.iframe_src,
        "link": m.link,
        "order": m.order,
    }))
}

pub struct MenuService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl resource_v1::menu_service_server::MenuService for MenuService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListMenuResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_menus::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListMenuResponse {
            items: rows.into_iter().map(menu_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountMenuResponse>, Status> {
        let total = sys_menus::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(CountMenuResponse {
            count: total as i64,
        }))
    }

    async fn get(&self, request: Request<GetMenuRequest>) -> Result<Response<Menu>, Status> {
        let req = request.into_inner();
        let id = match req.query_by {
            Some(proto::proto::resource::service::v1::get_menu_request::QueryBy::Id(id)) => id,
            None => return Err(bad("query_by required")),
        };
        let row = sys_menus::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("menu"))?;
        Ok(Response::new(menu_proto(row)))
    }

    async fn create(
        &self,
        request: Request<CreateMenuRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_menus::ActiveModel {
            status: Set(data
                .status
                .map(status_to_str)
                .map(str::to_string)
                .unwrap_or_else(|| "ON".to_string())),
            r#type: Set(data.r#type.map(menu_type_to_str).map(str::to_string)),
            path: Set(data.path.clone()),
            redirect: Set(data.redirect.clone()),
            alias: Set(data.alias.clone()),
            name: Set(data.name.clone()),
            component: Set(data.component.clone()),
            meta: Set(menu_meta_json(data.meta.as_ref())),
            parent_id: Set(data.parent_id),
            created_at: Set(Some(store::now())),
            updated_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<UpdateMenuRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_menus::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("menu"))?;
        let mut active: sys_menus::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name.clone());
        }
        if data.path.is_some() {
            active.path = Set(data.path.clone());
        }
        if data.redirect.is_some() {
            active.redirect = Set(data.redirect.clone());
        }
        if data.alias.is_some() {
            active.alias = Set(data.alias.clone());
        }
        if data.component.is_some() {
            active.component = Set(data.component.clone());
        }
        if data.r#type.is_some() {
            active.r#type = Set(data.r#type.map(menu_type_to_str).map(str::to_string));
        }
        if let Some(v) = data.status {
            active.status = Set(status_to_str(v).to_string());
        }
        if data.parent_id.is_some() {
            active.parent_id = Set(data.parent_id);
        }
        if let Some(meta) = menu_meta_json(data.meta.as_ref()) {
            active.meta = Set(Some(meta));
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<DeleteMenuRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let id = match req.query_by {
            Some(proto::proto::resource::service::v1::delete_menu_request::QueryBy::Id(id)) => id,
            None => return Err(bad("query_by required")),
        };
        sys_menus::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}
