use crate::errors::SSOError;
use entity::sea_orm_active_enums::ScopeType;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

/**
Enum containing the possible claims
*/
#[derive(Serialize, Deserialize, Debug, Eq, Hash, PartialEq, Clone, Copy, Default)]
pub enum ClaimName {
    #[default]
    #[serde(alias = "photo", rename(serialize = "photo"))]
    Photo,
    #[serde(alias = "title", rename(serialize = "title"))]
    Title,
    #[serde(alias = "gender", rename(serialize = "gender"))]
    Gender,
    #[serde(alias = "name", rename(serialize = "name"))]
    Name,
    #[serde(alias = "surname", rename(serialize = "surname"))]
    Surname,
    #[serde(alias = "occupation", rename(serialize = "occupation"))]
    Occupation,
    #[serde(alias = "date_of_birth", rename(serialize = "date_of_birth"))]
    DateOfBirth,
    #[serde(alias = "company", rename(serialize = "company"))]
    Company,
    #[serde(alias = "username", rename(serialize = "username"))]
    Username,
    #[serde(alias = "email", rename(serialize = "email"))]
    Email,
    #[serde(alias = "address", rename(serialize = "address"))]
    Address,
    #[serde(alias = "phone", rename(serialize = "phone"))]
    Phone,
}

/**
Address subclaims
*/
#[derive(Serialize, Deserialize, Debug, Eq, Hash, PartialEq, Clone, Default)]
pub struct Address {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_number: Option<String>,
}

/**
Claim value. Either string or address
*/
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(untagged)]
pub enum ClaimValue {
    String(String),
    Address(Address),
}

/**
Display trait implementation for claim value
*/
impl Display for ClaimValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ClaimValue::String(val) => write!(f, "{val}"),
            ClaimValue::Address(address) => {
                write!(f, "{}", serde_json::to_string(address).unwrap_or_default())
            }
        }
    }
}

/**
Converts claim name to string
*/
impl Display for ClaimName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ClaimName::Photo => write!(f, "photo"),
            ClaimName::Title => write!(f, "title"),
            ClaimName::Name => write!(f, "name"),
            ClaimName::Surname => write!(f, "surname"),
            ClaimName::Email => write!(f, "email"),
            ClaimName::Phone => write!(f, "phone"),
            ClaimName::Occupation => write!(f, "occupation"),
            ClaimName::Company => write!(f, "company"),
            ClaimName::DateOfBirth => write!(f, "date_of_birth"),
            ClaimName::Address => write!(f, "address"),
            ClaimName::Username => write!(f, "username"),
            ClaimName::Gender => write!(f, "gender"),
        }
    }
}

/**
Converts string to claim name. If string is unknown,
returns the `SSOError`
*/
impl FromStr for ClaimName {
    type Err = SSOError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "photo" => Ok(ClaimName::Photo),
            "title" => Ok(ClaimName::Title),
            "name" => Ok(ClaimName::Name),
            "surname" => Ok(ClaimName::Surname),
            "email" => Ok(ClaimName::Email),
            "phone" => Ok(ClaimName::Phone),
            "occupation" => Ok(ClaimName::Occupation),
            "company" => Ok(ClaimName::Company),
            "date_of_birth" => Ok(ClaimName::DateOfBirth),
            "address" => Ok(ClaimName::Address),
            "gender" => Ok(ClaimName::Gender),
            "username" => Ok(ClaimName::Username),
            _ => Err(SSOError::InvalidScope),
        }
    }
}

/**
Converts from Scope type to Claim name.
If fails, returns SSOError
*/
impl TryFrom<&ScopeType> for ClaimName {
    type Error = SSOError;

    fn try_from(value: &ScopeType) -> Result<Self, Self::Error> {
        match value {
            ScopeType::ProfileName => Ok(ClaimName::Name),
            ScopeType::ProfileTitle => Ok(ClaimName::Title),
            ScopeType::ProfilePhoto => Ok(ClaimName::Photo),
            ScopeType::ProfileSurname => Ok(ClaimName::Surname),
            ScopeType::ProfileOccupation => Ok(ClaimName::Occupation),
            ScopeType::ProfileDateOfBirth => Ok(ClaimName::DateOfBirth),
            ScopeType::ProfileCompany => Ok(ClaimName::Company),
            ScopeType::ProfileEmail => Ok(ClaimName::Email),
            ScopeType::ProfileAddress => Ok(ClaimName::Address),
            ScopeType::ProfilePhone => Ok(ClaimName::Phone),
            ScopeType::ProfileGender => Ok(ClaimName::Gender),
            ScopeType::ProfileUsername => Ok(ClaimName::Username),
            _ => Err(SSOError::InvalidScope),
        }
    }
}

/**
Converts reference of claim name to scope type
*/
impl From<&ClaimName> for ScopeType {
    fn from(value: &ClaimName) -> Self {
        match value {
            ClaimName::Photo => ScopeType::ProfilePhoto,
            ClaimName::Title => ScopeType::ProfileTitle,
            ClaimName::Gender => ScopeType::ProfileGender,
            ClaimName::Name => ScopeType::ProfileName,
            ClaimName::Surname => ScopeType::ProfileSurname,
            ClaimName::Occupation => ScopeType::ProfileOccupation,
            ClaimName::DateOfBirth => ScopeType::ProfileDateOfBirth,
            ClaimName::Company => ScopeType::ProfileCompany,
            ClaimName::Username => ScopeType::ProfileUsername,
            ClaimName::Email => ScopeType::ProfileEmail,
            ClaimName::Address => ScopeType::ProfileAddress,
            ClaimName::Phone => ScopeType::ProfilePhone,
        }
    }
}

