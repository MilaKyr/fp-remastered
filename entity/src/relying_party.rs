use crate::sea_orm_active_enums::OidcAuthMethod;
use crate::sea_orm_active_enums::TokenType;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "relying_party")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    #[serde(skip_deserializing)]
    pub id: Uuid,
    pub status_id: i32,
    pub name: String,
    #[sea_orm(column_type = "VarBinary(StringLen::None)")]
    pub logo_binary: Vec<u8>,
    #[sea_orm(column_type = "Text")]
    pub secret: String,
    #[sea_orm(column_type = "Text")]
    pub public_key: String,
    pub auth_method: OidcAuthMethod,
    pub token_type: TokenType,
    pub contact_email: String,
    pub created_at: TimeDateTime,
    #[sea_orm(nullable)]
    pub modified_at: Option<TimeDateTime>,
    #[sea_orm(has_many)]
    pub consents: HasMany<crate::consent::Entity>,
    #[sea_orm(has_many)]
    pub redirect_uris: HasMany<crate::redirect_uri::Entity>,
    #[sea_orm(has_many)]
    pub rp_claims: HasMany<crate::rp_claims::Entity>,
    #[sea_orm(has_many)]
    pub rp_documents: HasMany<crate::rp_documents::Entity>,
    #[sea_orm(
        belongs_to,
        from = "status_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "NoAction"
    )]
    pub verification_status: HasOne<crate::verification_status::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
