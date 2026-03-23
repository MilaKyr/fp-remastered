use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of login_history postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "login_history")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    pub user_id: Uuid,
    pub user_agent: String,
    pub date: TimeDateTime,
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
