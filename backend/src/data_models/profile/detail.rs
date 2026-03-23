use crate::data_models::{Address, ClaimName, ClaimValue};
use crate::database::postgres::partial_models::{
    ProfileClaimsPartialModel, SharedProfileClaimsPartialModel,
};
use crate::errors::{DatabaseError, StateError};
use serde::{Deserialize, Serialize};

/**
Profile detail.
Contains id, claim name and value
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ProfileDetail {
    pub id: i32,
    pub name: ClaimName,
    pub value: String,
}

/**
Flat profile details for frontend.
Contains only id and value
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlatProfileDetail {
    pub id: i32,
    pub value: ClaimValue,
}


/**
Converts profile detail to flat profile details for frontend
*/
impl TryFrom<ProfileDetail> for FlatProfileDetail {
    type Error = StateError;
    fn try_from(value: ProfileDetail) -> Result<Self, Self::Error> {
        let val = if value.name == ClaimName::Address {
            let address: Address = serde_json::from_str(&value.value)?;
            ClaimValue::Address(address)
        } else {
            ClaimValue::String(value.value.to_string())
        };
        Ok(Self {
            id: value.id.clone(),
            value: val,
        })
    }
}

/**
Converts shared profile claims to profile detail
*/
impl TryFrom<SharedProfileClaimsPartialModel> for ProfileDetail {
    type Error = DatabaseError;
    fn try_from(value: SharedProfileClaimsPartialModel) -> Result<Self, Self::Error> {
        // tries to convert claim name from database model
        let scope_name = ClaimName::try_from(&value.claim.name)
            .map_err(|_| DatabaseError::NotFound("profile claim name".to_string()))?;
        Ok(Self {
            id: value.claim.id.clone(),
            name: scope_name,
            value: value.value.to_string(),
        })
    }
}

/**
Converts partial model to profile detail
*/
impl TryFrom<ProfileClaimsPartialModel> for ProfileDetail {
    type Error = DatabaseError;

    fn try_from(value: ProfileClaimsPartialModel) -> Result<Self, Self::Error> {
        Ok(Self {
            id: value.claim.id.clone(),
            name: ClaimName::try_from(&value.claim.name)
                .map_err(|_| DatabaseError::NotFound("profile claim name".to_string()))?,
            value: value.value.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;
    use crate::database::postgres::partial_models::ClaimPartialModel;
    use super::*;

    #[test]
    fn test_profile_detail_to_flat() {
        let profile_detail = ProfileDetail {
            id: 1,
            name: ClaimName::Name,
            value: "name".to_string(),
        };
        let expected = FlatProfileDetail {
            id: 1,
            value: ClaimValue::String("name".to_string()),
        };
        let result = FlatProfileDetail::try_from(profile_detail);
        assert!(result.is_ok());
        assert_eq!(expected, result.unwrap());
    }

    #[test]
    fn test_profile_detail_from_model() {
        let model = ProfileClaimsPartialModel {
            id: Uuid::default(),
            claim: ClaimPartialModel {
                id: 1,
                name: entity::sea_orm_active_enums::ScopeType::ProfileName,
            },
            value: "name".to_string(),
        };
        let expected = ProfileDetail {
            id: 1,
            name: ClaimName::Name,
            value: "name".to_string(),
        };
        let result = ProfileDetail::try_from(model);
        assert!(result.is_ok());
        assert_eq!(expected, result.unwrap());
    }

    #[test]
    fn test_profile_detail_from_shared_model() {
        let model = SharedProfileClaimsPartialModel {
            claim: ClaimPartialModel {
                id: 1,
                name: entity::sea_orm_active_enums::ScopeType::ProfileName,
            },
            value: "name".to_string(),
            original_value: "original_name".to_string(),
        };
        let expected = ProfileDetail {
            id: 1,
            name: ClaimName::Name,
            value: "name".to_string(),
        };
        let result = ProfileDetail::try_from(model);
        assert!(result.is_ok());
        assert_eq!(expected, result.unwrap());
    }
}