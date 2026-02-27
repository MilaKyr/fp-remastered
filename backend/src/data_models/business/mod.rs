use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;
use uuid::Uuid;
use entity::sea_orm_active_enums::OidcAuthMethod;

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
    #[serde(rename(serialize = "Secret Basic"))]
    SecretBasic,
    #[serde(rename(serialize = "Secret POST"))]
    SecretPost,
    #[serde(rename(serialize = "Secret JWT"))]
    SecretJwt,
    #[serde(rename(serialize = "Private JWT"))]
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
    pub secret: Option<String>,
    pub id: Uuid,
    #[serde(rename(serialize = "authMethod"))]
    pub auth_method: OIDCAuthMethod,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AboutClient {
    pub logo: String,
    pub name: String,
    pub email: String,
    pub key: String,
    #[serde(rename(serialize = "verificationStatus"))]
    pub verification_status: VerificationStatus,
    pub credentials: ClientCredentials,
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


