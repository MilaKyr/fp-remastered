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

/**
Requested scope in authorisation endpoint
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, Hash, Default)]
pub struct RequestedScope {
    pub id: i32,
    pub purpose: String,
    pub optional: bool,
}

/**
Implements the scope trait
*/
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

/**
Converts scope from registered to requested
*/
impl From<&RegisteredScope> for RequestedScope {
    fn from(value: &RegisteredScope) -> Self {
        Self {
            id: value.scope_type_id,
            purpose: value.purpose.clone(),
            optional: value.optional,
        }
    }
}

/**
Consent scope for frontend
*/
#[derive(Serialize, Default, Deserialize, Debug, Eq, PartialEq, Clone, Hash)]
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
    /// create new ConsentScope
    /// * `scopes` - iterator of registered scopes
    pub fn new_with_scope(scopes: &[RegisteredScope]) -> Self {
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

/**
Enum representing scope type.
The difference between scope and claim, is that claims
are about the user profile, while scope can be also: Open ID or authorisaiton time
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, Copy, Hash)]
pub enum ScopeType {
    #[serde(alias = "openid", rename(serialize = "openid"))]
    OpenId,
    #[serde(alias = "auth_time", rename(serialize = "auth_time"))]
    AuthTime,
    #[serde(untagged)]
    Profile(ClaimName),
}

/**
Converts string to scope type.
If fails, return SSOError
*/
impl FromStr for ScopeType {
    type Err = SSOError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "openid" => Ok(ScopeType::OpenId),
            "auth_time" => Ok(ScopeType::AuthTime),
            _ => ClaimName::from_str(s).map(ScopeType::Profile),
        }
    }
}

/**
Converts scope type to string
*/
impl Display for ScopeType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ScopeType::OpenId => write!(f, "openid"),
            ScopeType::Profile(claim) => write!(f, "{}", claim.to_string()),
            ScopeType::AuthTime => write!(f, "auth_time"),
        }
    }
}

/**
Converts from data models scope type to sea-orm scope type

*/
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

/**
Converts from sea-orm scope type to data models scope type
*/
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

/**
Registered by RP scope
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone)]
pub struct RegisteredScope {
    #[serde(rename(serialize = "key"))]
    pub scope_type_id: i32,
    pub scope_type: ScopeType,
    pub purpose: String,
    pub optional: bool,
}


/**
Implements the Scope trait
*/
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

/**
Database scope results 
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, FromQueryResult)]
pub struct ScopeQueryResult {
    pub purpose: String,
    pub optional: bool,
    #[sea_orm(nested)]
    claim: ClaimQueryResult,
}

/**
Database claim results
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, FromQueryResult)]
pub struct ClaimQueryResult {
    pub id: i32,
    pub name: entity::sea_orm_active_enums::ScopeType,
}

/**
Converts from scope query results in database to registered scope
*/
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

