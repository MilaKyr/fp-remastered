use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;

/**
Definition of auth postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "auth")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    #[serde(skip_deserializing)]
    pub id: Uuid,
    #[sea_orm(unique)]
    pub email: String,
    #[sea_orm(column_type = "Text")]
    pub password: String,
    #[sea_orm(column_type = "Text")]
    #[sea_orm(unique)]
    pub key: String,
    pub registered: PrimitiveDateTime,
    pub last_authenticated: PrimitiveDateTime,
    #[sea_orm(has_many)]
    pub users: HasMany<crate::users::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
