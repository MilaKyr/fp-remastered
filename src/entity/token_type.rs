use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use crate::entity::sea_orm_active_enums::IssuedTokenType;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "token_type")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    #[sea_orm(unique)]
    pub name: IssuedTokenType,
    #[sea_orm(has_many)]
    pub issued_tokens: HasMany<super::issued_token::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}