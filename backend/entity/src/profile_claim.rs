use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of profile_claim postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "profile_claim")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    #[serde(skip_deserializing)]
    pub id: Uuid,
    pub profile_id: Uuid,
    pub claim_id: i32,
    #[sea_orm(column_type = "Text", nullable)]
    pub value: String,
    pub created_at: TimeDateTime,
    #[sea_orm(nullable)]
    pub modified_at: Option<TimeDateTime>,
    #[sea_orm(
        belongs_to,
        from = "claim_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub claims: HasOne<crate::scope::Entity>,
    #[sea_orm(
        belongs_to,
        from = "profile_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub profile: HasOne<crate::profile::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
