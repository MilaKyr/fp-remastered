use std::fmt;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use crate::entity::sea_orm_active_enums::ScopeType;
use crate::errors::SSOError;

#[derive(Serialize, Deserialize, Debug, Eq, Hash, PartialEq, Copy, Clone, ToSchema, Default)]
pub enum ClaimName {
    #[default]
    #[serde(alias = "photo")]
    Photo,
    #[serde(alias = "title")]
    Title,
    #[serde(alias = "name")]
    Name,
    #[serde(alias = "surname")]
    Surname,
    #[serde(alias = "occupation")]
    Occupation,
    #[serde(alias = "date_of_birth")]
    DateOfBirth,
    #[serde(alias = "company")]
    Company,
    #[serde(alias = "email")]
    Email,
    #[serde(alias = "address")]
    Address,
    #[serde(alias = "phone")]
    Phone
}

impl Display for ClaimName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ClaimName::Photo  => write!(f, "photo"),
            ClaimName::Title => write!(f, "title"),
            ClaimName::Name  => write!(f, "name"),
            ClaimName::Surname => write!(f, "surname"),
            ClaimName::Email => write!(f, "email"),
            ClaimName::Phone => write!(f, "phone"),
            ClaimName::Occupation => write!(f, "occupation"),
            ClaimName::Company => write!(f, "company"),
            ClaimName::DateOfBirth => write!(f, "date_of_birth"),
            ClaimName::Address => write!(f, "address"),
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
            _ => Err(SSOError::InvalidScope)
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
            _ => Err(SSOError::InvalidScope)
        }
    }
}

impl TryFrom<ScopeType> for ClaimName {
    type Error = SSOError;

    fn try_from(value: ScopeType) -> Result<Self, Self::Error> {
        ClaimName::try_from(&value)
    }
}