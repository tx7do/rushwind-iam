//! Generated from the golden DDL (sql/schema.sql) — DO NOT EDIT.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "sys_monitor_alert_rules")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub created_at: Option<DateTimeWithTimeZone>,
    pub updated_at: Option<DateTimeWithTimeZone>,
    pub deleted_at: Option<DateTimeWithTimeZone>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
    pub deleted_by: Option<i64>,
    pub is_enabled: Option<bool>,
    pub remark: Option<String>,
    pub name: String,
    pub metric: Option<String>,
    pub comparator: Option<String>,
    pub threshold: i32,
    pub window_minutes: i32,
    pub severity: Option<String>,
    pub cooldown_minutes: i32,
    pub last_fired_at: Option<DateTimeWithTimeZone>,
    pub recipient_user_id: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
