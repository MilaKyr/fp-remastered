use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of rp_claims postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "rp_claims")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    pub rp_id: Uuid,
    pub claim_id: i32,
    pub optional: bool,
    #[sea_orm(column_type = "Text")]
    pub purpose: String,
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
        from = "rp_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub relying_party: HasOne<crate::relying_party::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
