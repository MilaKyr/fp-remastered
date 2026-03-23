use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of redirect_uri postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "redirect_uri")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    pub rp_id: Uuid,
    #[sea_orm(unique)]
    pub uri: String,
    pub created_at: TimeDateTime,
    #[sea_orm(nullable)]
    pub modified_at: Option<TimeDateTime>,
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
