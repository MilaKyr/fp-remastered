use crate::data_models::claim::ClaimName;
use crate::data_models::AcceptedScope;
use crate::errors::SSOError;
use entity::scope::Model;
use sea_orm::FromQueryResult;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use utoipa::ToSchema;
use crate::data_models::traits::Scope;

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema, Hash)]
pub struct RequestedScope {
    pub id: i32,
    pub purpose: String,
    pub optional: bool,
}

impl Scope for RequestedScope {
    fn id(&self) -> i32 {
        self.id
    }

    fn purpose(&self) -> String {
        self.purpose.clone()
    }

    fn optional(&self) -> bool {
        self.optional
    }
}
impl From<&RegisteredScope> for RequestedScope {
    fn from(value: &RegisteredScope) -> Self {
        Self {
            id: value.scope_type_id,
            purpose: value.purpose.clone(),
            optional: value.optional,
        }
    }
}

#[derive(Serialize, Default, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema, Hash)]
pub struct ConsentScope {
    #[serde(skip_serializing_if = "Option::is_none")]
    photo: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    surname: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gender: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    username: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    occupation: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_of_birth: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    company: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<RequestedScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    phone: Option<RequestedScope>,
}

impl ConsentScope {
    pub fn new_with_scope(scopes: &Vec<RegisteredScope>) -> Self {
        let mut consent_scope = ConsentScope::default();
        for scope in scopes.into_iter() {
            let req_scope = Some(RequestedScope::from(scope));
            match scope.scope_type {
                ScopeType::Profile(ClaimName::Photo) => consent_scope.photo = req_scope,
                ScopeType::Profile(ClaimName::Title) => consent_scope.title = req_scope,
                ScopeType::Profile(ClaimName::Name) => consent_scope.name = req_scope,
                ScopeType::Profile(ClaimName::Surname) => consent_scope.surname = req_scope,
                ScopeType::Profile(ClaimName::Username) => consent_scope.username = req_scope,
                ScopeType::Profile(ClaimName::Occupation) => consent_scope.occupation = req_scope,
                ScopeType::Profile(ClaimName::DateOfBirth) => {
                    consent_scope.date_of_birth = req_scope
                }
                ScopeType::Profile(ClaimName::Company) => consent_scope.company = req_scope,
                ScopeType::Profile(ClaimName::Email) => consent_scope.email = req_scope,
                ScopeType::Profile(ClaimName::Address) => consent_scope.address = req_scope,
                ScopeType::Profile(ClaimName::Gender) => consent_scope.gender = req_scope,
                ScopeType::Profile(ClaimName::Phone) => consent_scope.phone = req_scope,
                _ => {}
            }
        }
        consent_scope
    }
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, Copy, ToSchema, Hash)]
pub enum ScopeType {
    #[serde(alias = "open_id", rename(serialize = "open_id"))]
    OpenId,
    #[serde(alias = "auth_time", rename(serialize = "auth_time"))]
    AuthTime,
    #[serde(untagged)]
    Profile(ClaimName),
}

impl FromStr for ScopeType {
    type Err = SSOError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "open_id" => Ok(ScopeType::OpenId),
            _ => ClaimName::from_str(s).map(ScopeType::Profile),
        }
    }
}

impl Display for ScopeType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ScopeType::OpenId => write!(f, "open_id"),
            ScopeType::Profile(claim) => write!(f, "{}", claim.to_string()),
            ScopeType::AuthTime => write!(f, "auth_time"),
        }
    }
}

