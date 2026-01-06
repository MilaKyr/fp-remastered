use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use crate::database::postgres::partial_models::RelyingPartyPartialModel;
use crate::entity::relying_party;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, ToSchema)]
pub struct RelyingPartyUserBrief {
    id: Uuid,
    name: String,
    logo: Vec<u8>,
}

impl From<&relying_party::Model> for RelyingPartyUserBrief {
    fn from(value: &relying_party::Model) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            logo: value.logo_binary.clone(),
        }
    }
}

impl From<&relying_party::ModelEx> for RelyingPartyUserBrief {
    fn from(value: &relying_party::ModelEx) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            logo: value.logo_binary.clone(),
        }
    }
}

impl From<&RelyingPartyPartialModel> for RelyingPartyUserBrief {
    fn from(value: &RelyingPartyPartialModel) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            logo: value.logo_binary.clone(),
        }
    }
}