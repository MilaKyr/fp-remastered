use crate::data_models::{Address, ClaimName, ClaimValue};
use crate::database::postgres::partial_models::{SharedProfileClaimsPartialModel};
use crate::errors::{DatabaseError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/**
Flat shared profile detail for frontend.
Contains id, value and indicator if its optional
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlatSharedProfileDetail {
    pub id: i32,
    pub value: ClaimValue,
    pub optional: bool,
}

/**
Flat share profile for frontend
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct FlatSharedProfile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surname: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occupation: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<FlatSharedProfileDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<FlatSharedProfileDetail>,
}

impl FlatSharedProfile {
    /// creates new profile from the claims
    /// * `shared_profile_claims` - iterator over the shared profile claims
    /// * `optional` - hashmap with claim ID and optional indicator
    pub fn new_from_claims(
        shared_profile_claims: &[SharedProfileClaimsPartialModel],
        optional: HashMap<i32, bool>,
    ) -> Result<Self, DatabaseError> {
        let mut res = Self::default();
        // for each detail, try to decode its claim name and claim value
        // then assign to the appropriate field
        for detail in shared_profile_claims.into_iter() {
            let detail_type = ClaimName::try_from(detail.claim.name)
                .map_err(|_| DatabaseError::NotFound("claim name".to_string()))?;
            if let Some(opt) = optional.get(&detail.claim.id) {
                let val = if detail_type == ClaimName::Address {
                    let address: Address = serde_json::from_str(&detail.original_value)?;
                    ClaimValue::Address(address)
                } else {
                    ClaimValue::String(detail.original_value.to_string())
                };
                let shared_detail = FlatSharedProfileDetail {
                    id: detail.claim.id,
                    value: val,
                    optional: *opt,
                };
                match detail_type {
                    ClaimName::Photo => res.photo = Some(shared_detail),
                    ClaimName::Title => res.title = Some(shared_detail),
                    ClaimName::Gender => res.gender = Some(shared_detail),
                    ClaimName::Name => res.name = Some(shared_detail),
                    ClaimName::Surname => res.surname = Some(shared_detail),
                    ClaimName::Occupation => res.occupation = Some(shared_detail),
                    ClaimName::DateOfBirth => res.date_of_birth = Some(shared_detail),
                    ClaimName::Company => res.company = Some(shared_detail),
                    ClaimName::Username => res.username = Some(shared_detail),
                    ClaimName::Address => res.address = Some(shared_detail),
                    ClaimName::Email => res.email = Some(shared_detail),
                    ClaimName::Phone => res.phone = Some(shared_detail),
                }
            }
        }
        Ok(res)
    }
}

#[cfg(test)]
mod tests {
    use entity::sea_orm_active_enums::ScopeType;
    use crate::data_models::{Address, FlatSharedProfileDetail};
    use crate::database::postgres::partial_models::ClaimPartialModel;
    use super::*;

    #[test]
    fn test_flat_shared_profile_from_claims() {
        let address = Address {
            country: Some("country".to_string()),
            city: Some("city".to_string()),
            street: Some("street".to_string()),
            street_number: Some("street_number".to_string()),
        };
        let expected = FlatSharedProfile {
            photo: Some(FlatSharedProfileDetail {
                id: 0,
                value: ClaimValue::String("original_photo".to_string()),
                optional: false,
            }),
            title: Some(FlatSharedProfileDetail {
                id: 1,
                value: ClaimValue::String("original_title".to_string()),
                optional: false,
            }),
            name: Some(FlatSharedProfileDetail {
                id: 2,
                value: ClaimValue::String("original_name".to_string()),
                optional: false,
            }),
            surname: Some(FlatSharedProfileDetail {
                id: 3,
                value: ClaimValue::String("original_surname".to_string()),
                optional: false,
            }),
            gender: Some(FlatSharedProfileDetail {
                id: 4,
                value: ClaimValue::String("original_gender".to_string()),
                optional: false,
            }),
            phone: Some(FlatSharedProfileDetail {
                id: 5,
                value: ClaimValue::String("original_phone".to_string()),
                optional: false,
            }),
            occupation: Some(FlatSharedProfileDetail {
                id: 6,
                value: ClaimValue::String("original_occupation".to_string()),
                optional: false,
            }),
            company: Some(FlatSharedProfileDetail {
                id: 7,
                value: ClaimValue::String("original_company".to_string()),
                optional: false,
            }),
            date_of_birth: Some(FlatSharedProfileDetail {
                id: 8,
                value: ClaimValue::String("original_date_of_birth".to_string()),
                optional: false,
            }),
            username: Some(FlatSharedProfileDetail {
                id: 9,
                value: ClaimValue::String("original_username".to_string()),
                optional: true,
            }),
            email: Some(FlatSharedProfileDetail {
                id: 10,
                value: ClaimValue::String("original_email".to_string()),
                optional: true,
            }),
            address: Some(FlatSharedProfileDetail {
                id: 11,
                value: ClaimValue::Address(address.clone()),
                optional: false,
            }),
        };
        let result = FlatSharedProfile::new_from_claims(
            &[
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 0,
                        name: ScopeType::ProfilePhoto,
                    },
                    value: "photo".to_string(),
                    original_value: "original_photo".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 1,
                        name: ScopeType::ProfileTitle,
                    },
                    value: "title".to_string(),
                    original_value: "original_title".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 2,
                        name: ScopeType::ProfileName,
                    },
                    value: "name".to_string(),
                    original_value: "original_name".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 3,
                        name: ScopeType::ProfileSurname,
                    },
                    value: "surname".to_string(),
                    original_value: "original_surname".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 4,
                        name: ScopeType::ProfileGender,
                    },
                    value: "gender".to_string(),
                    original_value: "original_gender".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 5,
                        name: ScopeType::ProfilePhone,
                    },
                    value: "phone".to_string(),
                    original_value: "original_phone".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 6,
                        name: ScopeType::ProfileOccupation,
                    },
                    value: "occupation".to_string(),
                    original_value: "original_occupation".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 7,
                        name: ScopeType::ProfileCompany,
                    },
                    value: "company".to_string(),
                    original_value: "original_company".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 8,
                        name: ScopeType::ProfileDateOfBirth,
                    },
                    value: "date_of_birth".to_string(),
                    original_value: "original_date_of_birth".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 9,
                        name: ScopeType::ProfileUsername,
                    },
                    value: "username".to_string(),
                    original_value: "original_username".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 10,
                        name: ScopeType::ProfileEmail,
                    },
                    value: "email".to_string(),
                    original_value: "original_email".to_string(),
                },
                SharedProfileClaimsPartialModel {
                    claim: ClaimPartialModel {
                        id: 11,
                        name: ScopeType::ProfileAddress,
                    },
                    value: "address".to_string(),
                    original_value: "{\"country\": \"country\", \"city\": \"city\", \"street\": \"street\", \"street_number\": \"street_number\"}".to_string(),
                }
            ],
            vec![
                (0, false), (1, false), (2, false),
                (3, false), (4, false), (5, false),
                (6, false), (7, false), (8, false),
                (9, true), (10, true), (11, false)
            ].into_iter().collect(),
        );
        assert!(result.is_ok());
        assert_eq!(expected, result.unwrap());
    }
}