use crate::sea_orm_active_enums::IssuedTokenType;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/**
Definition of token type postgres table
*/
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "token_type")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    #[sea_orm(unique)]
    pub name: IssuedTokenType,
    #[sea_orm(has_many)]
    pub issued_tokens: HasMany<crate::issued_token::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
