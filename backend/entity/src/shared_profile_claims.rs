use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of shared_profile_claims postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "shared_profile_claims")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    #[serde(skip_deserializing)]
    pub id: Uuid,
    #[sea_orm(unique_key = "item")]
    pub consent_id: Uuid,
    #[sea_orm(unique_key = "item")]
    pub claim_id: i32,
    #[sea_orm(unique_key = "item")]
    pub status_id: i32,
    #[sea_orm(column_type = "Text")]
    pub value: String,
    #[sea_orm(column_type = "Text")]
    pub original_value: String,
    pub created_at: TimeDateTime,
    #[sea_orm(nullable)]
    pub modified_at: Option<TimeDateTime>,
    #[sea_orm(
        belongs_to,
        from = "status_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub status: HasOne<crate::consent_status::Entity>,
    #[sea_orm(
        belongs_to,
        from = "claim_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub claim: HasOne<crate::scope::Entity>,
    #[sea_orm(
        belongs_to,
        from = "consent_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub consents: HasOne<crate::consent::Entity>,
    #[sea_orm(has_many)]
    pub issued_token_claims: HasMany<crate::issued_token_claim::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
