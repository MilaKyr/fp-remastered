use std::collections::HashSet;
use std::fmt;
use serde::{de, Deserialize, Deserializer, Serialize};
use crate::data_models::pkce::PKCE;
use crate::errors::{AuthRequestUserError};
use utoipa::ToSchema;
use crate::data_models::Client;

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Copy, Clone, ToSchema)]
pub enum ScopeName {
    #[serde(alias = "open_id")]
    OpenId,
    #[serde(alias = "photo")]
    Photo,
    #[serde(alias = "title")]
    Title,
    #[serde(alias = "name")]
    Name,
    #[serde(alias = "surname")]
    Surname,
    #[serde(alias = "occupation")]
    Occupation,
    #[serde(alias = "date_of_birth")]
    DateOfBirth,
    #[serde(alias = "company")]
    Company,
    #[serde(alias = "email")]
    Email,
    #[serde(alias = "address")]
    Address,
    #[serde(alias = "phone_number")]
    Phone
}

impl ScopeName {
    pub fn decode(name: &String) -> Self {
        match name.as_str() {
            "open_id" => ScopeName::OpenId,
            "photo" => ScopeName::Photo,
            "title" => ScopeName::Title,
            "name" => ScopeName::Name,
            "surname" => ScopeName::Surname,
            "email" => ScopeName::Email,
            "phone" => ScopeName::Phone,
            "occupation" => ScopeName::Occupation,
            "company" => ScopeName::Company,
            "date_of_birth" => ScopeName::DateOfBirth,
            "address" => ScopeName::Address,
            _ => unreachable!()
        }
    }

    pub fn encode(&self) -> String {
        match self {
            ScopeName::OpenId => "open_id".to_string(),
            ScopeName::Photo  => "photo".to_string(),
            ScopeName::Title => "title".to_string(),
            ScopeName::Name  => "name".to_string(),
            ScopeName::Surname => "surname".to_string(),
            ScopeName::Email => "email".to_string(),
            ScopeName::Phone => "phone".to_string(),
            ScopeName::Occupation => "occupation".to_string(),
            ScopeName::Company => "company".to_string(),
            ScopeName::DateOfBirth => "date_of_birth".to_string(),
            ScopeName::Address => "address".to_string(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, Clone, ToSchema)]
pub struct Scope {
    pub id: i32,
    pub name: ScopeName,
    pub purpose: String,
    pub optional: bool
}

impl Scope {
    pub fn try_from(id: i32, name: String, purpose: String, optional: bool) -> Result<Scope, AuthRequestUserError> {
        let scope_name = ScopeName::decode(&name);
        Ok(Self {
            id,
            name: scope_name,
            purpose,
            optional
        })
    }
}

#[derive(Serialize, Deserialize, Debug, ToSchema, Default)]
pub enum ResponseType {
    #[serde(rename = "code")]
    #[default]
    Code,
}

#[derive(Serialize, Deserialize, Debug, ToSchema)]
pub struct AuthRequest {
    response_type: ResponseType,
    pub(crate) client: Client,
    #[serde(deserialize_with = "deserialize_scope")]
    scope: Vec<ScopeName>,
    pkce: PKCE,
    pub state: Option<String>,
    pub nonce: Option<String>,
    response_mode: Option<String>,
    max_age: Option<u32>,
    id_token_hint: Option<String>,
    acr_values: Option<Vec<String>>,
}


impl AuthRequest {
    pub fn pkce(&self) -> PKCE {
        self.pkce.clone()
    }

    pub fn is_openid(&self) -> bool {
        for sc in self.scope.iter() {
            if sc == &ScopeName::OpenId {
                return true
            }
        }
        false
    }
    pub fn scope(&self) -> HashSet<String> {
        self.scope.iter().map(|sc| sc.encode()).collect()
    }
}

fn deserialize_scope<'de, D>(deserializer: D) -> Result<Vec<ScopeName>, D::Error>
where
    D: Deserializer<'de>,{
    struct VecScope;

    impl<'de> de::Visitor<'de> for VecScope {
        type Value = Vec<ScopeName>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a string containing sequence of scopes")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {

            let mut res = vec![];
            for sc in v.split_terminator(",") {
                let scope = ScopeName::decode(&sc.to_string());
                res.push(scope);
            }

            Ok(res)
        }
    }
    deserializer.deserialize_any(VecScope)
}