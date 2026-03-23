use crate::database::postgres::partial_models::RelyingPartyPartialModel;
use entity::sea_orm_active_enums::OidcAuthMethod;
use sea_orm::DerivePartialModel;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/**
Rp's authentication method
*/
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

/**
Converts from sea orm type to data models type
*/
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

/**
Relying party brief description to present to user
*/
#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, DerivePartialModel,
)]
#[sea_orm(entity = "entity::relying_party::Entity")]
pub struct RelyingPartyUserBrief {
    pub id: Uuid,
    pub name: String,
    pub logo: String,
}

/**
Convert database model to RelyingPartyUserBrief
*/
impl From<&RelyingPartyPartialModel> for RelyingPartyUserBrief {
    fn from(value: &RelyingPartyPartialModel) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            logo: value.logo.clone(),
        }
    }
}

/**
Relying party information with public key for consent page
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RelyingPartyEncrypted {
    pub id: Uuid,
    pub name: String,
    pub logo: String,
    pub key: String,
}

/**
Converts from database model to RelyingPartyEncrypted
*/
impl From<&RelyingPartyPartialModel> for RelyingPartyEncrypted {
    fn from(value: &RelyingPartyPartialModel) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            logo: value.logo.clone(),
            key: value.public_key.clone().unwrap_or_default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypted_rp_from_model() {
        let rp_id = Uuid::new_v4();
        let model = RelyingPartyPartialModel {
            id: rp_id.clone(),
            name: "name".to_string(),
            logo: "logo".to_string(),
            public_key: Some("key".to_string()),
        };
        let expected = RelyingPartyEncrypted {
            id: rp_id.clone(),
            name: "name".to_string(),
            logo: "logo".to_string(),
            key: "key".to_string(),
        };
        let result = RelyingPartyEncrypted::from(&model);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_rp_brief_from_model() {
        let rp_id = Uuid::new_v4();
        let model = RelyingPartyPartialModel {
            id: rp_id.clone(),
            name: "name".to_string(),
            logo: "logo".to_string(),
            public_key: Some("key".to_string()),
        };
        let expected = RelyingPartyUserBrief {
            id: rp_id.clone(),
            name: "name".to_string(),
            logo: "logo".to_string(),
        };
        let result = RelyingPartyUserBrief::from(&model);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_client_aith_to_auth_method() {
        assert_eq!(OidcAuthMethod::ClientSecretBasic, OidcAuthMethod::from(ClientAuthorisation::ClientSecretBasic));
        assert_eq!(OidcAuthMethod::ClientSecretPost, OidcAuthMethod::from(ClientAuthorisation::ClientSecretPost));
        assert_eq!(OidcAuthMethod::ClientSecretJwt, OidcAuthMethod::from(ClientAuthorisation::ClientSecretJwt));
        assert_eq!(OidcAuthMethod::PrivateKeyJwt, OidcAuthMethod::from(ClientAuthorisation::PrivateKeyJwt));
    }
}
