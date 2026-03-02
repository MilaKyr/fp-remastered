use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;
use uuid::Uuid;
use entity::sea_orm_active_enums::OidcAuthMethod;
use crate::database::postgres::partial_models::ClientCredentials as DbClientCredentials;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ClientEmail {
    pub email: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ClientLogin {
    pub email: String,
    pub code: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub enum VerificationStatus {
    Verified,
    Failed,
    InReview,
    VerificationNeeded,
}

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

#[derive(Debug, Serialize, Deserialize, ToSchema)]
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
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ClientCredentials {
    pub key: Option<String>,
    pub secret: Option<String>,
    #[serde(rename(serialize = "authMethod"))]
    pub auth_method: OIDCAuthMethod,
    #[serde(rename(serialize = "verificationStatus"))]
    pub verification_status: VerificationStatus,
}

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

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AboutClient {
    pub id: Uuid,
    pub logo: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct NewClient {
    pub logo: String,
    pub name: String,
    pub contact_email: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AuthSettings {
    pub auth_method: OIDCAuthMethod,
    pub key: String,
    pub redirects: Vec<Url>
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateEmail {
    pub email: String,
}


