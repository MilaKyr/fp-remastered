use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of issued_token_claim postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "issued_token_claim")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    pub issued_token_id: Uuid,
    pub shared_profile_claim_id: Uuid,
    #[sea_orm(
        belongs_to,
        from = "issued_token_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub issued_token: HasOne<crate::issued_token::Entity>,
    #[sea_orm(
        belongs_to,
        from = "shared_profile_claim_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub shared_profile_claim: HasOne<crate::shared_profile_claims::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
