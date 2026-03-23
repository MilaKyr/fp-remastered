use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of consent postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "consent")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    #[serde(skip_deserializing)]
    pub id: Uuid,
    #[sea_orm(unique_key = "item")]
    pub rp_id: Uuid,
    #[sea_orm(unique_key = "item")]
    pub user_id: Uuid,
    #[sea_orm(unique_key = "item")]
    pub status_id: i32,
    pub profile_id: Uuid,
    #[sea_orm(column_type = "Text")]
    pub key: String,
    pub expire_at: TimeDate,
    pub created_at: TimeDate,
    #[sea_orm(
        belongs_to,
        from = "status_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub consent_status: HasOne<crate::consent_status::Entity>,
    #[sea_orm(
        belongs_to,
        from = "rp_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub relying_party: HasOne<crate::relying_party::Entity>,
    #[sea_orm(
        belongs_to,
        from = "profile_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub profile: HasOne<crate::profile::Entity>,
    #[sea_orm(
        belongs_to,
        from = "user_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub user: HasOne<crate::users::Entity>,
    #[sea_orm(has_one)]
    pub shared_profile_claims: HasOne<crate::shared_profile_claims::Entity>,
    #[sea_orm(has_many)]
    pub access_history: HasMany<crate::access_history::Entity>,
    #[sea_orm(has_many)]
    pub issued_tokens: HasMany<crate::issued_token::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
