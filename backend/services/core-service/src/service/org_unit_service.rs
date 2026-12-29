//! The org-unit and position services (identity domain) — the org tree
//! and job faces, CRUD form. The org-scoped user lists ride the join
//! tables via their callers' increment.

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, EntityTrait, PaginatorTrait, Set};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::{sys_org_units, sys_positions};
use store::paging::fetch_paged;

use identity_v1::org_unit::Status as OrgStatus;
use identity_v1::org_unit::Type as OrgType;
use identity_v1::{
    CountOrgUnitResponse, CountPositionResponse, CreateOrgUnitRequest, CreatePositionRequest,
    DeleteOrgUnitRequest, DeletePositionRequest, GetOrgUnitRequest, GetPositionRequest,
    ListOrgUnitResponse, ListPositionResponse, OrgUnit, Position, UpdateOrgUnitRequest,
    UpdatePositionRequest,
};
use proto::proto::identity::service::v1 as identity_v1;

fn org_status_to_str(v: i32) -> &'static str {
    OrgStatus::try_from(v)
        .map(|s| s.as_str_name())
        .unwrap_or("ON")
}

fn org_status_from_str(s: &str) -> i32 {
    match s {
        "OFF" => OrgStatus::Off as i32,
        _ => OrgStatus::On as i32,
    }
}

fn org_type_to_str(v: i32) -> &'static str {
    OrgType::try_from(v)
        .map(|t| t.as_str_name())
        .unwrap_or("COMPANY")
}

fn org_type_from_str(s: &str) -> i32 {
    match s {
        "DIVISION" => OrgType::Division as i32,
        "DEPARTMENT" => OrgType::Department as i32,
        "TEAM" => OrgType::Team as i32,
        "PROJECT" => OrgType::Project as i32,
        "COMMITTEE" => OrgType::Committee as i32,
        _ => OrgType::Company as i32,
    }
}

