use sea_orm::DerivePartialModel;
use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;
use crate::data_models::{GdprConsent, GdprProfile};

/**
Login settings
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Default)]
pub struct LoginSettings {
    pub on: bool,
}

/**
Login attempt partial database model
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, DerivePartialModel)]
#[sea_orm(entity = "entity::login_history::Entity")]
pub struct LoginAttempt {
    pub date: PrimitiveDateTime,
    pub user_agent: String,
}

/**
Login history with access history
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq)]
pub struct LoginHistory {
    pub on: bool,
    pub history: Vec<LoginAttempt>,
}

/**
Requested GDPR data type
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq)]
pub enum DataType {
    #[serde(alias="all")]
    All,
    #[serde(alias="profiles")]
    Profiles,
    #[serde(alias="consents")]
    Consents
}

/**
Structure to return on gdpr endpoints
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq)]
pub struct AllData {
    pub profiles: Vec<GdprProfile>,
    pub consents: Vec<GdprConsent>
}

/**
Enum that defines the types of requested data
*/
#[derive(Serialize, Deserialize, Debug, Eq, PartialEq)]
#[serde(untagged)]
pub enum RequestedData {
    All(AllData),
    Consents(Vec<GdprConsent>),
    Profiles(Vec<GdprProfile>)
}