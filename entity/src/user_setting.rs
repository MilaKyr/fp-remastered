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
    pub setting_value_id: i32,
    pub modified_at: TimeDateTime,
    #[sea_orm(
        belongs_to,
        from = "setting_value_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub setting_value: HasOne<crate::setting_value::Entity>,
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
