use crate::errors::SSOError;
use entity::sea_orm_active_enums::ScopeType;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use time::Date;
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, Debug, Eq, Hash, PartialEq, Clone, Copy, ToSchema, Default)]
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

#[derive(Serialize, Deserialize, Debug, Eq, Hash, PartialEq, Clone, ToSchema, Default)]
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

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema, PartialEq, Eq)]
#[serde(untagged)]
pub enum ClaimValue {
    String(String),
    Address(Address),
}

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

impl TryFrom<ScopeType> for ClaimName {
    type Error = SSOError;

    fn try_from(value: ScopeType) -> Result<Self, Self::Error> {
        ClaimName::try_from(&value)
    }
}

#[derive(Serialize, Deserialize, Debug, Eq, Hash, PartialEq, Clone, ToSchema)]
pub struct UpdatedClaims {
    pub ids: Vec<i32>,
    pub address_claims: Vec<String>,
    pub new_expiration: Option<Date>,
}
