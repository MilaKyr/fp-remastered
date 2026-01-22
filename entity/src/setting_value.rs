use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "setting_value")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub setting_id: i32,
    pub value: String,
    #[sea_orm(
        belongs_to,
        from = "setting_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub setting: HasOne<crate::setting::Entity>,
    #[sea_orm(has_many)]
    pub user_settings: HasMany<crate::user_setting::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
