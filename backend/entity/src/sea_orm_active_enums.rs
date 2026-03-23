
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use std::fmt::Display;

/**
Types of authentication method for RP
*/
#[derive(Debug, Clone, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "oidc_auth_method")]
pub enum OidcAuthMethod {
    #[sea_orm(string_value = "client_secret_basic")]
    ClientSecretBasic,
    #[sea_orm(string_value = "client_secret_post")]
    ClientSecretPost,
    #[sea_orm(string_value = "client_secret_jwt")]
    ClientSecretJwt,
    #[sea_orm(string_value = "private_key_jwt")]
    PrivateKeyJwt,
}

/**
Verification status types
*/
#[derive(Debug, Clone, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(
    rs_type = "String",
    db_type = "Enum",
    enum_name = "verification_status_t"
)]
pub enum VerificationStatus {
    #[sea_orm(string_value = "accepted")]
    Accepted,
    #[sea_orm(string_value = "denied")]
    Denied,
    #[sea_orm(string_value = "in_review")]
    InReview,
    #[sea_orm(string_value = "verification_needed")]
    VerificationNeeded,
}


/**
Consent status types
*/
#[derive(Debug, Clone, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "consent_status_t")]
pub enum ConsentStatus {
    #[sea_orm(string_value = "accepted")]
    Accepted,
    #[sea_orm(string_value = "denied")]
    Denied,
    #[sea_orm(string_value = "revoked")]
    Revoked,
}

/**
Token types
*/
#[derive(Debug, Clone, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(
    rs_type = "String",
    db_type = "Enum",
    enum_name = "issued_token_type_t"
)]
pub enum IssuedTokenType {
    #[sea_orm(string_value = "access")]
    Access,
    #[sea_orm(string_value = "refresh")]
    Refresh,
    #[sea_orm(string_value = "id")]
    ID,
}

/**
Scope types
*/
#[derive(
    Debug,
    Clone,
    Copy,
    DeriveColumn,
    PartialEq,
    Eq,
    Hash,
    EnumIter,
    DeriveActiveEnum,
    Serialize,
    Deserialize,
)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "scope_type_t")]
pub enum ScopeType {
    #[sea_orm(string_value = "openid")]
    OpenId,
    #[sea_orm(string_value = "profile_name")]
    ProfileName,
    #[sea_orm(string_value = "profile_title")]
    ProfileTitle,
    #[sea_orm(string_value = "profile_photo")]
    ProfilePhoto,
    #[sea_orm(string_value = "profile_surname")]
    ProfileSurname,
    #[sea_orm(string_value = "profile_occupation")]
    ProfileOccupation,
    #[sea_orm(string_value = "profile_date_of_birth")]
    ProfileDateOfBirth,
    #[sea_orm(string_value = "profile_company")]
    ProfileCompany,
    #[sea_orm(string_value = "profile_email")]
    ProfileEmail,
    #[sea_orm(string_value = "profile_address")]
    ProfileAddress,
    #[sea_orm(string_value = "profile_phone")]
    ProfilePhone,
    #[sea_orm(string_value = "profile_username")]
    ProfileUsername,
    #[sea_orm(string_value = "profile_gender")]
    ProfileGender,
    #[sea_orm(string_value = "auth_time")]
    AuthTime,
}

impl Display for ScopeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScopeType::OpenId => write!(f, "openid"),
            ScopeType::ProfileName => write!(f, "profile_name"),
            ScopeType::ProfileTitle => write!(f, "profile_title"),
            ScopeType::ProfilePhoto => write!(f, "profile_photo"),
            ScopeType::ProfileSurname => write!(f, "profile_surname"),
            ScopeType::ProfileOccupation => write!(f, "profile_occupation"),
            ScopeType::ProfileDateOfBirth => write!(f, "profile_date_of_birth"),
            ScopeType::ProfileCompany => write!(f, "profile_company"),
            ScopeType::ProfileEmail => write!(f, "profile_email"),
            ScopeType::ProfileAddress => write!(f, "profile_address"),
            ScopeType::ProfilePhone => write!(f, "profile_phone"),
            ScopeType::ProfileUsername => write!(f, "profile_username"),
            ScopeType::ProfileGender => write!(f, "profile_gender"),
            ScopeType::AuthTime => write!(f, "auth_time"),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scope_type_openid_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::OpenId), "open_id".to_string());
    }

    #[test]
    fn test_scope_type_name_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfileName), "profile_name".to_string());
    }

    #[test]
    fn test_scope_type_title_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfileTitle), "profile_title".to_string());
    }
    #[test]
    fn test_scope_type_photo_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfilePhoto), "profile_photo".to_string());
    }
    #[test]
    fn test_scope_type_surname_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfileSurname), "profile_surname".to_string());
    }
    #[test]
    fn test_scope_type_occupation_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfileOccupation), "profile_occupation".to_string());
    }
    #[test]
    fn test_scope_type_dob_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfileDateOfBirth), "profile_date_of_birth".to_string());
    }
    #[test]
    fn test_scope_type_company_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfileCompany), "profile_company".to_string());
    }
    #[test]
    fn test_scope_type_email_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfileEmail), "profile_email".to_string());
    }
    #[test]
    fn test_scope_type_address_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfileAddress), "profile_address".to_string());
    }
    #[test]
    fn test_scope_type_phone_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfilePhone), "profile_phone".to_string());
    }
    #[test]
    fn test_scope_type_username_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfileUsername), "profile_username".to_string());
    }
    #[test]
    fn test_scope_type_gender_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::ProfileGender), "profile_gender".to_string());
    }
    #[test]
    fn test_scope_type_auth_display() {
        assert_eq!(sea_orm::Iden::to_string(&ScopeType::AuthTime), "auth_time".to_string());
    }

}