use crate::database::postgres::partial_models::UserPartialModel;
use sea_orm::FromQueryResult;
use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, ToSchema)]
pub struct PartialUserUpload {
    pub username: Option<String>,
    pub name: Option<String>,
    pub photo: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, ToSchema)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub username: Option<String>,
    pub name: Option<String>,
    pub photo: Option<String>,
    pub last_authenticated: PrimitiveDateTime,
    pub otp_enabled: bool,
}

impl From<UserPartialModel> for User {
    fn from(user_db: UserPartialModel) -> Self {
        Self {
            id: user_db.id.clone(),
            username: user_db.username.clone(),
            name: user_db.name.clone(),
            email: user_db.auth.email.clone(),
            photo: user_db.photo.clone(),
            last_authenticated: user_db.auth.last_authenticated.clone(),
            otp_enabled: user_db.user_settings.otp_enabled && user_db.user_settings.otp_verified
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default, FromQueryResult)]
pub struct LoggedUserModel {
    pub id: Uuid,
    pub password: String,
    pub key: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct LoggedUserResponse {
    pub id: Uuid,
    pub key: String,
    pub otp_enabled: bool,
}
