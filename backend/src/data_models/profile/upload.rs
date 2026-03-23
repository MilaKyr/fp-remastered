use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::data_models::{ClaimValue, ProfileCategory};

/**
Profile claim.
Contains claim value and id
*/
#[derive(Serialize, PartialEq, Eq, Deserialize, Clone, Debug)]
pub struct ProfileClaim {
    pub id: i32,
    pub value: ClaimValue,
}


/**
Profile upload structure
*/
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct UploadProfile {
    pub category: ProfileCategory,
    pub details: Vec<ProfileClaim>,
}

impl UploadProfile {
    /// transform details to HashMap<ClaimID, ClaimValue>
    pub fn get_details_dict(&self) -> HashMap<i32, String> {
        self.details
            .iter()
            .map(|d| (d.id, d.value.to_string()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upload_profile_dict() {
        let profile_detail = UploadProfile {
            category: ProfileCategory::General,
            details: vec![
                ProfileClaim {
                    id: 0,
                    value: ClaimValue::String("1".to_string()),
                },
                ProfileClaim {
                    id: 1,
                    value: ClaimValue::String("2".to_string()),
                }
            ],
        };
        let expected = vec![
            (0, "1".to_string()),
            (1, "2".to_string()),
        ].into_iter().collect::<HashMap<i32, String>>();
        let result = profile_detail.get_details_dict();
        assert_eq!(expected, result);
    }
}