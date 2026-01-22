use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "profile")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    #[serde(skip_deserializing)]
    pub id: Uuid,
    pub user_id: Uuid,
    pub category_id: i32,
    pub created_at: TimeDateTime,
    #[sea_orm(nullable)]
    pub modified_at: Option<TimeDateTime>,
    #[sea_orm(
        belongs_to,
        from = "category_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "NoAction"
    )]
    pub category: HasOne<crate::category::Entity>,
    #[sea_orm(
        belongs_to,
        from = "user_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub users: HasOne<crate::users::Entity>,
    #[sea_orm(has_many)]
    pub profile_tags: HasMany<crate::profile_tag::Entity>,
    #[sea_orm(has_many)]
    pub profile_claims: HasMany<crate::profile_claim::Entity>,
    #[sea_orm(has_many)]
    pub shared_profile: HasMany<crate::shared_profile::Entity>,

}

impl ActiveModelBehavior for ActiveModel {}
