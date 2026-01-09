use sea_orm::FromQueryResult;
use uuid::Uuid;
use serde::{Serialize, Deserialize};
use time::PrimitiveDateTime;
use utoipa::ToSchema;
use crate::database::postgres::partial_models::UserPartialModel;
use crate::entity::users;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, ToSchema)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub surname: String,
    pub last_authenticated: PrimitiveDateTime,
}

impl From<UserPartialModel> for User {
    fn from(user_db: UserPartialModel) -> Self {
        Self {
            id: user_db.id.clone(),
            name: user_db.name.clone(),
            surname: user_db.surname.clone(),
            last_authenticated: user_db.auth.last_authenticated.clone(),
        }
    }
}

impl User {
    pub fn new(user_model: users::Model, last_authenticated: PrimitiveDateTime) -> Self {
        Self {
            id: user_model.id.clone(),
            name: user_model.name.clone(),
            surname: user_model.surname.clone(),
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


