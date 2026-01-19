use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use crate::data_models::{ClaimName, ScopeType};
use crate::database::postgres::partial_models::{SharedProfileClaimsPartialModel, ProfileClaimsPartialModel};
use crate::entity::{profile, profile_claim};
use crate::errors::DatabaseError;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(Clone, Debug, EnumIter, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub enum ProfileCategory {
    #[default]
    General,
    Gaming,
    Professional,
    Private,
    Hobby,
    Studies,
    SelfImprovement,
    Other(String),
}

impl ProfileCategory {
    pub fn predefined() -> Vec<Self> {
        let mut all = vec![];
        for cat in ProfileCategory::iter() {
            if let ProfileCategory::Other(_) = cat  {
                continue;
            }
            all.push(cat);
        }
        all
    }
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub struct ProfileDetail {
    pub id: i32,
    pub name: ClaimName,
    pub value: String,
}

impl TryFrom<SharedProfileClaimsPartialModel> for ProfileDetail {
    type Error = DatabaseError;
    fn try_from(value: SharedProfileClaimsPartialModel) -> Result<Self, Self::Error> {
        let scope_name = ClaimName::try_from(&value.claim.name)
            .map_err(|_| DatabaseError::NotFound("profile claim name".to_string()))?;
        Ok(Self {
            id: value.claim.id.clone(),
            name: scope_name,
            value: value.value.to_string(),
        })
    }
}

impl TryFrom<(&profile_claim::Model, &String)> for ProfileDetail {
    type Error = DatabaseError;

    fn try_from(value: (&profile_claim::Model, &String)) -> Result<Self, Self::Error> {
        let (profile_claim_model, claim_name) = value;
        Ok(Self {
            id: profile_claim_model.claim_id,
            name: ClaimName::from_str(claim_name).map_err(|_| DatabaseError::NotFound("profile claim name".to_string()))?,
            value: profile_claim_model.value.clone(),
        })
    }
}

impl TryFrom<ProfileClaimsPartialModel> for ProfileDetail {
    type Error = DatabaseError;

    fn try_from(value: ProfileClaimsPartialModel) -> Result<Self, Self::Error> {
        Ok(Self {
            id: value.claim.id.clone(),
            name: ClaimName::try_from(&value.claim.name).map_err(|_| DatabaseError::NotFound("profile claim name".to_string()))?,
            value: value.value.clone(),
        })
    }
}


#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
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
        let profile_category_model = value.category.into_option()
            .ok_or(DatabaseError::NotFound("profile category".to_string()))?;
        let profile_category = ProfileCategory::from_str(&profile_category_model.name)
            .map_err(|_| DatabaseError::FailedQuery("profile category matching".to_string()))?;
        let mut profile_details = vec![];
        for profile_claims in value.profile_claims {
            let claim_model = profile_claims.claims.into_option()
                .ok_or(DatabaseError::NotFound("claims".to_string()))?;
            if let Ok(claim_name) = ClaimName::try_from(&claim_model.name) {
                profile_details.push(
                    ProfileDetail {
                        id: profile_claims.claim_id.clone(),
                        name: claim_name,
                        value: profile_claims.value.clone(),
                    }
                )
            }
        }
        Ok(Profile {
            id: value.id.clone(),
            user_id: value.user_id.clone(),
            category: profile_category,
            details: profile_details
        })
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct NewProfile {
    pub user_id: Uuid,
    pub category: ProfileCategory,
    pub details: Vec<ProfileDetail>
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, ToSchema, Default)]
pub struct SharedProfileBrief {
    pub id: Uuid,
    pub username: Option<String>,
    pub email: Option<String>,
    pub photo: Option<String>
}


#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, ToSchema)]
pub struct SharedProfileWithOriginal {
    pub claim_id: i32,
    pub name: ScopeType,
    pub shared_value: String,
    pub original_value: Option<String>
}


