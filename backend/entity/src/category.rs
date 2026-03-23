use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of category postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "category")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    #[sea_orm(unique)]
    pub name: String,
    #[sea_orm(has_many)]
    pub profiles: HasMany<crate::profile::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