impl From<ScopeType> for entity::sea_orm_active_enums::ScopeType {
    fn from(value: ScopeType) -> Self {
        match value {
            ScopeType::OpenId => entity::sea_orm_active_enums::ScopeType::OpenId,
            ScopeType::Profile(ClaimName::Photo) => {
                entity::sea_orm_active_enums::ScopeType::ProfilePhoto
            }
            ScopeType::Profile(ClaimName::Name) => {
                entity::sea_orm_active_enums::ScopeType::ProfileName
            }
            ScopeType::Profile(ClaimName::Surname) => {
                entity::sea_orm_active_enums::ScopeType::ProfileSurname
            }
            ScopeType::Profile(ClaimName::Title) => {
                entity::sea_orm_active_enums::ScopeType::ProfileTitle
            }
            ScopeType::Profile(ClaimName::Occupation) => {
                entity::sea_orm_active_enums::ScopeType::ProfileOccupation
            }
            ScopeType::Profile(ClaimName::Company) => {
                entity::sea_orm_active_enums::ScopeType::ProfileCompany
            }
            ScopeType::Profile(ClaimName::DateOfBirth) => {
                entity::sea_orm_active_enums::ScopeType::ProfileDateOfBirth
            }
            ScopeType::Profile(ClaimName::Phone) => {
                entity::sea_orm_active_enums::ScopeType::ProfilePhone
            }
            ScopeType::Profile(ClaimName::Email) => {
                entity::sea_orm_active_enums::ScopeType::ProfileEmail
            }
            ScopeType::Profile(ClaimName::Address) => {
                entity::sea_orm_active_enums::ScopeType::ProfileAddress
            }
            ScopeType::Profile(ClaimName::Gender) => {
                entity::sea_orm_active_enums::ScopeType::ProfileGender
            }
            ScopeType::Profile(ClaimName::Username) => {
                entity::sea_orm_active_enums::ScopeType::ProfileUsername
            }
            ScopeType::AuthTime => entity::sea_orm_active_enums::ScopeType::AuthTime,
        }
    }
}

impl From<&entity::sea_orm_active_enums::ScopeType> for ScopeType {
    fn from(value: &entity::sea_orm_active_enums::ScopeType) -> Self {
        match value {
            entity::sea_orm_active_enums::ScopeType::OpenId => ScopeType::OpenId,
            entity::sea_orm_active_enums::ScopeType::ProfileName => {
                ScopeType::Profile(ClaimName::Name)
            }
            entity::sea_orm_active_enums::ScopeType::ProfileTitle => {
                ScopeType::Profile(ClaimName::Title)
            }
            entity::sea_orm_active_enums::ScopeType::ProfilePhoto => {
                ScopeType::Profile(ClaimName::Photo)
            }
            entity::sea_orm_active_enums::ScopeType::ProfileSurname => {
                ScopeType::Profile(ClaimName::Surname)
            }
            entity::sea_orm_active_enums::ScopeType::ProfileOccupation => {
                ScopeType::Profile(ClaimName::Occupation)
            }
            entity::sea_orm_active_enums::ScopeType::ProfileDateOfBirth => {
                ScopeType::Profile(ClaimName::DateOfBirth)
            }
            entity::sea_orm_active_enums::ScopeType::ProfileCompany => {
                ScopeType::Profile(ClaimName::Company)
            }
            entity::sea_orm_active_enums::ScopeType::ProfileEmail => {
                ScopeType::Profile(ClaimName::Email)
            }
            entity::sea_orm_active_enums::ScopeType::ProfileAddress => {
                ScopeType::Profile(ClaimName::Address)
            }
            entity::sea_orm_active_enums::ScopeType::ProfilePhone => {
                ScopeType::Profile(ClaimName::Phone)
            }
            entity::sea_orm_active_enums::ScopeType::ProfileGender => {
                ScopeType::Profile(ClaimName::Gender)
            }
            entity::sea_orm_active_enums::ScopeType::ProfileUsername => {
                ScopeType::Profile(ClaimName::Username)
            }
            entity::sea_orm_active_enums::ScopeType::AuthTime => ScopeType::AuthTime,
        }
    }
}

impl From<entity::sea_orm_active_enums::ScopeType> for ScopeType {
    fn from(value: entity::sea_orm_active_enums::ScopeType) -> Self {
        ScopeType::from(&value)
    }
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema)]
pub struct RegisteredScope {
    #[serde(rename(serialize = "key"))]
    pub scope_type_id: i32,
    pub scope_type: ScopeType,
    pub purpose: String,
    pub optional: bool,
}


impl Scope for RegisteredScope {
    fn id(&self) -> i32 {
        self.scope_type_id
    }

    fn purpose(&self) -> String {
        self.purpose.clone()
    }

