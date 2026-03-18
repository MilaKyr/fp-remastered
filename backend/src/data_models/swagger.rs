use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use crate::data_models::PKCE;
use crate::data_models::requsts::{DisplayType, PromptType, ResponseMode, ResponseType};


#[derive(Serialize, Deserialize, Debug, ToSchema, Default, PartialEq, Eq)]
pub struct AuthoriseForm {
    #[schema(example = "code", xml(name = "Response type. Only `code` available"))]
    pub response_type: ResponseType,
    pub client_id: Uuid,
    pub redirect_uri: String,
    #[schema(example = "name surname")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::unwrap_or_skip"
    )]
    pub id_scope: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::unwrap_or_skip"
    )]
    #[schema(example = "openid name surname")]
    pub scope: Option<String>,
    #[serde(flatten)]
    pub pkce: PKCE,
    pub state: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::unwrap_or_skip"
    )]
    pub nonce: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::unwrap_or_skip"
    )]
    pub max_age: Option<u64>,
    pub display: Option<DisplayType>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "::serde_with::rust::unwrap_or_skip"
    )]
    pub prompt: Option<Vec<PromptType>>,
    pub response_mode: Option<ResponseMode>,
}