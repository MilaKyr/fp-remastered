pub mod category;
pub mod detail;
pub mod gdpr;
pub mod shared_profile;
pub mod upload;

pub use category::ProfileCategory;
pub use detail::*;
pub use gdpr::*;
pub use shared_profile::*;
pub use upload::*;

use crate::data_models::{ClaimName, RelyingPartyUserBrief};
use crate::errors::{DatabaseError, StateError};
use entity::{profile};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use uuid::Uuid;

/**
Profile representation for the frontend.
JSON returns only non-empty fields
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct FlatProfile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub category: ProfileCategory,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surname: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occupation: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<FlatProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename(serialize = "sharedWith"))]
    pub shared_with: Option<Vec<RelyingPartyUserBrief>>,
}

/**
Converts profile to GDPR profile
*/
impl TryFrom<Profile> for GdprProfile {
    type Error = StateError;
    fn try_from(value: Profile) -> Result<Self, Self::Error> {
        let mut res = GdprProfile::default();
        res.category = value.category;
        res.shared_with = value.shared_with.and_then(|v|
            Some(v.iter().map(|company| company.name.clone()).collect::<Vec<String>>())
        );
        for detail in value.details.into_iter() {
            let detail_type = detail.name;
            if let Ok(flat_profile_detail) = FlatProfileDetail::try_from(detail) {
                let detail = flat_profile_detail.value.clone();
                match detail_type {
                    ClaimName::Photo => res.photo = Some(detail),
                    ClaimName::Title => res.title = Some(detail),
                    ClaimName::Gender => res.gender = Some(detail),
                    ClaimName::Name => res.name = Some(detail),
                    ClaimName::Surname => res.surname = Some(detail),
                    ClaimName::Occupation => res.occupation = Some(detail),
                    ClaimName::DateOfBirth => res.date_of_birth = Some(detail),
                    ClaimName::Company => res.company = Some(detail),
                    ClaimName::Username => res.username = Some(detail),
                    ClaimName::Address => res.address = Some(detail),
                    ClaimName::Email => res.email = Some(detail),
                    ClaimName::Phone => res.phone = Some(detail),
                }
            }
        }
        Ok(res)
    }
}

/**
Converts inner profile to FlatProfile for frontend
*/
impl TryFrom<Profile> for FlatProfile {
    type Error = StateError;
    fn try_from(value: Profile) -> Result<Self, Self::Error> {
        let mut res = FlatProfile::default();
        res.id = value.id.clone();
        res.user_id = value.user_id.clone();
        res.category = value.category;
        res.shared_with = value.shared_with.clone();
        for detail in value.details.into_iter() {
            let detail_type = detail.name;
            if let Ok(flat_profile_detail) = FlatProfileDetail::try_from(detail) {
                match detail_type {
                    ClaimName::Photo => res.photo = Some(flat_profile_detail),
                    ClaimName::Title => res.title = Some(flat_profile_detail),
                    ClaimName::Gender => res.gender = Some(flat_profile_detail),
                    ClaimName::Name => res.name = Some(flat_profile_detail),
                    ClaimName::Surname => res.surname = Some(flat_profile_detail),
                    ClaimName::Occupation => res.occupation = Some(flat_profile_detail),
                    ClaimName::DateOfBirth => res.date_of_birth = Some(flat_profile_detail),
                    ClaimName::Company => res.company = Some(flat_profile_detail),
                    ClaimName::Username => res.username = Some(flat_profile_detail),
                    ClaimName::Address => res.address = Some(flat_profile_detail),
                    ClaimName::Email => res.email = Some(flat_profile_detail),
                    ClaimName::Phone => res.phone = Some(flat_profile_detail),
                }
            }
        }
        Ok(res)
    }
}

/**
Inner profile structure
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Profile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub category: ProfileCategory,
    pub details: Vec<ProfileDetail>,
    pub shared_with: Option<Vec<RelyingPartyUserBrief>>,
}

/**
Converts database profile to profile
*/
impl TryFrom<profile::ModelEx> for Profile {
    type Error = DatabaseError;