    fn optional(&self) -> bool {
        self.optional
    }
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema, FromQueryResult)]
pub struct ScopeQueryResult {
    pub purpose: String,
    pub optional: bool,
    #[sea_orm(nested)]
    claim: ClaimQueryResult,
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema, FromQueryResult)]
pub struct ClaimQueryResult {
    pub id: i32,
    pub name: entity::sea_orm_active_enums::ScopeType,
}

impl From<ScopeQueryResult> for RegisteredScope {
    fn from(value: ScopeQueryResult) -> Self {
        Self {
            scope_type_id: value.claim.id,
            scope_type: ScopeType::from(&value.claim.name),
            purpose: value.purpose,
            optional: value.optional,
        }
    }
}
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema, Default)]
pub struct SsoClaimsAddress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street_number: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema, Default)]
pub struct SsoClaims {
    #[serde(skip_serializing_if = "Option::is_none")]
    photo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    surname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gender: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    occupation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_of_birth: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    company: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<SsoClaimsAddress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    phone: Option<String>,
}

impl SsoClaims {
    pub fn new_with_scope(scopes: &Vec<AcceptedScope>) -> Self {
        let mut sso_scope = SsoClaims::default();
        for scope in scopes.into_iter() {
            let value = Some(scope.value.clone());
            match scope.scope_type {
                ScopeType::Profile(ClaimName::Photo) => sso_scope.photo = value,
                ScopeType::Profile(ClaimName::Title) => sso_scope.title = value,
                ScopeType::Profile(ClaimName::Name) => sso_scope.name = value,
                ScopeType::Profile(ClaimName::Surname) => sso_scope.surname = value,
                ScopeType::Profile(ClaimName::Username) => sso_scope.username = value,
                ScopeType::Profile(ClaimName::Gender) => sso_scope.gender = value,
                ScopeType::Profile(ClaimName::Occupation) => sso_scope.occupation = value,
                ScopeType::Profile(ClaimName::DateOfBirth) => sso_scope.date_of_birth = value,
                ScopeType::Profile(ClaimName::Company) => sso_scope.company = value,
                ScopeType::Profile(ClaimName::Email) => sso_scope.email = value,
                ScopeType::Profile(ClaimName::Address) => match value {
                    Some(address_str) => {
                        sso_scope.address =
                            serde_json::from_str::<SsoClaimsAddress>(&address_str).ok();
                    }
                    None => sso_scope.address = None,
                },
                ScopeType::Profile(ClaimName::Phone) => sso_scope.phone = value,
                _ => {}
            }
        }
        sso_scope
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub struct ProfileScopeIds {
    pub photo: i32,
    pub title: i32,
    pub gender: i32,
    pub name: i32,
    pub surname: i32,
    pub occupation: i32,
    pub date_of_birth: i32,
    pub company: i32,
    pub username: i32,
    pub email: i32,
    pub address: i32,
    pub phone: i32,
    pub open_id: i32,
    pub auth_time: i32,
}

impl From<Vec<Model>> for ProfileScopeIds {
    fn from(value: Vec<Model>) -> Self {
        let mut out = Self::default();
        for model in value.iter() {
            match model.name {
                entity::sea_orm_active_enums::ScopeType::ProfileName => out.name = model.id,
                entity::sea_orm_active_enums::ScopeType::ProfileTitle => out.title = model.id,
                entity::sea_orm_active_enums::ScopeType::ProfilePhoto => out.photo = model.id,
                entity::sea_orm_active_enums::ScopeType::ProfileSurname => out.surname = model.id,
                entity::sea_orm_active_enums::ScopeType::ProfileOccupation => {
                    out.occupation = model.id
                }
                entity::sea_orm_active_enums::ScopeType::ProfileDateOfBirth => {
                    out.date_of_birth = model.id
                }
                entity::sea_orm_active_enums::ScopeType::ProfileCompany => out.company = model.id,
                entity::sea_orm_active_enums::ScopeType::ProfileEmail => out.email = model.id,
                entity::sea_orm_active_enums::ScopeType::ProfileAddress => out.address = model.id,
                entity::sea_orm_active_enums::ScopeType::ProfilePhone => out.phone = model.id,
                entity::sea_orm_active_enums::ScopeType::ProfileUsername => out.username = model.id,
                entity::sea_orm_active_enums::ScopeType::ProfileGender => out.gender = model.id,
                entity::sea_orm_active_enums::ScopeType::OpenId => out.open_id = model.id,
                entity::sea_orm_active_enums::ScopeType::AuthTime => out.auth_time = model.id,
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scope_name_open_id_to_str() {
        assert_eq!(ScopeType::OpenId.to_string(), "open_id");
    }

    #[test]
    fn test_scope_name_photo_to_str() {
        assert_eq!(ClaimName::Photo.to_string(), "photo");
    }

    #[test]
    fn test_scope_name_title_to_str() {
        assert_eq!(ClaimName::Title.to_string(), "title");
    }

    #[test]
    fn test_scope_name_name_to_str() {
        assert_eq!(ClaimName::Name.to_string(), "name");
    }

    #[test]
    fn test_scope_name_surname_to_str() {
        assert_eq!(ClaimName::Surname.to_string(), "surname");
    }

    #[test]
    fn test_scope_name_occupation_to_str() {
        assert_eq!(ClaimName::Occupation.to_string(), "occupation");
    }

    #[test]
    fn test_scope_name_date_of_birth_to_str() {
        assert_eq!(ClaimName::DateOfBirth.to_string(), "date_of_birth");
    }

    #[test]
    fn test_scope_name_company_to_str() {
        assert_eq!(ClaimName::Company.to_string(), "company");
    }

    #[test]
    fn test_scope_name_email_to_str() {
        assert_eq!(ClaimName::Email.to_string(), "email");
    }

    #[test]
    fn test_scope_name_address_to_str() {
        assert_eq!(ClaimName::Address.to_string(), "address");
    }

    #[test]
    fn test_scope_name_phone_number_to_str() {
        assert_eq!(ClaimName::Phone.to_string(), "phone");
    }

    #[test]
    fn test_scope_name_photo_from_str() {
        let s = "photo";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ClaimName::Photo);
    }

    #[test]
    fn test_scope_name_title_from_str() {
        let s = "title";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ClaimName::Title);
    }

    #[test]
    fn test_scope_name_name_from_str() {
        let s = "name";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ClaimName::Name);
    }

    #[test]
    fn test_scope_name_surname_from_str() {
        let s = "surname";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ClaimName::Surname);
    }

    #[test]
    fn test_scope_name_occupation_from_str() {
        let s = "occupation";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ClaimName::Occupation);
    }

