use sea_orm::FromQueryResult;
use uuid::Uuid;
use crate::entity::users;
use serde::{Serialize, Deserialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default, ToSchema)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub surname: String,
}

impl From<users::Model> for User {
    fn from(user_db: users::Model) -> Self {
        Self {
            id: user_db.id.clone(),
            name: user_db.name.clone(),
            surname: user_db.surname.clone(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default, FromQueryResult)]
pub struct LoggedUserModel {
    pub id: Uuid,
    pub password: String,
    pub key: String,
}

#[cfg(test)]
mod tests {
    use time::PrimitiveDateTime;
    use super::*;

    #[test]
    fn test_user() {
        let id = Uuid::new_v4();
        let name = "Test".to_string();
        let surname = "SurnameTest".to_string();
        let now_odt = time::OffsetDateTime::now_utc();
        let now_pdt = PrimitiveDateTime::new(now_odt.date(), now_odt.time());
        let user_model = users::Model {
            id: id.clone(),
            auth_id: Uuid::default(),
            photo: None,
            name: name.to_string(),
            surname: surname.clone(),
            created_at: now_pdt,
            modified_at: None,
        };
        let user = User::from(user_model);
        assert_eq!(user.id, id);
        assert_eq!(user.name, name);
        assert_eq!(user.surname, surname);
    }
}

