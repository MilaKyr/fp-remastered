use serde::{Serialize, Deserialize};
use utoipa::ToSchema;
use uuid::Uuid;
use crate::data_models::scope::ScopeName;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AcceptedScope {
    pub id: i32,
    pub name: ScopeName,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Consent {
    pub rp_id: Uuid,
    pub profile_id: Uuid,
    pub scopes: Vec<AcceptedScope>,
}




