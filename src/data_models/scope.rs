use std::fmt;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use sea_orm::FromQueryResult;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use crate::data_models::AcceptedScope;
use crate::errors::{DatabaseError, SSOError};

#[derive(Serialize, Deserialize, Debug, Eq, Hash, PartialEq, Copy, Clone, ToSchema, Default)]
pub enum ScopeName {
    #[default]
    #[serde(alias = "open_id")]
    OpenId,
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

impl Display for ScopeName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ScopeName::OpenId => write!(f, "open_id"),
            ScopeName::Photo  => write!(f, "photo"),
            ScopeName::Title => write!(f, "title"),
            ScopeName::Name  => write!(f, "name"),
            ScopeName::Surname => write!(f, "surname"),
            ScopeName::Email => write!(f, "email"),
            ScopeName::Phone => write!(f, "phone"),
            ScopeName::Occupation => write!(f, "occupation"),
            ScopeName::Company => write!(f, "company"),
            ScopeName::DateOfBirth => write!(f, "date_of_birth"),
            ScopeName::Address => write!(f, "address"),
        }
    }
}

impl FromStr for ScopeName {
    type Err = SSOError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "open_id" => Ok(ScopeName::OpenId),
            "photo" => Ok(ScopeName::Photo),
            "title" => Ok(ScopeName::Title),
            "name" => Ok(ScopeName::Name),
            "surname" => Ok(ScopeName::Surname),
            "email" => Ok(ScopeName::Email),
            "phone" => Ok(ScopeName::Phone),
            "occupation" => Ok(ScopeName::Occupation),
            "company" => Ok(ScopeName::Company),
            "date_of_birth" => Ok(ScopeName::DateOfBirth),
            "address" => Ok(ScopeName::Address),
            _ => Err(SSOError::InvalidScope)
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema)]
pub struct Scope {
    pub id: i32,
    pub name: ScopeName,
    pub purpose: String,
    pub optional: bool
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema, FromQueryResult)]
pub struct ScopeQueryResult {
    pub purpose: String,
    pub optional: bool,
    #[sea_orm(nested)]
    claim: ClaimQueryResult
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema, FromQueryResult)]
pub struct ClaimQueryResult {
    pub id: i32,
    pub name: String,
}

impl TryFrom<ScopeQueryResult> for Scope {
    type Error = DatabaseError;

    fn try_from(value: ScopeQueryResult) -> Result<Self, Self::Error> {
        let scope_name = ScopeName::from_str(&value.claim.name).map_err(|_|
        DatabaseError::NotFound("Matching scope".to_string()))?;
        Ok(
            Self {
                id: value.claim.id,
                name: scope_name,
                purpose: value.purpose,
                optional: value.optional,
            }
        )
    }
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema, Default)]
pub struct SsoScope {
    #[serde(skip_serializing_if = "Option::is_none")]
    photo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    surname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    occupation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_of_birth: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    company: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    phone: Option<String>,
}

