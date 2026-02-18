use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "shared_profile")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    #[serde(skip_deserializing)]
    pub id: Uuid,
    #[sea_orm(unique_key = "item")]
    pub consent_id: Uuid,
    #[sea_orm(nullable)]
    pub profile_id: Option<Uuid>,
    #[sea_orm(
        belongs_to,
        from = "profile_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub profile: HasOne<super::profile::Entity>,
    #[sea_orm(
        belongs_to,
        from = "consent_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub consent: HasOne<super::consent::Entity>,
    #[sea_orm(has_many)]
    pub shared_profile_claims: HasMany<super::shared_profile_claims::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
