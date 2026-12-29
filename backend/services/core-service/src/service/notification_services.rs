//! The notification domain services (5 faces) — channel / rule /
//! template / preference / delivery. CRUD over the golden-DDL
//! entities; `send_test_email` / `send_test` / `test_dispatch` /
//! `render_notification_template` need external systems (SMTP / metrics)
//! — Unimplemented stubs.

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::{
    internal_message_categories, notification_preferences, notification_templates,
    sys_notification_channels, sys_notification_deliveries, sys_notification_rules,
};
use store::paging::fetch_paged;

use proto::proto::notification::service::v1 as notif_v1;
use proto::proto::notification_channel::service::v1 as nch_v1;

// ── NotificationChannel（notification_channel 包）───────────────────

fn channel_proto(r: sys_notification_channels::Model) -> nch_v1::NotificationChannel {
    nch_v1::NotificationChannel {
        id: Some(r.id),
        name: Some(r.name),
        r#type: Some(match r.r#type.as_str() {
            "EMAIL" => 1,
            "WEBHOOK" => 2,
            "SMS" => 3,
            _ => 0,
        }),
        smtp_host: r.smtp_host,
        smtp_port: r.smtp_port.map(|v| v.max(0) as u32),
        smtp_username: r.smtp_username,
        ..Default::default()
    }
}

