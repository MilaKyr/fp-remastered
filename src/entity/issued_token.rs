use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "issued_token")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: Uuid,
    pub consent_id: Uuid,
    pub token_type_id: i32,
    pub associated_refresh_token_id: Option<Uuid>,
    #[sea_orm(column_type = "Text")]
    #[sea_orm(unique)]
    pub token: String,
    pub created_at: TimeDateTime,
    #[sea_orm(default_value = false)]
    pub expire_at: TimeDateTime,
    #[sea_orm(
        belongs_to,
        from = "consent_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "NoAction"
    )]
    pub consent: HasOne<super::consent::Entity>,
    #[sea_orm(
        belongs_to,
        from = "token_type_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "NoAction"
    )]
    pub token_type: HasOne<super::token::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}