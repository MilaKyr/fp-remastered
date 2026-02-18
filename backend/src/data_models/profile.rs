use crate::data_models::{Address, ClaimName, ClaimValue, RelyingPartyUserBrief, ScopeType};
use crate::database::postgres::partial_models::{
    ProfileClaimsPartialModel, SharedProfileClaimsPartialModel,
};
use crate::errors::{DatabaseError, StateError};
use entity::{profile, profile_claim};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use utoipa::ToSchema;
use uuid::Uuid;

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
    #[serde(untagged)]
    Other(String),
}

impl ProfileCategory {
    pub fn predefined() -> Vec<Self> {
        let mut all = vec![];
        for cat in ProfileCategory::iter() {
            if let ProfileCategory::Other(_) = cat {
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
            "General" => Ok(ProfileCategory::General),
            "Gaming" => Ok(ProfileCategory::Gaming),
            "Professional" => Ok(ProfileCategory::Professional),
            "Private" => Ok(ProfileCategory::Private),
            "Hobby" => Ok(ProfileCategory::Hobby),
            "Studies" => Ok(ProfileCategory::Studies),
            "Self-Improvement" => Ok(ProfileCategory::SelfImprovement),
            _ => Ok(ProfileCategory::Other(s.to_string())),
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct FlatProfileDetail {
    pub id: i32,
    pub value: ClaimValue,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct FlatSharedProfileDetail {
    pub id: i32,
    pub value: ClaimValue,
    pub optional: bool,
}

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
            name: ClaimName::from_str(claim_name)
                .map_err(|_| DatabaseError::NotFound("profile claim name".to_string()))?,
            value: profile_claim_model.value.clone(),
        })
    }
}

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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub struct FlatSharedProfile {
    pub id: Uuid,
    pub category: ProfileCategory,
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

fn merge_addresses(profile_address: Address, shared_address: Address) -> Address {
    let mut fin = Address::default();
    if shared_address.country.is_some() {
        fin.country = profile_address.country;
    }
    if shared_address.city.is_some() {
        fin.city = profile_address.city;
    }
    if shared_address.street.is_some() {
        fin.street = profile_address.street;
    }
    if shared_address.street_number.is_some() {
        fin.street_number = profile_address.street_number;
    }
    fin
}

impl FlatSharedProfile {
    pub fn new_from_claims(
        id: &Uuid,
        category: String,
        profile_claims: Vec<ProfileClaimsPartialModel>,
        optional: HashMap<i32, bool>,
        shared_profile_claim_ids: Vec<(i32, String)>,
    ) -> Result<Self, DatabaseError> {
        let mut res = Self {
            id: id.clone(),
            category: ProfileCategory::from_str(&category).unwrap(), // should never fail
            ..Default::default()
        };
        for detail in profile_claims.into_iter() {
            let detail_type = ClaimName::try_from(detail.claim.name)
                .map_err(|_| DatabaseError::NotFound("claim name".to_string()))?;
            if let Some(opt) = optional.get(&detail.claim.id) {
                let val = if detail_type == ClaimName::Address {
                    let address: Address = serde_json::from_str(&detail.value)?;
                    let position = shared_profile_claim_ids
                        .iter()
                        .position(|v| v.0 == detail.claim.id)
                        .ok_or(DatabaseError::FailedQuery(
                            "Address should be both in shared and profile claims".to_string(),
                        ))?;
                    let shared_address =
                        serde_json::from_str(&shared_profile_claim_ids[position].1)?;

                    ClaimValue::Address(merge_addresses(address, shared_address))
                } else {
                    ClaimValue::String(detail.value.to_string())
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub struct UploadProfile {
    pub category: ProfileCategory,
    pub details: Vec<ProfileClaim>,
}

impl UploadProfile {
    pub fn get_details_dict(&self) -> HashMap<i32, String> {
        self.details
            .iter()
            .map(|d| (d.id, d.value.to_string()))
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub struct Profile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub category: ProfileCategory,
    pub details: Vec<ProfileDetail>,
    pub shared_with: Option<Vec<RelyingPartyUserBrief>>,
}

impl TryFrom<profile::ModelEx> for Profile {
    type Error = DatabaseError;

    fn try_from(value: profile::ModelEx) -> Result<Self, Self::Error> {
        let profile_category_model = value
            .category
            .into_option()
            .ok_or(DatabaseError::NotFound("profile category".to_string()))?;
        let profile_category = ProfileCategory::from_str(&profile_category_model.name)
            .map_err(|_| DatabaseError::FailedQuery("profile category matching".to_string()))?;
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

#[derive(Serialize, PartialEq, Eq, Deserialize, Clone, Debug, ToSchema)]
pub struct ProfileClaim {
    pub id: i32,
    pub value: ClaimValue,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, ToSchema, Default)]
pub struct SharedProfileBrief {
    pub id: Uuid,
    pub username: Option<String>,
    pub email: Option<String>,
    pub photo: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, ToSchema)]
pub struct SharedProfileWithOriginal {
    pub claim_id: i32,
    pub name: ScopeType,
    pub original_value: Option<String>,
    pub optional: bool,
}