pub struct NotificationChannelService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl nch_v1::notification_channel_service_server::NotificationChannelService
    for NotificationChannelService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<nch_v1::ListNotificationChannelResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_notification_channels::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(nch_v1::ListNotificationChannelResponse {
            items: rows.into_iter().map(channel_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<nch_v1::GetNotificationChannelRequest>,
    ) -> Result<Response<nch_v1::NotificationChannel>, Status> {
        let req = request.into_inner();
        let row = sys_notification_channels::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("notification channel"))?;
        Ok(Response::new(channel_proto(row)))
    }

    async fn create(
        &self,
        request: Request<nch_v1::CreateNotificationChannelRequest>,
    ) -> Result<Response<nch_v1::NotificationChannel>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_notification_channels::ActiveModel {
            name: Set(data.name.clone().unwrap_or_default()),
            r#type: Set(String::new()),
            smtp_host: Set(data.smtp_host.clone()),
            smtp_port: Set(data.smtp_port.map(|v| v as i64)),
            smtp_username: Set(data.smtp_username.clone()),
            status: Set("ON".to_string()),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(channel_proto(row)))
    }

    async fn update(
        &self,
        request: Request<nch_v1::UpdateNotificationChannelRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_notification_channels::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("notification channel"))?;
        let mut active: sys_notification_channels::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name.clone().unwrap_or_default());
        }
        if data.smtp_host.is_some() {
            active.smtp_host = Set(data.smtp_host.clone());
        }
        if data.smtp_port.is_some() {
            active.smtp_port = Set(data.smtp_port.map(|v| v as i64));
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<nch_v1::DeleteNotificationChannelRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        sys_notification_channels::Entity::delete_by_id(req.id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn send_test_email(
        &self,
        _request: Request<nch_v1::SendTestEmailRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        Err(Status::unimplemented(
            "SMTP send requires external mail service",
        ))
    }

    async fn send_test(
        &self,
        _request: Request<nch_v1::SendTestRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        Err(Status::unimplemented(
            "channel test requires external service",
        ))
    }
}

// ── NotificationRule（notification 包）──────────────────────────────

fn rule_proto(r: sys_notification_rules::Model) -> notif_v1::NotificationRule {
    notif_v1::NotificationRule {
        id: Some(r.id),
        event_type: r.event_type.as_deref().map(|s| match s {
            "USER_CREATED" => 1,
            "LOGIN_SUCCESS" => 2,
            "LOGIN_FAILURE" => 3,
            _ => 0,
        }),
        channel: r.channel.as_deref().map(|s| match s {
            "EMAIL" => 1,
            "WEBHOOK" => 2,
            "SMS" => 3,
            _ => 0,
        }),
        is_enabled: r.is_enabled,
        remark: r.remark,
        ..Default::default()
    }
}

pub struct NotificationRuleService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl notif_v1::notification_rule_service_server::NotificationRuleService
    for NotificationRuleService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<notif_v1::ListNotificationRuleResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_notification_rules::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(notif_v1::ListNotificationRuleResponse {
            items: rows.into_iter().map(rule_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<notif_v1::GetNotificationRuleRequest>,
    ) -> Result<Response<notif_v1::NotificationRule>, Status> {
        let req = request.into_inner();
        let row = sys_notification_rules::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("notification rule"))?;
        Ok(Response::new(rule_proto(row)))
    }

    async fn create(
        &self,
        request: Request<notif_v1::CreateNotificationRuleRequest>,
    ) -> Result<Response<notif_v1::NotificationRule>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_notification_rules::ActiveModel {
            event_type: Set(data.event_type.map(|v| match v {
                1 => "USER_CREATED".to_string(),
                2 => "LOGIN_SUCCESS".to_string(),
                3 => "LOGIN_FAILURE".to_string(),
                _ => "UNKNOWN".to_string(),
            })),
            channel: Set(data.channel.map(|v| match v {
                1 => "EMAIL".to_string(),
                2 => "WEBHOOK".to_string(),
                3 => "SMS".to_string(),
                _ => "UNKNOWN".to_string(),
            })),
            is_enabled: Set(data.is_enabled.or(Some(true))),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(rule_proto(row)))
    }

    async fn update(
        &self,
        request: Request<notif_v1::UpdateNotificationRuleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_notification_rules::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("notification rule"))?;
        let mut active: sys_notification_rules::ActiveModel = row.into();
        if let Some(v) = data.event_type {
            active.event_type = Set(Some(match v {
                1 => "USER_CREATED".to_string(),
                2 => "LOGIN_SUCCESS".to_string(),
                3 => "LOGIN_FAILURE".to_string(),
                _ => "UNKNOWN".to_string(),
            }));
        }
        if let Some(v) = data.channel {
            active.channel = Set(Some(match v {
                1 => "EMAIL".to_string(),
                2 => "WEBHOOK".to_string(),
                3 => "SMS".to_string(),
                _ => "UNKNOWN".to_string(),
            }));
        }
        if data.is_enabled.is_some() {
            active.is_enabled = Set(data.is_enabled);
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<notif_v1::DeleteNotificationRuleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        sys_notification_rules::Entity::delete_by_id(req.id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn test_dispatch(
        &self,
        _request: Request<notif_v1::TestDispatchNotificationRequest>,
    ) -> Result<Response<notif_v1::TestDispatchNotificationResponse>, Status> {
        Err(Status::unimplemented(
            "test dispatch requires delivery pipeline",
        ))
    }
}

// ── NotificationTemplate（notification 包）──────────────────────────

fn template_proto(r: notification_templates::Model) -> notif_v1::NotificationTemplate {
    notif_v1::NotificationTemplate {
        id: Some(r.id),
        name: r.name,
        code: r.code,
        title_template: r.title_template,
        content_template: r.content_template,
        is_enabled: r.is_enabled,
        remark: r.remark,
        ..Default::default()
    }
}

pub struct NotificationTemplateService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl notif_v1::notification_template_service_server::NotificationTemplateService
    for NotificationTemplateService
{
    async fn list_notification_template(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<notif_v1::ListNotificationTemplateResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            notification_templates::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(notif_v1::ListNotificationTemplateResponse {
            items: rows.into_iter().map(template_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get_notification_template(
        &self,
        request: Request<notif_v1::GetNotificationTemplateRequest>,
    ) -> Result<Response<notif_v1::NotificationTemplate>, Status> {
        let req = request.into_inner();
        let Some(notif_v1::get_notification_template_request::QueryBy::Id(id)) = req.query_by
        else {
            return Err(bad("query_by required"));
        };
        let row = notification_templates::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("notification template"))?;
        Ok(Response::new(template_proto(row)))
    }

    async fn create_notification_template(
        &self,
        request: Request<notif_v1::CreateNotificationTemplateRequest>,
    ) -> Result<Response<notif_v1::NotificationTemplate>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = notification_templates::ActiveModel {
            name: Set(data.name),
            code: Set(data.code),
            title_template: Set(data.title_template),
            content_template: Set(data.content_template),
            is_enabled: Set(data.is_enabled.or(Some(true))),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(template_proto(row)))
    }

    async fn update_notification_template(
        &self,
        request: Request<notif_v1::UpdateNotificationTemplateRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = notification_templates::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("notification template"))?;
        let mut active: notification_templates::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name.clone());
        }
        if data.title_template.is_some() {
            active.title_template = Set(data.title_template.clone());
        }
        if data.content_template.is_some() {
            active.content_template = Set(data.content_template.clone());
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete_notification_template(
        &self,
        request: Request<notif_v1::DeleteNotificationTemplateRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        notification_templates::Entity::delete_by_id(req.id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn render_notification_template(
        &self,
        _request: Request<notif_v1::RenderNotificationTemplateRequest>,
    ) -> Result<Response<notif_v1::RenderNotificationTemplateResponse>, Status> {
        Err(Status::unimplemented(
            "template render requires template engine",
        ))
    }
}

// ── NotificationPreference（notification 包）────────────────────────

fn pref_proto(r: notification_preferences::Model) -> notif_v1::NotificationPreference {
    notif_v1::NotificationPreference {
        user_id: Some(r.user_id),
        quiet_enabled: Some(r.quiet_enabled),
        quiet_start_minute: Some(r.quiet_start_minute),
        quiet_end_minute: Some(r.quiet_end_minute),
        muted_category_ids: r
            .muted_category_ids
            .as_ref()
            .and_then(|j| j.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect::<Vec<i64>>())
            .unwrap_or_default(),
        updated_at: r.updated_at.and_then(crate::state::ts_to_proto),
    }
}

pub struct NotificationPreferenceService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl notif_v1::notification_preference_service_server::NotificationPreferenceService
    for NotificationPreferenceService
{
    async fn get_my_notification_preference(
        &self,
        request: Request<pbjson_types::Empty>,
    ) -> Result<Response<notif_v1::NotificationPreference>, Status> {
        let uid = crate::service::context::operator_of(request.metadata());
        let row = notification_preferences::Entity::find()
            .filter(notification_preferences::Column::UserId.eq(uid))
            .one(&self.state.db)
            .await
            .map_err(db_status)?;
        let proto = match row {
            Some(r) => pref_proto(r),
            None => notif_v1::NotificationPreference {
                user_id: Some(uid),
                quiet_enabled: Some(false),
                quiet_start_minute: Some(0),
                quiet_end_minute: Some(0),
                muted_category_ids: Vec::new(),
                updated_at: None,
            },
        };
        Ok(Response::new(proto))
    }

    async fn update_my_notification_preference(
        &self,
        request: Request<notif_v1::UpdateNotificationPreferenceRequest>,
    ) -> Result<Response<notif_v1::NotificationPreference>, Status> {
        let uid = crate::service::context::operator_of(request.metadata());
        let req = request.into_inner();
        let existing = notification_preferences::Entity::find()
            .filter(notification_preferences::Column::UserId.eq(uid))
            .one(&self.state.db)
            .await
            .map_err(db_status)?;
        if let Some(row) = existing {
            let mut active: notification_preferences::ActiveModel = row.into();
            if let Some(v) = req.quiet_enabled {
                active.quiet_enabled = Set(v);
            }
            if let Some(v) = req.quiet_start_minute {
                active.quiet_start_minute = Set(v);
            }
            if let Some(v) = req.quiet_end_minute {
                active.quiet_end_minute = Set(v);
            }
            active.updated_at = Set(Some(store::now()));
            let updated = active.update(&self.state.db).await.map_err(db_status)?;
            Ok(Response::new(pref_proto(updated)))
        } else {
            let active = notification_preferences::ActiveModel {
                user_id: Set(uid),
                quiet_enabled: Set(req.quiet_enabled.unwrap_or(false)),
                quiet_start_minute: Set(req.quiet_start_minute.unwrap_or(0)),
                quiet_end_minute: Set(req.quiet_end_minute.unwrap_or(0)),
                created_at: Set(Some(store::now())),
                ..Default::default()
            };
            let row = active.insert(&self.state.db).await.map_err(db_status)?;
            Ok(Response::new(pref_proto(row)))
        }
    }

    async fn list_my_notification_categories(
        &self,
        _request: Request<pbjson_types::Empty>,
    ) -> Result<Response<notif_v1::ListMyNotificationCategoriesResponse>, Status> {
        let cats = store::entities::internal_message_categories::Entity::find()
            .filter(internal_message_categories::Column::IsEnabled.eq(true))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        let items = cats
            .into_iter()
            .map(|c| notif_v1::NotificationCategoryItem {
                id: Some(c.id),
                name: c.name,
            })
            .collect();
        Ok(Response::new(
            notif_v1::ListMyNotificationCategoriesResponse { items },
        ))
    }
}

// ── NotificationService（delivery ledger）───────────────────────────

fn delivery_proto(r: sys_notification_deliveries::Model) -> notif_v1::NotificationDelivery {
    notif_v1::NotificationDelivery {
        id: Some(r.id),
        event_type: r.event_type.as_deref().map(|s| match s {
            "USER_CREATED" => 1,
            "LOGIN_SUCCESS" => 2,
            "LOGIN_FAILURE" => 3,
            _ => 0,
        }),
        channel: r.channel.as_deref().map(|s| match s {
            "EMAIL" => 1,
            "WEBHOOK" => 2,
            "SMS" => 3,
            _ => 0,
        }),
        recipient_user_id: r.recipient_user_id,
        status: r.status.as_deref().map(|s| match s {
            "PENDING" => 1,
            "SENT" => 2,
            "FAILED" => 3,
            _ => 0,
        }),
        ..Default::default()
    }
}

pub struct NotificationService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl notif_v1::notification_service_server::NotificationService for NotificationService {
    async fn send_direct(
        &self,
        _request: Request<notif_v1::SendDirectNotificationRequest>,
    ) -> Result<Response<notif_v1::SendNotificationResponse>, Status> {
        Err(Status::unimplemented(
            "direct send requires delivery pipeline",
        ))
    }

    async fn list_delivery(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<notif_v1::ListNotificationDeliveryResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_notification_deliveries::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(notif_v1::ListNotificationDeliveryResponse {
            items: rows.into_iter().map(delivery_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get_delivery(
        &self,
        request: Request<notif_v1::GetNotificationDeliveryRequest>,
    ) -> Result<Response<notif_v1::NotificationDelivery>, Status> {
        let req = request.into_inner();
        let row = sys_notification_deliveries::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("delivery"))?;
        Ok(Response::new(delivery_proto(row)))
    }
}
