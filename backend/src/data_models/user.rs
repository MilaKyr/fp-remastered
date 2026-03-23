use crate::database::postgres::partial_models::UserPartialModel;
use sea_orm::FromQueryResult;
use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;
use uuid::Uuid;

/**
Holds updated user personal data
*/
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct PartialUserUpload {
    pub username: Option<String>,
    pub name: Option<String>,
    pub photo: Option<String>,
}

/**
User information
*/
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub username: Option<String>,
    pub name: Option<String>,
    pub photo: Option<String>,
    pub last_authenticated: PrimitiveDateTime,
    pub otp_enabled: bool,
}

/**
Converts from user's partial database model to user
*/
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

/**
Logged user
*/
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default, FromQueryResult)]
pub struct LoggedUserModel {
    pub id: Uuid,
    pub password: String,
    pub key: String,
}

/**
Response after user logins
*/
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct LoggedUserResponse {
    pub id: Uuid,
    pub key: String,
    pub otp_enabled: bool,
}

#[cfg(test)]
mod tests {
    use crate::database::postgres::partial_models::{Auth, UserSettingOtp};
    use super::*;

    #[test]
    fn test_user_partial_model_to_user() {
        let user_id = Uuid::new_v4();
        let expected = User {
            id: user_id.clone(),
            email: "email".to_string(),
            username: None,
            name: None,
            photo: None,
            last_authenticated: PrimitiveDateTime::MIN,
            otp_enabled: false,
        };
        let partial_model = UserPartialModel {
            id: user_id,
            username: None,
            name: None,
            photo: None,
            auth: Auth { email: "email".to_string(), last_authenticated: PrimitiveDateTime::MIN },
            user_settings: UserSettingOtp { otp_enabled: false, otp_verified: true },
        };
        let result = User::from(partial_model);
        assert_eq!(expected, result);
    }
}