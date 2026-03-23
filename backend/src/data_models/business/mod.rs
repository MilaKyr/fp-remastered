use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;
use entity::sea_orm_active_enums::OidcAuthMethod;
use crate::database::postgres::partial_models::ClientCredentials as DbClientCredentials;

/**
Client email
*/
#[derive(Debug, Serialize, Deserialize)]
pub struct ClientEmail {
    pub email: String,
}

/**
Client login credentials
*/
#[derive(Debug, Serialize, Deserialize)]
pub struct ClientLogin {
    pub email: String,
    pub code: String,
}

/**
Verification status
*/
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum VerificationStatus {
    Verified,
    Failed,
    InReview,
    VerificationNeeded,
}

/**
implements the conversion from sea orm type to data models type
*/
impl From<&entity::sea_orm_active_enums::VerificationStatus> for VerificationStatus {
    fn from(o: &entity::sea_orm_active_enums::VerificationStatus) -> Self {
        match o {
            entity::sea_orm_active_enums::VerificationStatus::Accepted => VerificationStatus::Verified,
            entity::sea_orm_active_enums::VerificationStatus::Denied => VerificationStatus::Failed,
            entity::sea_orm_active_enums::VerificationStatus::InReview => VerificationStatus::InReview,
            entity::sea_orm_active_enums::VerificationStatus::VerificationNeeded => VerificationStatus::VerificationNeeded,
        }
    }
}

/**
OIDC authentication methods
*/
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq)]
pub enum OIDCAuthMethod {
    #[serde(rename(serialize = "Secret Basic"), alias="Secret Basic")]
    SecretBasic,
    #[serde(rename(serialize = "Secret POST"), alias="Secret POST")]
    SecretPost,
    #[serde(rename(serialize = "Secret JWT"), alias="Secret JWT")]
    SecretJwt,
    #[serde(rename(serialize = "Private JWT"), alias="Private JWT")]
    PrivateJwt,
}

/**
Implements conversion from sea orm type to data models type
*/
impl From<&OidcAuthMethod> for OIDCAuthMethod {
    fn from(o: &OidcAuthMethod) -> Self {
        match o {
            OidcAuthMethod::ClientSecretBasic => OIDCAuthMethod::SecretBasic,
            OidcAuthMethod::ClientSecretPost => OIDCAuthMethod::SecretPost,
            OidcAuthMethod::ClientSecretJwt => OIDCAuthMethod::SecretJwt,
            OidcAuthMethod::PrivateKeyJwt => OIDCAuthMethod::PrivateJwt,
        }
    }
}

/**
Implements conversion from data model type to sea orm type
*/
impl From<&OIDCAuthMethod> for OidcAuthMethod {
    fn from(o: &OIDCAuthMethod) -> Self {
        match o {
            OIDCAuthMethod::SecretBasic => OidcAuthMethod::ClientSecretBasic,
            OIDCAuthMethod::SecretPost => OidcAuthMethod::ClientSecretPost,
            OIDCAuthMethod::SecretJwt => OidcAuthMethod::ClientSecretJwt,
            OIDCAuthMethod::PrivateJwt => OidcAuthMethod::PrivateKeyJwt,
        }
    }
}

/**
Client credentials
*/
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq)]
pub struct ClientCredentials {
    pub key: Option<String>,
    pub secret: Option<String>,
    #[serde(rename(serialize = "authMethod"))]
    pub auth_method: OIDCAuthMethod,
    #[serde(rename(serialize = "verificationStatus"))]
    pub verification_status: VerificationStatus,
}

/**
Converts from database model to structure
*/
impl From<DbClientCredentials> for ClientCredentials {
    fn from(value: DbClientCredentials) -> Self {
        Self {
            verification_status: VerificationStatus::from(&value.verification_status.name),
            secret: value.secret.clone(),
            key: value.public_key.clone(),
            auth_method: OIDCAuthMethod::from(&value.auth_method),
        }
    }
}

/**
Brief information about client.
Contains id, logo and name
*/
#[derive(Debug, Serialize, Deserialize)]
pub struct AboutClient {
    pub id: Uuid,
    pub logo: String,
    pub name: String,
}

