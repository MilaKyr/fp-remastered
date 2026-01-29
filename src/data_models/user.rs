use sea_orm::FromQueryResult;
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;
use utoipa::ToSchema;
use crate::database::postgres::partial_models::UserPartialModel;
use entity::users;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, ToSchema)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub username: Option<String>,
    pub name: Option<String>,
    pub surname: Option<String>,
    pub photo: Option<String>,
    pub last_authenticated: PrimitiveDateTime,
}

impl From<UserPartialModel> for User {
    fn from(user_db: UserPartialModel) -> Self {
        Self {
            id: user_db.id.clone(),
            username: user_db.username.clone(),
            name: user_db.name.clone(),
            surname: user_db.surname.clone(),
            email: user_db.auth.email.clone(),
            photo: user_db.photo.clone(),
            last_authenticated: user_db.auth.last_authenticated.clone(),
        }
    }
}

impl User {
    pub fn new(user_model: users::Model, last_authenticated: PrimitiveDateTime,
    email: String) -> Self {
        Self {
            id: user_model.id.clone(),
            username: user_model.username.clone(),
            name: user_model.name.clone(),
            surname: user_model.surname.clone(),
            photo: user_model.photo.clone(),
            email,
            last_authenticated,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default, FromQueryResult)]
pub struct LoggedUserModel {
    pub id: Uuid,
    pub password: String,
    pub key: String,
}


