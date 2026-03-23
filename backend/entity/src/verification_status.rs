use crate::sea_orm_active_enums::VerificationStatus;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of verification status table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "verification_status")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    pub name: VerificationStatus,
    #[sea_orm(has_many)]
    pub relying_parties: HasMany<crate::relying_party::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