pub fn org_unit_proto(r: sys_org_units::Model) -> OrgUnit {
    OrgUnit {
        id: Some(r.id),
        name: Some(r.name),
        code: r.code,
        r#type: Some(org_type_from_str(&r.r#type)),
        path: r.path,
        status: Some(org_status_from_str(&r.status)),
        sort_order: r.sort_order.map(|v| v as u32),
        leader_id: r.leader_id,
        tenant_id: r.tenant_id,
        remark: r.remark,
        description: r.description,
        business_scopes: r
            .business_scopes
            .as_ref()
            .and_then(|j| serde_json::from_value(j.clone()).ok())
            .unwrap_or_default(),
        external_id: r.external_id,
        is_legal_entity: r.is_legal_entity,
        registration_number: r.registration_number,
        tax_id: r.tax_id,
        legal_entity_org_id: r.legal_entity_org_id,
        address: r.address,
        phone: r.phone,
        email: r.email,
        timezone: r.timezone,
        country: r.country,
        latitude: r.latitude,
        longitude: r.longitude,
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

pub fn position_proto(r: sys_positions::Model) -> Position {
    Position {
        id: Some(r.id),
        name: Some(r.name),
        code: Some(r.code),
        sort_order: r.sort_order.map(|v| v as u32),
        status: Some(org_status_from_str(&r.status)),
        tenant_id: r.tenant_id,
        remark: r.remark,
        description: r.description,
        created_by: r.created_by,
        updated_by: r.updated_by,
        deleted_by: r.deleted_by,
        created_at: r.created_at.and_then(crate::state::ts_to_proto),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
        deleted_at: r.deleted_at.and_then(crate::state::ts_to_proto),
        ..Default::default()
    }
}

pub struct OrgUnitService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl identity_v1::org_unit_service_server::OrgUnitService for OrgUnitService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListOrgUnitResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_org_units::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListOrgUnitResponse {
            items: rows.into_iter().map(org_unit_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountOrgUnitResponse>, Status> {
        let total = sys_org_units::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(CountOrgUnitResponse {
            count: total as i64,
        }))
    }

    async fn get(&self, request: Request<GetOrgUnitRequest>) -> Result<Response<OrgUnit>, Status> {
        let req = request.into_inner();
        let Some(identity_v1::get_org_unit_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        let row = sys_org_units::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("org unit"))?;
        Ok(Response::new(org_unit_proto(row)))
    }

    async fn create(
        &self,
        request: Request<CreateOrgUnitRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_org_units::ActiveModel {
            name: Set(data.name.clone().unwrap_or_default()),
            code: Set(data.code.clone()),
            r#type: Set(data
                .r#type
                .map(org_type_to_str)
                .map(str::to_string)
                .unwrap_or_else(|| "COMPANY".to_string())),
            path: Set(data.path.clone()),
            status: Set(data
                .status
                .map(org_status_to_str)
                .map(str::to_string)
                .unwrap_or_else(|| "ON".to_string())),
            sort_order: Set(data.sort_order.map(|v| v as i64)),
            leader_id: Set(data.leader_id),
            tenant_id: Set(data.tenant_id),
            remark: Set(data.remark.clone()),
            description: Set(data.description.clone()),
            business_scopes: Set(if data.business_scopes.is_empty() {
                None
            } else {
                Some(serde_json::to_value(&data.business_scopes).unwrap_or_default())
            }),
            external_id: Set(data.external_id.clone()),
            is_legal_entity: Set(data.is_legal_entity),
            registration_number: Set(data.registration_number.clone()),
            tax_id: Set(data.tax_id.clone()),
            legal_entity_org_id: Set(data.legal_entity_org_id),
            address: Set(data.address.clone()),
            phone: Set(data.phone.clone()),
            email: Set(data.email.clone()),
            timezone: Set(data.timezone.clone()),
            country: Set(data.country.clone()),
            latitude: Set(data.latitude),
            longitude: Set(data.longitude),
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
        request: Request<UpdateOrgUnitRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_org_units::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("org unit"))?;
        let mut active: sys_org_units::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name.clone().unwrap_or_default());
        }
        if data.code.is_some() {
            active.code = Set(data.code.clone());
        }
        if let Some(v) = data.r#type {
            active.r#type = Set(org_type_to_str(v).to_string());
        }
        if data.path.is_some() {
            active.path = Set(data.path.clone());
        }
        if let Some(v) = data.status {
            active.status = Set(org_status_to_str(v).to_string());
        }
        if data.sort_order.is_some() {
            active.sort_order = Set(data.sort_order.map(|v| v as i64));
        }
        if data.leader_id.is_some() {
            active.leader_id = Set(data.leader_id);
        }
        if data.remark.is_some() {
            active.remark = Set(data.remark.clone());
        }
        if data.description.is_some() {
            active.description = Set(data.description.clone());
        }
        if !data.business_scopes.is_empty() {
            active.business_scopes = Set(Some(
                serde_json::to_value(&data.business_scopes).unwrap_or_default(),
            ));
        }
        if data.parent_id.is_some() {
            active.parent_id = Set(data.parent_id);
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<DeleteOrgUnitRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(identity_v1::delete_org_unit_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        sys_org_units::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

pub struct PositionService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl identity_v1::position_service_server::PositionService for PositionService {
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<ListPositionResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_positions::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(ListPositionResponse {
            items: rows.into_iter().map(position_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<CountPositionResponse>, Status> {
        let total = sys_positions::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(CountPositionResponse {
            count: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<GetPositionRequest>,
    ) -> Result<Response<Position>, Status> {
        let req = request.into_inner();
        let Some(identity_v1::get_position_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        let row = sys_positions::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("position"))?;
        Ok(Response::new(position_proto(row)))
    }

    async fn create(
        &self,
        request: Request<CreatePositionRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_positions::ActiveModel {
            name: Set(data.name.clone().unwrap_or_default()),
            code: Set(data.code.clone().unwrap_or_default()),
            sort_order: Set(data.sort_order.map(|v| v as i64)),
            status: Set(data
                .status
                .map(org_status_to_str)
                .map(str::to_string)
                .unwrap_or_else(|| "ON".to_string())),
            tenant_id: Set(data.tenant_id),
            remark: Set(data.remark.clone()),
            description: Set(data.description.clone()),
            created_at: Set(Some(store::now())),
            updated_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<UpdatePositionRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_positions::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("position"))?;
        let mut active: sys_positions::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name.clone().unwrap_or_default());
        }
        if data.code.is_some() {
            active.code = Set(data.code.clone().unwrap_or_default());
        }
        if data.sort_order.is_some() {
            active.sort_order = Set(data.sort_order.map(|v| v as i64));
        }
        if let Some(v) = data.status {
            active.status = Set(org_status_to_str(v).to_string());
        }
        if data.remark.is_some() {
            active.remark = Set(data.remark.clone());
        }
        if data.description.is_some() {
            active.description = Set(data.description.clone());
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<DeletePositionRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(identity_v1::delete_position_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        sys_positions::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}
