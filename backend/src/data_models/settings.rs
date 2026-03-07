use sea_orm::DerivePartialModel;
use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;
use utoipa::ToSchema;
use crate::data_models::{GdprConsent, GdprProfile};

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, ToSchema, Default)]
pub struct SessionSettings {
    pub duration: i64,
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, ToSchema, Default)]
pub struct LoginSettings {
    pub on: bool,
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, ToSchema, DerivePartialModel)]
#[sea_orm(entity = "entity::login_history::Entity")]
pub struct LoginAttempt {
    pub date: PrimitiveDateTime,
    pub user_agent: String,
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, ToSchema)]
pub struct LoginHistory {
    pub on: bool,
    pub history: Vec<LoginAttempt>,
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, ToSchema)]
pub enum DataType {
    #[serde(alias="all")]
    All,
    #[serde(alias="profiles")]
    Profiles,
    #[serde(alias="consents")]
    Consents
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq)]
pub struct AllData {
    pub profiles: Vec<GdprProfile>,
    pub consents: Vec<GdprConsent>
}
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq)]
#[serde(untagged)]
pub enum RequestedData {
    All(AllData),
    Consents(Vec<GdprConsent>),
    Profiles(Vec<GdprProfile>)
}