/**
Converts claim name to scope type
*/
impl TryFrom<ScopeType> for ClaimName {
    type Error = SSOError;

    fn try_from(value: ScopeType) -> Result<Self, Self::Error> {
        ClaimName::try_from(&value)
    }
}

/**
Holds updated claims.
*/
#[derive(Serialize, Deserialize, Debug, Eq, Hash, PartialEq, Clone)]
pub struct UpdatedClaims {
    pub ids: Vec<i32>,
    pub address_claims: Vec<String>,
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scope_address_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfileAddress);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Address);
        let status = ScopeType::from(&ClaimName::Address);
        assert_eq!(status, ScopeType::ProfileAddress);
    }

    #[test]
    fn test_scope_name_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfileName);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Name);
        let status = ScopeType::from(&ClaimName::Name);
        assert_eq!(status, ScopeType::ProfileName);
    }

    #[test]
    fn test_scope_phone_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfilePhone);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Phone);
        let status = ScopeType::from(&ClaimName::Phone);
        assert_eq!(status, ScopeType::ProfilePhone);
    }

    #[test]
    fn test_scope_username_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfileUsername);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Username);
        let status = ScopeType::from(&ClaimName::Username);
        assert_eq!(status, ScopeType::ProfileUsername);
    }

    #[test]
    fn test_scope_email_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfileEmail);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Email);
        let status = ScopeType::from(&ClaimName::Email);
        assert_eq!(status, ScopeType::ProfileEmail);
    }

    #[test]
    fn test_scope_company_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfileCompany);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Company);
        let status = ScopeType::from(&ClaimName::Company);
        assert_eq!(status, ScopeType::ProfileCompany);
    }

    #[test]
    fn test_scope_dob_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfileDateOfBirth);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::DateOfBirth);
        let status = ScopeType::from(&ClaimName::DateOfBirth);
        assert_eq!(status, ScopeType::ProfileDateOfBirth);
    }

    #[test]
    fn test_scope_occupation_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfileOccupation);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Occupation);
        let status = ScopeType::from(&ClaimName::Occupation);
        assert_eq!(status, ScopeType::ProfileOccupation);
    }

    #[test]
    fn test_scope_surname_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfileSurname);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Surname);
        let status = ScopeType::from(&ClaimName::Surname);
        assert_eq!(status, ScopeType::ProfileSurname);
    }

    #[test]
    fn test_scope_gender_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfileGender);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Gender);
        let status = ScopeType::from(&ClaimName::Gender);
        assert_eq!(status, ScopeType::ProfileGender);
    }

    #[test]
    fn test_scope_title_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfileTitle);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Title);
        let status = ScopeType::from(&ClaimName::Title);
        assert_eq!(status, ScopeType::ProfileTitle);
    }

    #[test]
    fn test_scope_photo_conversion() {
        let status = ClaimName::try_from(&ScopeType::ProfilePhoto);
        assert!(status.is_ok());
        assert_eq!(status.unwrap(), ClaimName::Photo);
        let status = ScopeType::from(&ClaimName::Photo);
        assert_eq!(status, ScopeType::ProfilePhoto);
    }

    #[test]
    fn test_scope_openid_fails() {
        let status = ClaimName::try_from(&ScopeType::OpenId);
        assert!(status.is_err());
    }

    #[test]
    fn test_address_to_string() {
        let address = ClaimValue::Address(Address{
            country: Some("Italy".to_string()),
            ..Default::default()
        });
        assert_eq!(address.to_string(), "{\"country\":\"Italy\"}".to_string());
    }

    #[test]
    fn test_claim_value_to_string() {
        let claim_value = ClaimValue::String("a".to_string());
        assert_eq!(claim_value.to_string(), "a".to_string());
    }

    #[test]
    fn test_claim_address_to_string() {
        let s = "address".to_string();
        let claim = ClaimName::Address;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_name_to_string() {
        let s = "name".to_string();
        let claim = ClaimName::Name;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_photo_to_string() {
        let s = "photo".to_string();
        let claim = ClaimName::Photo;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_phone_to_string() {
        let s = "phone".to_string();
        let claim = ClaimName::Phone;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_surname_to_string() {
        let s = "surname".to_string();
        let claim = ClaimName::Surname;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_username_to_string() {
        let s = "username".to_string();
        let claim = ClaimName::Username;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_email_to_string() {
        let s = "email".to_string();
        let claim = ClaimName::Email;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_gender_to_string() {
        let s = "gender".to_string();
        let claim = ClaimName::Gender;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_title_to_string() {
        let s = "title".to_string();
        let claim = ClaimName::Title;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_occupation_to_string() {
        let s = "occupation".to_string();
        let claim = ClaimName::Occupation;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_company_to_string() {
        let s = "company".to_string();
        let claim = ClaimName::Company;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }

    #[test]
    fn test_claim_dob_to_string() {
        let s = "date_of_birth".to_string();
        let claim = ClaimName::DateOfBirth;
        let clam_name_from = ClaimName::from_str(&s).unwrap();
        assert_eq!(clam_name_from, claim);
        let claim_name = claim.to_string();
        assert_eq!(claim_name, s);
    }
}