    #[test]
    fn test_scope_name_date_of_birth_from_str() {
        let s = "date_of_birth";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ClaimName::DateOfBirth);
    }

    #[test]
    fn test_scope_name_company_from_str() {
        let s = "company";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ClaimName::Company);
    }

    #[test]
    fn test_scope_name_email_from_str() {
        let s = "email";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ClaimName::Email);
    }

    #[test]
    fn test_scope_name_address_from_str() {
        let s = "address";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ClaimName::Address);
    }

    #[test]
    fn test_scope_name_phone_number_from_str() {
        let s = "phone";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), ClaimName::Phone);
    }

    #[test]
    fn test_scope_name_fails() {
        let s = "unknown";
        let scope = ClaimName::from_str(s);
        assert!(scope.is_err());
    }

    #[test]
    fn test_new_scope() {
        let id = 1;
        let scope_name = entity::sea_orm_active_enums::ScopeType::OpenId;
        let purpose = "some_purpose".to_string();
        let scope_model = ScopeQueryResult {
            purpose: purpose.to_string(),
            optional: false,
            claim: ClaimQueryResult {
                id,
                name: scope_name,
            },
        };
        let expected = RegisteredScope {
            scope_type_id: id,
            purpose: purpose.clone(),
            optional: false,
            scope_type: ScopeType::OpenId,
        };
        let scope = RegisteredScope::try_from(scope_model);
        assert!(scope.is_ok());
        assert_eq!(scope.unwrap(), expected);
    }

    #[test]
    fn test_deserialize_scope() {
        let scopes_str = "[\"occupation\",\"email\",\"open_id\"]";
        let scopes = vec![
            ScopeType::Profile(ClaimName::Occupation),
            ScopeType::Profile(ClaimName::Email),
            ScopeType::OpenId,
        ];
        let res = serde_json::from_str::<Vec<ScopeType>>(&scopes_str);
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), scopes);
    }
}