impl SsoScope {
    pub fn new_with_scope(scopes: Vec<AcceptedScope>) -> Self {
        let mut sso_scope = SsoScope::default();
        for scope in scopes.into_iter() {
            match  scope.name {
                ScopeName::Photo => sso_scope.photo = Some(scope.value),
                ScopeName::Title => sso_scope.title = Some(scope.value),
                ScopeName::Name => sso_scope.name = Some(scope.value),
                ScopeName::Surname => sso_scope.surname = Some(scope.value),
                ScopeName::Occupation => sso_scope.occupation = Some(scope.value),
                ScopeName::DateOfBirth => sso_scope.date_of_birth = Some(scope.value),
                ScopeName::Company => sso_scope.company = Some(scope.value),
                ScopeName::Email => sso_scope.email = Some(scope.value),
                ScopeName::Address => sso_scope.address = Some(scope.value),
                ScopeName::Phone => sso_scope.phone = Some(scope.value),
                _ => {}
            }
        }
        sso_scope
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scope_name_open_id_to_str() {
        assert_eq!(ScopeName::OpenId.to_string(), "open_id");
    }

    #[test]
    fn test_scope_name_photo_to_str() {
        assert_eq!(ScopeName::Photo.to_string(), "photo");
    }

    #[test]
    fn test_scope_name_title_to_str() {
        assert_eq!(ScopeName::Title.to_string(), "title");
    }

    #[test]
    fn test_scope_name_name_to_str() {
        assert_eq!(ScopeName::Name.to_string(), "name");
    }

    #[test]
    fn test_scope_name_surname_to_str() {
        assert_eq!(ScopeName::Surname.to_string(), "surname");
    }

    #[test]
    fn test_scope_name_occupation_to_str() {
        assert_eq!(ScopeName::Occupation.to_string(), "occupation");
    }

    #[test]
    fn test_scope_name_date_of_birth_to_str() {
        assert_eq!(ScopeName::DateOfBirth.to_string(), "date_of_birth");
    }

    #[test]
    fn test_scope_name_company_to_str() {
        assert_eq!(ScopeName::Company.to_string(), "company");
    }

    #[test]
    fn test_scope_name_email_to_str() {
        assert_eq!(ScopeName::Email.to_string(), "email");
    }

    #[test]
    fn test_scope_name_address_to_str() {
        assert_eq!(ScopeName::Address.to_string(), "address");
    }

    #[test]
    fn test_scope_name_phone_number_to_str() {
        assert_eq!(ScopeName::Phone.to_string(), "phone");
    }

    #[test]
    fn test_scope_name_open_id_from_str() {
        let s = "open_id";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::OpenId);
    }

    #[test]
    fn test_scope_name_photo_from_str() {
        let s = "photo";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::Photo);
    }

    #[test]
    fn test_scope_name_title_from_str() {
        let s = "title";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::Title);
    }

    #[test]
    fn test_scope_name_name_from_str() {
        let s = "name";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::Name);
    }

    #[test]
    fn test_scope_name_surname_from_str() {
        let s = "surname";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::Surname);
    }

    #[test]
    fn test_scope_name_occupation_from_str() {
        let s = "occupation";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::Occupation);
    }

    #[test]
    fn test_scope_name_date_of_birth_from_str() {
        let s = "date_of_birth";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::DateOfBirth);
    }

    #[test]
    fn test_scope_name_company_from_str() {
        let s = "company";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::Company);
    }

    #[test]
    fn test_scope_name_email_from_str() {
        let s = "email";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::Email);
    }

    #[test]
    fn test_scope_name_address_from_str() {
        let s = "address";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::Address);
    }

    #[test]
    fn test_scope_name_phone_number_from_str() {
        let s = "phone";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ScopeName::Phone);
    }

    #[test]
    fn test_scope_name_fails() {
        let s = "unknown";
        let scope = ScopeName::from_str(s);
        assert!(scope.is_err());
    }

    #[test]
    fn test_new_scope() {
        let id = 1;
        let scope_name = "open_id".to_string();
        let purpose = "some_purpose".to_string();
        let scope_model = ScopeQueryResult{
            purpose: purpose.to_string(),
            optional: false,
            claim: ClaimQueryResult{
                id,
                name: scope_name.to_string(),
            }
        };
        let expected = Scope {
            id,
            name: ScopeName::OpenId,
            purpose: purpose.clone(),
            optional: false,
        };
        let scope = Scope::try_from(scope_model);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), expected);
    }
    
    #[test]
    fn test_deserialize_scope() {
        let scopes_str = "[\"occupation\",\"email\",\"open_id\"]";
        let scopes = vec![ScopeName::Occupation, ScopeName::Email, ScopeName::OpenId];
        let res = serde_json::from_str::<Vec<ScopeName>>(&scopes_str);
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), scopes);
    }

}