    fn try_from(value: profile::ModelEx) -> Result<Self, Self::Error> {
        let profile_category = match value
            .category
            .into_option() {
            Some(category_model_model) => {
                ProfileCategory::from_str(&category_model_model.name)
                    .map_err(|_| DatabaseError::FailedQuery("profile category matching".to_string()))?
            },
            None => ProfileCategory::Other("No category".to_string())
        };
        let mut profile_details = vec![];
        for profile_claims in value.profile_claims {
            let claim_model = profile_claims
                .claims
                .into_option()
                .ok_or(DatabaseError::NotFound("claims".to_string()))?;
            if let Ok(claim_name) = ClaimName::try_from(&claim_model.name) {
                profile_details.push(ProfileDetail {
                    id: profile_claims.claim_id.clone(),
                    name: claim_name,
                    value: profile_claims.value.clone(),
                })
            }
        }
        Ok(Profile {
            id: value.id.clone(),
            user_id: value.user_id.clone(),
            category: profile_category,
            details: profile_details,
            ..Default::default()
        })
    }
}


#[cfg(test)]
mod tests {
    use crate::data_models::{Address, ClaimValue};
    use super::*;

    #[test]
    fn test_gdpr_profile_from_profile() {
        let id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let profile = Profile {
            id: id.clone(),
            user_id: user_id.clone(),
            category: ProfileCategory::General,
            details: vec![
                ProfileDetail {
                    id: 0,
                    name: ClaimName::Photo,
                    value: "photo".to_string(),
                },
                ProfileDetail {
                    id: 1,
                    name: ClaimName::Name,
                    value: "name".to_string(),
                },
                ProfileDetail {
                    id: 2,
                    name: ClaimName::Surname,
                    value: "surname".to_string(),
                },
                ProfileDetail {
                    id: 3,
                    name: ClaimName::Username,
                    value: "username".to_string(),
                },
                ProfileDetail {
                    id: 4,
                    name: ClaimName::Title,
                    value: "title".to_string(),
                },
                ProfileDetail {
                    id: 5,
                    name: ClaimName::Gender,
                    value: "gender".to_string(),
                },
                ProfileDetail {
                    id: 6,
                    name: ClaimName::DateOfBirth,
                    value: "date_of_birth".to_string(),
                },
                ProfileDetail {
                    id: 7,
                    name: ClaimName::Phone,
                    value: "phone".to_string(),
                },
                ProfileDetail {
                    id: 8,
                    name: ClaimName::Address,
                    value: "{\"country\":\"country\", \"city\":\"city\", \"street\":\"street\", \"street_number\":\"street_number\"}".to_string(),
                },
                ProfileDetail {
                    id: 9,
                    name: ClaimName::Company,
                    value: "company".to_string(),
                },
                ProfileDetail {
                    id: 10,
                    name: ClaimName::Occupation,
                    value: "occupation".to_string(),
                },
                ProfileDetail {
                    id: 11,
                    name: ClaimName::Email,
                    value: "email".to_string(),
                },
            ],
            shared_with: Some(vec![RelyingPartyUserBrief {
                id: Uuid::new_v4(),
                name: "name".to_string(),
                logo: "logo".to_string(),
            }]),
        };
        let expected = GdprProfile {
            category: ProfileCategory::General,
            photo: Some(ClaimValue::String("photo".to_string())),
            title: Some(ClaimValue::String("title".to_string())),
            name: Some(ClaimValue::String("name".to_string())),
            surname: Some(ClaimValue::String("surname".to_string())),
            gender: Some(ClaimValue::String("gender".to_string())),
            phone: Some(ClaimValue::String("phone".to_string())),
            occupation: Some(ClaimValue::String("occupation".to_string())),
            company: Some(ClaimValue::String("company".to_string())),
            date_of_birth: Some(ClaimValue::String("date_of_birth".to_string())),
            username: Some(ClaimValue::String("username".to_string())),
            email: Some(ClaimValue::String("email".to_string())),
            address: Some(ClaimValue::Address(Address {
                country: Some("country".to_string()),
                city: Some("city".to_string()),
                street: Some("street".to_string()),
                street_number: Some("street_number".to_string()),
            })),
            shared_with: Some(vec!["name".to_string()]),
        };
        let result = GdprProfile::try_from(profile);
        assert!(result.is_ok());
        assert_eq!(expected, result.unwrap());
    }

