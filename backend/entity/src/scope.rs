use crate::sea_orm_active_enums::ScopeType;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of scope postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "scope")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    #[sea_orm(unique)]
    pub name: ScopeType,
    #[sea_orm(has_many)]
    pub profile_claims: HasMany<super::profile_claim::Entity>,
    #[sea_orm(has_many)]
    pub rp_claims: HasMany<super::rp_claims::Entity>,
    #[sea_orm(has_many)]
    pub shared_profiles: HasMany<super::shared_profile_claims::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