/**
Address claim
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, Default, ToSchema)]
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

/**
Claims returned by /userinfo endpoint
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, Default, ToSchema)]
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
    /// created new SsoClaims from scopes
    /// * `scopes` - iterator over accepted scopes
    pub fn new_with_scope(scopes: &[AcceptedScope]) -> Self {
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
                ScopeType::Profile(ClaimName::Address) => sso_scope.address = serde_json::from_str::<SsoClaimsAddress>(&scope.value).ok(),
                ScopeType::Profile(ClaimName::Phone) => sso_scope.phone = value,
                _ => {}
            }
        }
        sso_scope
    }
}

/**
Profile scope IDS
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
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
    pub openid: i32,
    pub auth_time: i32,
}

/**
Converts from vector of database models to ProfileScopeIds
*/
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
                entity::sea_orm_active_enums::ScopeType::OpenId => out.openid = model.id,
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
        let name = "openid".to_string();
        assert_eq!(ScopeType::from_str(&name).unwrap(), ScopeType::OpenId);
        assert_eq!(ScopeType::OpenId.to_string(), name);
    }

    #[test]
    fn test_scope_name_photo_to_str() {
        let name = "photo".to_string();
        assert_eq!(ScopeType::from_str(&name).unwrap(), ScopeType::Profile(ClaimName::Photo));
        assert_eq!(ScopeType::Profile(ClaimName::Photo).to_string(), name);
    }

    #[test]
    fn test_scope_name_title_to_str() {
        let name = "title".to_string();
        assert_eq!(ScopeType::from_str(&name).unwrap(), ScopeType::Profile(ClaimName::Title));
        assert_eq!(ScopeType::Profile(ClaimName::Title).to_string(), name);
    }

    #[test]
    fn test_scope_name_name_to_str() {
        let name = "name".to_string();
        assert_eq!(ScopeType::from_str(&name).unwrap(), ScopeType::Profile(ClaimName::Name));
        assert_eq!(ScopeType::Profile(ClaimName::Name).to_string(), name);
    }

    #[test]
    fn test_scope_name_surname_to_str() {
        let name = "surname".to_string();
        assert_eq!(ScopeType::from_str(&name).unwrap(), ScopeType::Profile(ClaimName::Surname));
        assert_eq!(ScopeType::Profile(ClaimName::Surname).to_string(), name);
    }

    #[test]
    fn test_scope_name_occupation_to_str() {
        let name = "occupation".to_string();
        assert_eq!(ScopeType::from_str(&name).unwrap(), ScopeType::Profile(ClaimName::Occupation));
        assert_eq!(ScopeType::Profile(ClaimName::Occupation).to_string(), name);
    }

    #[test]
    fn test_scope_name_auth_time_to_str() {
        let name = "auth_time".to_string();
        assert_eq!(ScopeType::from_str(&name).unwrap(), ScopeType::AuthTime);
        assert_eq!(ScopeType::AuthTime.to_string(), name);
    }

    #[test]
    fn test_scope_name_date_of_birth_to_str() {
        assert_eq!(ScopeType::Profile(ClaimName::DateOfBirth).to_string(), "date_of_birth");
    }

    #[test]
    fn test_scope_name_company_to_str() {
        assert_eq!(ScopeType::Profile(ClaimName::Company).to_string(), "company");
    }

    #[test]
    fn test_scope_name_email_to_str() {
        assert_eq!(ScopeType::Profile(ClaimName::Email).to_string(), "email");
    }

    #[test]
    fn test_scope_name_address_to_str() {
        assert_eq!(ScopeType::Profile(ClaimName::Address).to_string(), "address");
    }

    #[test]
    fn test_scope_name_phone_number_to_str() {
        assert_eq!(ScopeType::Profile(ClaimName::Phone).to_string(), "phone");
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
        let scopes_str = "[\"occupation\",\"email\",\"openid\"]";
        let scopes = vec![
            ScopeType::Profile(ClaimName::Occupation),
            ScopeType::Profile(ClaimName::Email),
            ScopeType::OpenId,
        ];
        let res = serde_json::from_str::<Vec<ScopeType>>(&scopes_str);
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), scopes);
    }

    #[test]
    fn test_requested_scope_get_id() {
        let purpose = "a".to_string();
        let scope = RequestedScope {id: 1, purpose: purpose.clone(), optional: true };
        assert_eq!(scope.id(), 1);
        assert_eq!(scope.purpose(), purpose);
        assert!(scope.optional());
    }

    #[test]
    fn test_registered_scope_get_id() {
        let purpose = "a".to_string();
        let scope = RegisteredScope { scope_type_id: 1, purpose: purpose.clone(), optional: true, scope_type: ScopeType::OpenId };
        assert_eq!(scope.id(), 1);
        assert_eq!(scope.purpose(), purpose);
        assert!(scope.optional());
    }


    #[test]
    fn test_from_registered_to_requested_scope() {
        let purpose = "a".to_string();
        let expected = RequestedScope {id: 1, purpose: purpose.clone(), optional: true };
        let result = RequestedScope::from(&RegisteredScope {
            scope_type_id: 1,
            scope_type: ScopeType::OpenId,
            purpose: purpose.to_string(),
            optional: true,
        });
        assert_eq!(expected, result);
    }

    #[test]
    fn test_new_consent_scope() {
        let purpose = "a".to_string();
        let expected = ConsentScope {
            photo: Some(RequestedScope {
                id: 1,
                purpose: purpose.clone(),
                optional: true
            }),
            title: Some(RequestedScope {
                id: 2,
                purpose: purpose.clone(),
                optional: true
            }),
            name: Some(RequestedScope {
                id: 3,
                purpose: purpose.clone(),
                optional: false
            }),
            surname: Some(RequestedScope {
                id: 4,
                purpose: purpose.clone(),
                optional: true
            }),
            gender: Some(RequestedScope {
                id: 5,
                purpose: purpose.clone(),
                optional: true
            }),
            username: Some(RequestedScope {
                id: 6,
                purpose: purpose.clone(),
                optional: false
            }),
            occupation: Some(RequestedScope {
                id: 7,
                purpose: purpose.clone(),
                optional: true
            }),
            date_of_birth: Some(RequestedScope {
                id: 8,
                purpose: purpose.clone(),
                optional: true
            }),
            company: Some(RequestedScope {
                id: 9,
                purpose: purpose.clone(),
                optional: false
            }),
            email: Some(RequestedScope {
                id: 10,
                purpose: purpose.clone(),
                optional: true
            }),
            address: Some(RequestedScope {
                id: 11,
                purpose: purpose.clone(),
                optional: true
            }),
            phone: Some(RequestedScope {
                id: 12,
                purpose: purpose.clone(),
                optional: false
            }),
        };
        let result = ConsentScope::new_with_scope(&vec![
            RegisteredScope {
                scope_type_id: 1,
                scope_type: ScopeType::Profile(ClaimName::Photo),
                purpose: purpose.clone(),
                optional: true,
            },
            RegisteredScope {
                scope_type_id: 2,
                scope_type: ScopeType::Profile(ClaimName::Title),
                purpose: purpose.clone(),
                optional: true,
            },
            RegisteredScope {
                scope_type_id: 3,
                scope_type: ScopeType::Profile(ClaimName::Name),
                purpose: purpose.clone(),
                optional: false,
            },
            RegisteredScope {
                scope_type_id: 4,
                scope_type: ScopeType::Profile(ClaimName::Surname),
                purpose: purpose.clone(),
                optional: true,
            },
            RegisteredScope {
                scope_type_id: 5,
                scope_type: ScopeType::Profile(ClaimName::Gender),
                purpose: purpose.clone(),
                optional: true,
            },
            RegisteredScope {
                scope_type_id: 6,
                scope_type: ScopeType::Profile(ClaimName::Username),
                purpose: purpose.clone(),
                optional: false,
            },
            RegisteredScope {
                scope_type_id: 7,
                scope_type: ScopeType::Profile(ClaimName::Occupation),
                purpose: purpose.clone(),
                optional: true,
            },
            RegisteredScope {
                scope_type_id: 8,
                scope_type: ScopeType::Profile(ClaimName::DateOfBirth),
                purpose: purpose.clone(),
                optional: true,
            },
            RegisteredScope {
                scope_type_id: 9,
                scope_type: ScopeType::Profile(ClaimName::Company),
                purpose: purpose.clone(),
                optional: false,
            },
            RegisteredScope {
                scope_type_id: 10,
                scope_type: ScopeType::Profile(ClaimName::Email),
                purpose: purpose.clone(),
                optional: true,
            },
            RegisteredScope {
                scope_type_id: 11,
                scope_type: ScopeType::Profile(ClaimName::Address),
                purpose: purpose.clone(),
                optional: true,
            },
            RegisteredScope {
                scope_type_id: 12,
                scope_type: ScopeType::Profile(ClaimName::Phone),
                purpose: purpose.clone(),
                optional: false,
            },
            RegisteredScope {
                scope_type_id: 13,
                scope_type: ScopeType::OpenId,
                purpose: purpose.clone(),
                optional: false,
            }
        ]);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_scope_type_to_seaorm_type() {
        assert_eq!(ScopeType::Profile(ClaimName::Photo), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfilePhoto));
        assert_eq!(ScopeType::Profile(ClaimName::Name), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfileName));
        assert_eq!(ScopeType::Profile(ClaimName::Surname), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfileSurname));
        assert_eq!(ScopeType::Profile(ClaimName::Address), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfileAddress));
        assert_eq!(ScopeType::Profile(ClaimName::Username), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfileUsername));
        assert_eq!(ScopeType::Profile(ClaimName::Title), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfileTitle));
        assert_eq!(ScopeType::Profile(ClaimName::DateOfBirth), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfileDateOfBirth));
        assert_eq!(ScopeType::Profile(ClaimName::Email), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfileEmail));
        assert_eq!(ScopeType::Profile(ClaimName::Gender), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfileGender));
        assert_eq!(ScopeType::Profile(ClaimName::Phone), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfilePhone));
        assert_eq!(ScopeType::Profile(ClaimName::Occupation), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfileOccupation));
        assert_eq!(ScopeType::Profile(ClaimName::Company), ScopeType::from(&entity::sea_orm_active_enums::ScopeType::ProfileCompany));
        assert_eq!(ScopeType::OpenId, ScopeType::from(&entity::sea_orm_active_enums::ScopeType::OpenId));
        assert_eq!(ScopeType::AuthTime, ScopeType::from(&entity::sea_orm_active_enums::ScopeType::AuthTime));
    }

    #[test]
    fn test_seaorm_typ_to_scope_type() {
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfilePhoto, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Photo)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfileName, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Name)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfileSurname, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Surname)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfileAddress, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Address)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfileUsername, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Username)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfileTitle, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Title)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfileDateOfBirth, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::DateOfBirth)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfileEmail, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Email)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfileGender, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Gender)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfilePhone, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Phone)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfileOccupation, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Occupation)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::ProfileCompany, entity::sea_orm_active_enums::ScopeType::from(ScopeType::Profile(ClaimName::Company)));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::OpenId, entity::sea_orm_active_enums::ScopeType::from(ScopeType::OpenId));
        assert_eq!(entity::sea_orm_active_enums::ScopeType::AuthTime, entity::sea_orm_active_enums::ScopeType::from(ScopeType::AuthTime));
    }

    #[test]
    fn test_from_query_result_to_registered_scope() {
        let purpose = "a".to_string();
        let query_res = ScopeQueryResult {
            purpose: purpose.to_string(),
            optional: false,
            claim: ClaimQueryResult { id: 0, name: entity::sea_orm_active_enums::ScopeType::OpenId },
        };
        let expected = RegisteredScope {
            scope_type_id: 0,
            scope_type: ScopeType::OpenId,
            purpose,
            optional: false,
        };
        let result = RegisteredScope::from(query_res);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_sso_claims() {
        let expected = SsoClaims {
            photo: Some("photo".to_string()),
            title: Some("title".to_string()),
            name: Some("name".to_string()),
            surname: Some("surname".to_string()),
            username: Some("username".to_string()),
            gender: Some("gender".to_string()),
            occupation: Some("occupation".to_string()),
            date_of_birth: Some("date_of_birth".to_string()),
            company: Some("company".to_string()),
            email: Some("email".to_string()),
            address: None,
            phone: Some("phone".to_string()),
        };
        let result = SsoClaims::new_with_scope(&vec![
            AcceptedScope {
                scope_type_id: 0,
                scope_type: ScopeType::Profile(ClaimName::Photo),
                value: "photo".to_string(),
                original_value: "original_photo".to_string(),
            },
            AcceptedScope {
                scope_type_id: 1,
                scope_type: ScopeType::Profile(ClaimName::Title),
                value: "title".to_string(),
                original_value: "original_title".to_string(),
            },
            AcceptedScope {
                scope_type_id: 2,
                scope_type: ScopeType::Profile(ClaimName::Name),
                value: "name".to_string(),
                original_value: "original_name".to_string(),
            },
            AcceptedScope {
                scope_type_id: 3,
                scope_type: ScopeType::Profile(ClaimName::Surname),
                value: "surname".to_string(),
                original_value: "original_surname".to_string(),
            },
            AcceptedScope {
                scope_type_id: 4,
                scope_type: ScopeType::Profile(ClaimName::Username),
                value: "username".to_string(),
                original_value: "original_username".to_string(),
            },
            AcceptedScope {
                scope_type_id: 5,
                scope_type: ScopeType::Profile(ClaimName::Gender),
                value: "gender".to_string(),
                original_value: "original_gender".to_string(),
            },
            AcceptedScope {
                scope_type_id: 6,
                scope_type: ScopeType::Profile(ClaimName::Occupation),
                value: "occupation".to_string(),
                original_value: "original_occupation".to_string(),
            },
            AcceptedScope {
                scope_type_id: 6,
                scope_type: ScopeType::Profile(ClaimName::Company),
                value: "company".to_string(),
                original_value: "original_company".to_string(),
            },
            AcceptedScope {
                scope_type_id: 7,
                scope_type: ScopeType::Profile(ClaimName::DateOfBirth),
                value: "date_of_birth".to_string(),
                original_value: "original_date_of_birth".to_string(),
            },
            AcceptedScope {
                scope_type_id: 8,
                scope_type: ScopeType::Profile(ClaimName::Email),
                value: "email".to_string(),
                original_value: "original_email".to_string(),
            },
            AcceptedScope {
                scope_type_id: 9,
                scope_type: ScopeType::Profile(ClaimName::Phone),
                value: "phone".to_string(),
                original_value: "original_phone".to_string(),
            },
        ]);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_sso_claims_address() {
        let expected = SsoClaims {
            address: Some(SsoClaimsAddress{
                country: Some("country".to_string()),
                city: Some("city".to_string()),
                street: Some("street".to_string()),
                street_number: Some("street_number".to_string()),
            }),
            ..Default::default()
        };
        let result = SsoClaims::new_with_scope(&vec![
            AcceptedScope {
                scope_type_id: 0,
                scope_type: ScopeType::Profile(ClaimName::Address),
                value: "{\"country\":\"country\",\"city\":\"city\",\"street\":\"street\",\"street_number\":\"street_number\"}".to_string(),
                original_value: "{\"country\":\"country\",\"city\":\"city\",\"street\":\"street\",\"street_number\":\"street_number\"}".to_string(),
            },
        ]);
        assert_eq!(expected, result);
    }
}