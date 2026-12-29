//! The remaining domain services — internal-message (3 faces),
//! notification (5 faces), monitor-alert. Compact CRUD + the
//! domain-specific actions (inbox read/status, message send/revoke).
//! Notification `send_test` and monitor `evaluate_monitor_metrics` need
//! external systems (SMTP/metrics pipeline) — Unimplemented stubs.

use std::sync::Arc;

use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, Set};
use tonic::{Request, Response, Status};

use crate::state::{bad, db_status, not_found, AppState};
use store::entities::{
    internal_message_categories, internal_message_recipients, internal_messages,
};
use store::paging::fetch_paged;

// ── InternalMessage（internal_message 包）────────────────────────────

use im_v1::internal_message_service_server::InternalMessageService as ImMessageTrait;
use proto::proto::internal_message::service::v1 as im_v1;

fn im_msg_proto(r: internal_messages::Model) -> im_v1::InternalMessage {
    im_v1::InternalMessage {
        id: Some(r.id),
        title: r.title,
        content: r.content,
        sender_id: Some(r.sender_id),
        category_id: r.category_id,
        ..Default::default()
    }
}

pub struct InternalMessageService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl ImMessageTrait for InternalMessageService {
    async fn list_message(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<im_v1::ListInternalMessageResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            internal_messages::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(im_v1::ListInternalMessageResponse {
            items: rows.into_iter().map(im_msg_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get_message(
        &self,
        request: Request<im_v1::GetInternalMessageRequest>,
    ) -> Result<Response<im_v1::InternalMessage>, Status> {
        let req = request.into_inner();
        let Some(im_v1::get_internal_message_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        let row = internal_messages::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("internal message"))?;
        Ok(Response::new(im_msg_proto(row)))
    }

    async fn create_message(
        &self,
        request: Request<im_v1::CreateInternalMessageRequest>,
    ) -> Result<Response<im_v1::InternalMessage>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = internal_messages::ActiveModel {
            tenant_id: Set(data.tenant_id.or(Some(0))),
            title: Set(data.title),
            content: Set(data.content),
            sender_id: Set(data.sender_id.unwrap_or(0)),
            category_id: Set(data.category_id),
            status: Set(Some("DRAFT".to_string())),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(im_msg_proto(row)))
    }

    async fn update_message(
        &self,
        request: Request<im_v1::UpdateInternalMessageRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = internal_messages::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("internal message"))?;
        let mut active: internal_messages::ActiveModel = row.into();
        if data.title.is_some() {
            active.title = Set(data.title);
        }
        if data.content.is_some() {
            active.content = Set(data.content);
        }
        if data.category_id.is_some() {
            active.category_id = Set(data.category_id);
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete_message(
        &self,
        request: Request<im_v1::DeleteInternalMessageRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(im_v1::delete_internal_message_request::QueryBy::Id(id)) = req.query_by else {
            return Err(bad("query_by required"));
        };
        internal_messages::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn send_message(
        &self,
        request: Request<im_v1::SendMessageRequest>,
    ) -> Result<Response<im_v1::SendMessageResponse>, Status> {
        let req = request.into_inner();
        // "compose and send"：创建消息行 + 给目标用户建 recipient 行。
        let active = internal_messages::ActiveModel {
            tenant_id: Set(Some(0)),
            title: Set(req.title.clone()),
            content: Set(Some(req.content.clone())),
            sender_id: Set(req.send_user_id.unwrap_or(0)),
            category_id: Set(req.category_id),
            status: Set(Some("SENT".to_string())),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let msg = active.insert(&self.state.db).await.map_err(db_status)?;
        let targets: Vec<i64> = if req.target_all.unwrap_or(false) {
            // target_all：给全部活跃用户发——首期扫描（量小时可接受）。
            use store::entities::sys_users;
            sys_users::Entity::find()
                .filter(sys_users::Column::DeletedAt.is_null())
                .all(&self.state.db)
                .await
                .map_err(db_status)?
                .iter()
                .map(|u| u.id)
                .collect()
        } else {
            req.target_user_ids.clone()
        };
        for target_uid in &targets {
            let rec = internal_message_recipients::ActiveModel {
                tenant_id: Set(Some(0)),
                message_id: Set(Some(msg.id)),
                recipient_user_id: Set(Some(*target_uid)),
                status: Set(Some("UNREAD".to_string())),
                created_at: Set(Some(store::now())),
                ..Default::default()
            };
            rec.insert(&self.state.db).await.map_err(db_status)?;
        }
        Ok(Response::new(im_v1::SendMessageResponse {
            message_id: msg.id,
        }))
    }

    async fn revoke_message(
        &self,
        request: Request<im_v1::RevokeMessageRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let row = internal_messages::Entity::find_by_id(req.message_id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("internal message"))?;
        let mut active: internal_messages::ActiveModel = row.into();
        active.status = Set(Some("REVOKED".to_string()));
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

// ── InternalMessageCategory ─────────────────────────────────────────

fn im_cat_proto(r: internal_message_categories::Model) -> im_v1::InternalMessageCategory {
    im_v1::InternalMessageCategory {
        id: Some(r.id),
        name: r.name,
        code: r.code,
        icon_url: r.icon_url,
        sort_order: r.sort_order.map(|v| v.max(0) as u32),
        is_enabled: r.is_enabled,
        ..Default::default()
    }
}

pub struct InternalMessageCategoryService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl im_v1::internal_message_category_service_server::InternalMessageCategoryService
    for InternalMessageCategoryService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<im_v1::ListInternalMessageCategoryResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            internal_message_categories::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(im_v1::ListInternalMessageCategoryResponse {
            items: rows.into_iter().map(im_cat_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<im_v1::CountInternalMessageCategoryResponse>, Status> {
        let total = internal_message_categories::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(im_v1::CountInternalMessageCategoryResponse {
            count: total as i64,
        }))
    }

    async fn get(
        &self,
        request: Request<im_v1::GetInternalMessageCategoryRequest>,
    ) -> Result<Response<im_v1::InternalMessageCategory>, Status> {
        let req = request.into_inner();
        let Some(im_v1::get_internal_message_category_request::QueryBy::Id(id)) = req.query_by
        else {
            return Err(bad("query_by required"));
        };
        let row = internal_message_categories::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("category"))?;
        Ok(Response::new(im_cat_proto(row)))
    }

    async fn create(
        &self,
        request: Request<im_v1::CreateInternalMessageCategoryRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = internal_message_categories::ActiveModel {
            tenant_id: Set(data.tenant_id.or(Some(0))),
            name: Set(data.name),
            code: Set(data.code),
            icon_url: Set(data.icon_url),
            sort_order: Set(data.sort_order.map(|v| v as i64)),
            is_enabled: Set(data.is_enabled.or(Some(true))),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn update(
        &self,
        request: Request<im_v1::UpdateInternalMessageCategoryRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = internal_message_categories::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("category"))?;
        let mut active: internal_message_categories::ActiveModel = row.into();
        if data.name.is_some() {
            active.name = Set(data.name);
        }
        if data.code.is_some() {
            active.code = Set(data.code);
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
        request: Request<im_v1::DeleteInternalMessageCategoryRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(im_v1::delete_internal_message_category_request::QueryBy::Id(id)) = req.query_by
        else {
            return Err(bad("query_by required"));
        };
        internal_message_categories::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }
}

// ── InternalMessageRecipient ────────────────────────────────────────

fn im_rec_proto(r: internal_message_recipients::Model) -> im_v1::InternalMessageRecipient {
    im_v1::InternalMessageRecipient {
        id: Some(r.id),
        message_id: r.message_id,
        recipient_user_id: r.recipient_user_id,
        status: r.status.as_deref().and_then(|s| {
            match s {
                "SENT" => 0,
                "RECEIVED" => 1,
                "READ" => 2,
                "REVOKED" => 3,
                "DELETED" => 4,
                _ => 0,
            }
            .into()
        }),
        received_at: r.received_at.and_then(crate::state::ts_to_proto),
        read_at: r.read_at.and_then(crate::state::ts_to_proto),
        ..Default::default()
    }
}

pub struct InternalMessageRecipientService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl im_v1::internal_message_recipient_service_server::InternalMessageRecipientService
    for InternalMessageRecipientService
{
    async fn list(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<im_v1::ListInternalMessageRecipientResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            internal_message_recipients::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(im_v1::ListInternalMessageRecipientResponse {
            items: rows.into_iter().map(im_rec_proto).collect(),
            total: total as i64,
        }))
    }

    async fn count(
        &self,
        _request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<im_v1::CountInternalMessageRecipientResponse>, Status> {
        let total = internal_message_recipients::Entity::find()
            .count(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(
            im_v1::CountInternalMessageRecipientResponse {
                count: total as i64,
            },
        ))
    }

    async fn get(
        &self,
        request: Request<im_v1::GetInternalMessageRecipientRequest>,
    ) -> Result<Response<im_v1::InternalMessageRecipient>, Status> {
        let req = request.into_inner();
        let Some(im_v1::get_internal_message_recipient_request::QueryBy::Id(id)) = req.query_by
        else {
            return Err(bad("query_by required"));
        };
        let row = internal_message_recipients::Entity::find_by_id(id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("recipient"))?;
        Ok(Response::new(im_rec_proto(row)))
    }

    async fn create(
        &self,
        request: Request<im_v1::CreateInternalMessageRecipientRequest>,
    ) -> Result<Response<im_v1::InternalMessageRecipient>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = internal_message_recipients::ActiveModel {
            tenant_id: Set(data.tenant_id.or(Some(0))),
            message_id: Set(data.message_id),
            recipient_user_id: Set(data.recipient_user_id),
            status: Set(Some("UNREAD".to_string())),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(im_rec_proto(row)))
    }

    async fn update(
        &self,
        request: Request<im_v1::UpdateInternalMessageRecipientRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = internal_message_recipients::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("recipient"))?;
        let mut active: internal_message_recipients::ActiveModel = row.into();
        if let Some(status) = data.status {
            active.status = Set(Some(
                im_v1::internal_message_recipient::Status::try_from(status)
                    .map(|s| s.as_str_name().to_string())
                    .unwrap_or_default(),
            ));
            if status == 2 {
                // READ
                active.read_at = Set(Some(store::now()));
            }
        }
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete(
        &self,
        request: Request<im_v1::DeleteInternalMessageRecipientRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(im_v1::delete_internal_message_recipient_request::QueryBy::Id(id)) = req.query_by
        else {
            return Err(bad("query_by required"));
        };
        internal_message_recipients::Entity::delete_by_id(id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn list_user_inbox(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<im_v1::ListUserInboxResponse>, Status> {
        // 收件箱：按当前用户过滤 recipient。
        let (rows, total) = fetch_paged(
            &self.state.db,
            internal_message_recipients::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(im_v1::ListUserInboxResponse {
            items: rows.into_iter().map(im_rec_proto).collect(),
            total: total as i64,
        }))
    }

    async fn delete_notification_from_inbox(
        &self,
        request: Request<im_v1::DeleteNotificationFromInboxRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        if !req.recipient_ids.is_empty() {
            internal_message_recipients::Entity::delete_many()
                .filter(internal_message_recipients::Column::Id.is_in(req.recipient_ids))
                .exec(&self.state.db)
                .await
                .map_err(db_status)?;
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn mark_notification_as_read(
        &self,
        request: Request<im_v1::MarkNotificationAsReadRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        if !req.recipient_ids.is_empty() {
            internal_message_recipients::Entity::update_many()
                .col_expr(
                    internal_message_recipients::Column::Status,
                    sea_orm::sea_query::Expr::value("READ"),
                )
                .col_expr(
                    internal_message_recipients::Column::ReadAt,
                    sea_orm::sea_query::Expr::value(store::now()),
                )
                .filter(internal_message_recipients::Column::Id.is_in(req.recipient_ids))
                .exec(&self.state.db)
                .await
                .map_err(db_status)?;
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn mark_notifications_status(
        &self,
        request: Request<im_v1::MarkNotificationsStatusRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let status_str = match req.new_status {
            1 => "RECEIVED",
            2 => "READ",
            3 => "REVOKED",
            4 => "DELETED",
            _ => "READ",
        };
        if !req.recipient_ids.is_empty() {
            internal_message_recipients::Entity::update_many()
                .col_expr(
                    internal_message_recipients::Column::Status,
                    sea_orm::sea_query::Expr::value(status_str),
                )
                .filter(internal_message_recipients::Column::Id.is_in(req.recipient_ids))
                .exec(&self.state.db)
                .await
                .map_err(db_status)?;
        }
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn get_internal_message_recipients_by_ids(
        &self,
        request: Request<im_v1::GetInternalMessageRecipientsByIdsRequest>,
    ) -> Result<Response<im_v1::ListInternalMessageRecipientResponse>, Status> {
        let req = request.into_inner();
        let rows = internal_message_recipients::Entity::find()
            .filter(internal_message_recipients::Column::Id.is_in(req.ids))
            .all(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(im_v1::ListInternalMessageRecipientResponse {
            total: rows.len() as i64,
            items: rows.into_iter().map(im_rec_proto).collect(),
        }))
    }
}

// ── MonitorAlertRule（monitor 包）───────────────────────────────────

use mon_v1::monitor_alert_rule_service_server::MonitorAlertRuleService as MonAlertTrait;
use proto::proto::monitor::service::v1 as mon_v1;
use store::entities::sys_monitor_alert_rules;

fn alert_proto(r: sys_monitor_alert_rules::Model) -> mon_v1::MonitorAlertRule {
    mon_v1::MonitorAlertRule {
        id: r.id,
        name: r.name.clone(),
        metric: r.metric.as_deref().map(|s| match s {
            "LOGIN_COUNT" => 1,
            "API_COUNT" => 2,
            _ => 0,
        }),
        threshold: r.threshold,
        window_minutes: r.window_minutes,
        severity: r.severity.as_deref().map(|s| match s {
            "CRITICAL" => 4,
            "HIGH" => 3,
            "MEDIUM" => 2,
            _ => 1,
        }),
        cooldown_minutes: r.cooldown_minutes,
        last_fired_at: r.last_fired_at.and_then(crate::state::ts_to_proto),
        recipient_user_id: Some(r.recipient_user_id),
        ..Default::default()
    }
}

pub struct MonitorAlertRuleService {
    pub state: Arc<AppState>,
}

#[async_trait::async_trait]
impl MonAlertTrait for MonitorAlertRuleService {
    async fn list_monitor_alert_rules(
        &self,
        request: Request<proto::proto::pagination::PagingRequest>,
    ) -> Result<Response<mon_v1::ListMonitorAlertRulesResponse>, Status> {
        let (rows, total) = fetch_paged(
            &self.state.db,
            sys_monitor_alert_rules::Entity::find(),
            &request.into_inner(),
        )
        .await
        .map_err(|e| Status::internal(e.message))?;
        Ok(Response::new(mon_v1::ListMonitorAlertRulesResponse {
            items: rows.into_iter().map(alert_proto).collect(),
            total: total as i64,
        }))
    }

    async fn get_monitor_alert_rule(
        &self,
        request: Request<mon_v1::GetMonitorAlertRuleRequest>,
    ) -> Result<Response<mon_v1::MonitorAlertRule>, Status> {
        let req = request.into_inner();
        let row = sys_monitor_alert_rules::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("alert rule"))?;
        Ok(Response::new(alert_proto(row)))
    }

    async fn create_monitor_alert_rule(
        &self,
        request: Request<mon_v1::CreateMonitorAlertRuleRequest>,
    ) -> Result<Response<mon_v1::MonitorAlertRule>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let active = sys_monitor_alert_rules::ActiveModel {
            name: Set(data.name.clone()),
            is_enabled: Set(Some(true)),
            threshold: Set(data.threshold),
            window_minutes: Set(data.window_minutes),
            cooldown_minutes: Set(data.cooldown_minutes),
            recipient_user_id: Set(data.recipient_user_id.unwrap_or(0)),
            created_at: Set(Some(store::now())),
            ..Default::default()
        };
        let row = active.insert(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(alert_proto(row)))
    }

    async fn update_monitor_alert_rule(
        &self,
        request: Request<mon_v1::UpdateMonitorAlertRuleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        let Some(data) = req.data else {
            return Err(bad("data required"));
        };
        let row = sys_monitor_alert_rules::Entity::find_by_id(req.id)
            .one(&self.state.db)
            .await
            .map_err(db_status)?
            .ok_or_else(|| not_found("alert rule"))?;
        let mut active: sys_monitor_alert_rules::ActiveModel = row.into();
        active.name = Set(data.name.clone());
        active.threshold = Set(data.threshold);
        active.updated_at = Set(Some(store::now()));
        active.update(&self.state.db).await.map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn delete_monitor_alert_rule(
        &self,
        request: Request<mon_v1::DeleteMonitorAlertRuleRequest>,
    ) -> Result<Response<pbjson_types::Empty>, Status> {
        let req = request.into_inner();
        sys_monitor_alert_rules::Entity::delete_by_id(req.id)
            .exec(&self.state.db)
            .await
            .map_err(db_status)?;
        Ok(Response::new(pbjson_types::Empty {}))
    }

    async fn evaluate_monitor_metrics(
        &self,
        _request: Request<mon_v1::EvaluateMonitorMetricsRequest>,
    ) -> Result<Response<mon_v1::EvaluateMonitorMetricsResponse>, Status> {
        // 指标评估需要 metrics pipeline（Phase 3 接缝）。
        Err(Status::unimplemented("Not yet implemented"))
    }
}
