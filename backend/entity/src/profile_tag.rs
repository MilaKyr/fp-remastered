use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "profile_tag")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    pub tag_id: i32,
    pub profile_id: Uuid,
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
        from = "tag_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub tag: HasOne<crate::tag::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
