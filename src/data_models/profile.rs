use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use crate::data_models::ScopeName;
use crate::entity::{profile, profile_claim};
use crate::errors::DatabaseError;

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub enum ProfileCategory {
    General,
    Gaming,
    Professional,
    Private,
    Hobby,
    Studies,
    SelfImprovement,
    Other(String),
}


impl FromStr for ProfileCategory {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "general" => Ok(ProfileCategory::General),
            "gaming" => Ok(ProfileCategory::Gaming),
            "professional" => Ok(ProfileCategory::Professional),
            "private" => Ok(ProfileCategory::Private),
            "hobby" => Ok(ProfileCategory::Hobby),
            "studies" => Ok(ProfileCategory::Studies),
            "self-improvement" => Ok(ProfileCategory::SelfImprovement),
            _ => Ok(ProfileCategory::Other(s.to_string()))
        }
    }
}

impl Display for ProfileCategory {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ProfileCategory::General => write!(f, "General"),
            ProfileCategory::Gaming => write!(f, "Gaming"),
            ProfileCategory::Professional => write!(f, "Professional"),
            ProfileCategory::Private => write!(f, "Private"),
            ProfileCategory::Hobby => write!(f, "Hobby"),
            ProfileCategory::Studies => write!(f, "Studies"),
            ProfileCategory::SelfImprovement => write!(f, "Self-improvement"),
            ProfileCategory::Other(other_category) => write!(f, "{}", other_category),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct ProfileDetail {
    pub id: i32,
    pub name: ScopeName,
    pub value: String,
}


impl TryFrom<(&profile_claim::Model, &String)> for ProfileDetail {
    type Error = DatabaseError;

    fn try_from(value: (&profile_claim::Model, &String)) -> Result<Self, Self::Error> {
        let (profile_claim_model, claim_name) = value;
        Ok(Self {
            id: profile_claim_model.claim_id,
            name: ScopeName::from_str(claim_name).map_err(|_| DatabaseError::NotFound("profile claim name".to_string()))?,
            value: profile_claim_model.value.clone(),
        })
    }
}


#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct Profile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub category: ProfileCategory,
    pub details: Vec<ProfileDetail>
}

impl Profile {
    pub fn get_details_dict(&self) -> HashMap<i32, String> {
        self.details.iter().map(|d| (d.id, d.value.clone())).collect()
    }

    pub fn from_new_profile(new_profile: NewProfile, id: Uuid) -> Self {
        Self {
            id,
            user_id: new_profile.user_id.clone(),
            category: new_profile.category.clone(),
            details: new_profile.details.clone()
        }
    }
}


impl TryFrom<profile::ModelEx> for Profile {
    type Error = DatabaseError;

    fn try_from(value: profile::ModelEx) -> Result<Self, Self::Error> {
        if let Some(category_name) = value.category.into_option() {
            let category = ProfileCategory::from_str(&category_name.name).map_err(|_| DatabaseError::NotFound("profile category".to_string()))?;
            let mut profile_details = vec![];
            for profile_claim in value.profile_claims.iter() {
                let profile_claims = profile_claim.claims.as_ref().ok_or(DatabaseError::NotFound("profile claim value".to_string()))?;
                profile_details.push(
                    ProfileDetail {
                        id: profile_claim.claim_id.clone(),
                        name: ScopeName::from_str(&profile_claims.name).map_err(|_| DatabaseError::NotFound("profile claim name".to_string()))?,
                        value: profile_claim.value.clone(),
                    });
            }
            return Ok(Self {
                id: value.id.clone(),
                user_id: value.user_id.clone(),
                category,
                details: profile_details,
            })
        }
        Err(DatabaseError::NotFound("Profile model".to_string()))
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct NewProfile {
    pub user_id: Uuid,
    pub category: ProfileCategory,
    pub details: Vec<ProfileDetail>
}
