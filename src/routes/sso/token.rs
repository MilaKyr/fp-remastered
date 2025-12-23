use actix_web::web::{Json, Data};
use crate::data_models::{TokenRequest, TokenResponse};
use crate::errors::StateError;
use crate::state::AppState;


pub async fn get_token(payload: Json<TokenRequest>, data: Data<AppState>) -> Result<TokenResponse, StateError> {
    data.validate_client(&payload.client).await?;
    data.validate_redirect_uri_from_auth(&payload.client).await?;
    data.validate_pkce(&payload.client, &payload.code_verifier()).await?;
    let response = data.get_tokens(&payload.client, &payload.code()).await?;
    data.delete_after_token(&payload.client, payload.code().to_string()).await?;
    Ok(response)
}