    #[test]
    fn test_profile_to_flat_profile() {
        let id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let profile = Profile {
            id: id.clone(),
            user_id: user_id.clone(),
            category: ProfileCategory::General,
            details: vec![
                ProfileDetail {
                    id: 0,
                    name: ClaimName::Photo,
                    value: "photo".to_string(),
                },
                ProfileDetail {
                    id: 1,
                    name: ClaimName::Name,
                    value: "name".to_string(),
                },
                ProfileDetail {
                    id: 2,
                    name: ClaimName::Surname,
                    value: "surname".to_string(),
                },
                ProfileDetail {
                    id: 3,
                    name: ClaimName::Username,
                    value: "username".to_string(),
                },
                ProfileDetail {
                    id: 4,
                    name: ClaimName::Title,
                    value: "title".to_string(),
                },
                ProfileDetail {
                    id: 5,
                    name: ClaimName::Gender,
                    value: "gender".to_string(),
                },
                ProfileDetail {
                    id: 6,
                    name: ClaimName::DateOfBirth,
                    value: "date_of_birth".to_string(),
                },
                ProfileDetail {
                    id: 7,
                    name: ClaimName::Phone,
                    value: "phone".to_string(),
                },
                ProfileDetail {
                    id: 8,
                    name: ClaimName::Address,
                    value: "{\"country\":\"country\", \"city\":\"city\", \"street\":\"street\", \"street_number\":\"street_number\"}".to_string(),
                },
                ProfileDetail {
                    id: 9,
                    name: ClaimName::Company,
                    value: "company".to_string(),
                },
                ProfileDetail {
                    id: 10,
                    name: ClaimName::Occupation,
                    value: "occupation".to_string(),
                },
                ProfileDetail {
                    id: 11,
                    name: ClaimName::Email,
                    value: "email".to_string(),
                },
            ],
            shared_with: None,
        };
        let expected = FlatProfile {
            id,
            user_id,
            category: ProfileCategory::General,
            photo: Some(FlatProfileDetail { id: 0, value: ClaimValue::String("photo".to_string()) }),
            title: Some(FlatProfileDetail { id: 4, value: ClaimValue::String("title".to_string())}),
            name: Some(FlatProfileDetail { id: 1, value: ClaimValue::String("name".to_string())}),
            surname: Some(FlatProfileDetail { id: 2, value: ClaimValue::String("surname".to_string())}),
            gender: Some(FlatProfileDetail { id: 5, value: ClaimValue::String("gender".to_string())}),
            phone: Some(FlatProfileDetail { id: 7, value: ClaimValue::String("phone".to_string())}),
            occupation: Some(FlatProfileDetail { id: 10, value: ClaimValue::String("occupation".to_string())}),
            company: Some(FlatProfileDetail {
                id: 9,
                value: ClaimValue::String("company".to_string())
            }),
            date_of_birth: Some(FlatProfileDetail { id: 6, value: ClaimValue::String("date_of_birth".to_string())}),
            username: Some(FlatProfileDetail { id: 3, value: ClaimValue::String("username".to_string())}),
            email: Some(FlatProfileDetail { id: 11, value: ClaimValue::String("email".to_string())}),
            address: Some(FlatProfileDetail { id: 8, value: ClaimValue::Address(Address {
                country: Some("country".to_string()),
                city: Some("city".to_string()),
                street: Some("street".to_string()),
                street_number: Some("street_number".to_string()),
            })}),
            shared_with: None,
        };
        let result = FlatProfile::try_from(profile);
        assert!(result.is_ok());
        assert_eq!(expected, result.unwrap());
    }
}

