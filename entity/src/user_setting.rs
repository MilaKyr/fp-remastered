use crate::sea_orm_active_enums::ThemeType;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "user_setting")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    pub user_id: Uuid,
    #[sea_orm(default_value = "900")]
    pub session_duration_sec: i64,
    #[sea_orm(default_value = "light")]
    pub theme: ThemeType,
    #[sea_orm(default_value = "false")]
    pub otp_enabled: bool,
    #[sea_orm(default_value = "false")]
    pub otp_verified: bool,
    #[sea_orm(nullable)]
    pub otp_secret: Option<String>,
    #[sea_orm(default_value = "false")]
    pub login_history: bool,
    pub modified_at: TimeDateTime,
    #[sea_orm(
        belongs_to,
        from = "user_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub users: HasOne<crate::users::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
