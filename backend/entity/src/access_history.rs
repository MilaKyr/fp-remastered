use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of access_history postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "access_history")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    pub consent_id: Uuid,
    pub datetime: TimeDateTime,
    #[sea_orm(
        belongs_to,
        from = "consent_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub consent: HasOne<crate::consent::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
