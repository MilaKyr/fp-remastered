use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use crate::data_models::{AcceptedScope, ScopeName};

#[derive(Serialize, Deserialize, Debug, ToSchema, Default, Clone)]
pub struct UserInfoResponse {
    sub: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    photo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    surname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    occupation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_of_birth: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    company: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    phone: Option<String>,
}


impl UserInfoResponse {
    pub fn new(sub: String, scopes: Vec<AcceptedScope>) -> Self {
        let mut res = UserInfoResponse::default();
        res.sub = sub;
        for scope in scopes.into_iter() {
            match  scope.name {
                ScopeName::Photo => res.photo = Some(scope.value),
                ScopeName::Title => res.title = Some(scope.value),
                ScopeName::Name => res.name = Some(scope.value),
                ScopeName::Surname => res.surname = Some(scope.value),
                ScopeName::Occupation => res.occupation = Some(scope.value),
                ScopeName::DateOfBirth => res.date_of_birth = Some(scope.value),
                ScopeName::Company => res.company = Some(scope.value),
                ScopeName::Email => res.email = Some(scope.value),
                ScopeName::Address => res.address = Some(scope.value),
                ScopeName::Phone => res.phone = Some(scope.value),
                _ => {}
            }
        }
        res
    }
}