use crate::data_models::RegisteredScope;
use crate::database::postgres::partial_models::RelyingPartyPartialModel;
use entity::relying_party;
use entity::sea_orm_active_enums::OidcAuthMethod;
use sea_orm::DerivePartialModel;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub enum ClientAuthorisation {
    #[default]
    #[serde(alias = "client_secret_basic")]
    ClientSecretBasic,
    #[serde(alias = "client_secret_post")]
    ClientSecretPost,
    #[serde(alias = "client_secret_jwt")]
    ClientSecretJwt,
    #[serde(alias = "private_key_jwt")]
    PrivateKeyJwt,
}

impl From<ClientAuthorisation> for OidcAuthMethod {
    fn from(value: ClientAuthorisation) -> Self {
        match value {
            ClientAuthorisation::ClientSecretBasic => OidcAuthMethod::ClientSecretBasic,
            ClientAuthorisation::ClientSecretPost => OidcAuthMethod::ClientSecretPost,
            ClientAuthorisation::ClientSecretJwt => OidcAuthMethod::ClientSecretJwt,
            ClientAuthorisation::PrivateKeyJwt => OidcAuthMethod::PrivateKeyJwt,
        }
    }
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema, DerivePartialModel,
)]
#[sea_orm(entity = "entity::relying_party::Entity")]
pub struct RelyingPartyUserBrief {
    id: Uuid,
    name: String,
    logo: String,
}

impl From<&relying_party::Model> for RelyingPartyUserBrief {
    fn from(value: &relying_party::Model) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            logo: value.logo.clone(),
        }
    }
}

impl From<&relying_party::ModelEx> for RelyingPartyUserBrief {
    fn from(value: &relying_party::ModelEx) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            logo: value.logo.clone(),
        }
    }
}

impl From<&RelyingPartyPartialModel> for RelyingPartyUserBrief {
    fn from(value: &RelyingPartyPartialModel) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            logo: value.logo.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub struct RelyingPartyEncrypted {
    pub id: Uuid,
    pub name: String,
    pub logo: String,
    pub key: String,
}

impl From<&relying_party::Model> for RelyingPartyEncrypted {
    fn from(value: &relying_party::Model) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            logo: value.logo.clone(),
            key: value.public_key.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub struct RelyingPartyConsent {
    id: Uuid,
    name: String,
    logo: String,
    key: String,
    scopes: Vec<RegisteredScope>,
}
