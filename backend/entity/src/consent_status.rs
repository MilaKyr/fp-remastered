use crate::sea_orm_active_enums::ConsentStatus;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of consent_status postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "consent_status")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    #[sea_orm(unique)]
    pub name: ConsentStatus,
    #[sea_orm(has_many)]
    pub consents: HasMany<crate::consent::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