/**
New client basic information.
Contains logo, name and contact email
*/
#[derive(Debug, Serialize, Deserialize)]
pub struct NewClient {
    pub logo: String,
    pub name: String,
    pub contact_email: String,
}

/**
RP's authentication settings.
Constains authentication method, public key and redirect URIs
*/
#[derive(Debug, Serialize, Deserialize)]
pub struct AuthSettings {
    pub auth_method: OIDCAuthMethod,
    pub key: String,
    pub redirects: Vec<Url>
}

/**
Holds the updated contact email
*/
#[derive(Debug, Serialize, Deserialize,)]
pub struct UpdateEmail {
    pub email: String,
}

#[cfg(test)]
mod tests {
    use crate::database::postgres::partial_models::VerificationStatusPartial;
    use super::*;

    #[test]
    fn test_verification_needed_conversion() {
        let status = VerificationStatus::from(&entity::sea_orm_active_enums::VerificationStatus::VerificationNeeded);
        assert_eq!(VerificationStatus::VerificationNeeded, status);
    }

    #[test]
    fn test_verification_inreview_conversion() {
        let status = VerificationStatus::from(&entity::sea_orm_active_enums::VerificationStatus::InReview);
        assert_eq!(VerificationStatus::InReview, status);
    }

    #[test]
    fn test_verification_accepted_conversion() {
        let status = VerificationStatus::from(&entity::sea_orm_active_enums::VerificationStatus::Accepted);
        assert_eq!(VerificationStatus::Verified, status);
    }

    #[test]
    fn test_verification_failed_conversion() {
        let status = VerificationStatus::from(&entity::sea_orm_active_enums::VerificationStatus::Denied);
        assert_eq!(VerificationStatus::Failed, status);
    }

    #[test]
    fn test_oauth_private_conversion() {
        let method = OIDCAuthMethod::from(&OidcAuthMethod::PrivateKeyJwt);
        assert_eq!(OIDCAuthMethod::PrivateJwt, method);
        let method = OidcAuthMethod::from(&OIDCAuthMethod::PrivateJwt);
        assert_eq!(OidcAuthMethod::PrivateKeyJwt, method);
    }

    #[test]
    fn test_oauth_basic_conversion() {
        let method = OIDCAuthMethod::from(&OidcAuthMethod::ClientSecretBasic);
        assert_eq!(OIDCAuthMethod::SecretBasic, method);
        let method = OidcAuthMethod::from(&OIDCAuthMethod::SecretBasic);
        assert_eq!(OidcAuthMethod::ClientSecretBasic, method);
    }

    #[test]
    fn test_oauth_post_conversion() {
        let method = OIDCAuthMethod::from(&OidcAuthMethod::ClientSecretPost);
        assert_eq!(OIDCAuthMethod::SecretPost, method);
        let method = OidcAuthMethod::from(&OIDCAuthMethod::SecretPost);
        assert_eq!(OidcAuthMethod::ClientSecretPost, method);
    }

    #[test]
    fn test_oauth_secret_conversion() {
        let method = OIDCAuthMethod::from(&OidcAuthMethod::ClientSecretJwt);
        assert_eq!(OIDCAuthMethod::SecretJwt, method);
        let method = OidcAuthMethod::from(&OIDCAuthMethod::SecretJwt);
        assert_eq!(OidcAuthMethod::ClientSecretJwt, method);
    }

    #[test]
    fn test() {
        let client = crate::database::postgres::partial_models::ClientCredentials {
            verification_status: VerificationStatusPartial {
                name: entity::sea_orm_active_enums::VerificationStatus::Accepted },
            contact_email: "test@email.com".to_string(),
            secret: None,
            auth_method: OidcAuthMethod::ClientSecretBasic,
            public_key: None,
        };
        let expected = ClientCredentials {
            key: None,
            secret: None,
            auth_method: OIDCAuthMethod::SecretBasic,
            verification_status: VerificationStatus::Verified,
        };
        let result = ClientCredentials::from(client);
        assert_eq!(expected, result);
    }
}


