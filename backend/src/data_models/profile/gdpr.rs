use super::category::ProfileCategory;
use super::shared_profile::FlatSharedProfile;
use crate::data_models::{ClaimValue};
use serde::{Deserialize, Serialize};

/**
GDPR profile details.
Only contain the values
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct GdprProfile {
    pub category: ProfileCategory,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surname: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occupation: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename(serialize = "sharedWith"))]
    pub shared_with: Option<Vec<String>>,
}

/**
GDPR consented profile
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct GdprConsentProfile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surname: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occupation: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<ClaimValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<ClaimValue>,
}

/**
Converts flat shared profile to GDPR consented profile
*/
impl From<FlatSharedProfile> for GdprConsentProfile {
    fn from(value: FlatSharedProfile) -> Self {
        Self {
            photo: value.photo.and_then(|v| Some(v.value.clone())),
            title: value.title.and_then(|v| Some(v.value.clone())),
            name: value.name.and_then(|v| Some(v.value.clone())),
            surname: value.surname.and_then(|v| Some(v.value.clone())),
            gender: value.gender.and_then(|v| Some(v.value.clone())),
            phone: value.phone.and_then(|v| Some(v.value.clone())),
            occupation: value.occupation.and_then(|v| Some(v.value.clone())),
            company: value.company.and_then(|v| Some(v.value.clone())),
            date_of_birth: value.date_of_birth.and_then(|v| Some(v.value.clone())),
            username: value.username.and_then(|v| Some(v.value.clone())),
            email: value.email.and_then(|v| Some(v.value.clone())),
            address: value.address.and_then(|v| Some(v.value.clone())),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::data_models::{Address, FlatSharedProfileDetail};
    use super::*;

    #[test]
    fn test_gdpr_consent_from_flat_shared_profile() {
        let address = Address {
            country: Some("country".to_string()),
            city: Some("city".to_string()),
            street: Some("street".to_string()),
            street_number: Some("street_number".to_string()),
        };
        let flat_profile = FlatSharedProfile {
            photo: Some(FlatSharedProfileDetail {
                id: 0,
                value: ClaimValue::String("photo".to_string()),
                optional: false,
            }),
            title: Some(FlatSharedProfileDetail {
                id: 1,
                value: ClaimValue::String("title".to_string()),
                optional: false,
            }),
            name: Some(FlatSharedProfileDetail {
                id: 2,
                value: ClaimValue::String("name".to_string()),
                optional: false,
            }),
            surname: Some(FlatSharedProfileDetail {
                id: 3,
                value: ClaimValue::String("surname".to_string()),
                optional: false,
            }),
            gender: Some(FlatSharedProfileDetail {
                id: 4,
                value: ClaimValue::String("gender".to_string()),
                optional: false,
            }),
            phone: Some(FlatSharedProfileDetail {
                id: 5,
                value: ClaimValue::String("phone".to_string()),
                optional: false,
            }),
            occupation: Some(FlatSharedProfileDetail {
                id: 6,
                value: ClaimValue::String("occupation".to_string()),
                optional: false,
            }),
            company: Some(FlatSharedProfileDetail {
                id: 7,
                value: ClaimValue::String("company".to_string()),
                optional: false,
            }),
            date_of_birth: Some(FlatSharedProfileDetail {
                id: 8,
                value: ClaimValue::String("date_of_birth".to_string()),
                optional: false,
            }),
            username: Some(FlatSharedProfileDetail {
                id: 9,
                value: ClaimValue::String("username".to_string()),
                optional: false,
            }),
            email: Some(FlatSharedProfileDetail {
                id: 10,
                value: ClaimValue::String("email".to_string()),
                optional: false,
            }),
            address: Some(FlatSharedProfileDetail {
                id: 11,
                value: ClaimValue::Address(address.clone()),
                optional: false,
            }),
        };
        let expected = GdprConsentProfile {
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
            address: Some(ClaimValue::Address(address)),
        };
        let result = GdprConsentProfile::from(flat_profile);
        assert_eq!(expected, result);
    }
}