use actix_web::{post, Responder};
use actix_web::web::{Json, Data};
use crate::state::AppState;
use crate::data_models::{AuthRequest, AuthResponse};
use crate::errors::ApiError;
use crate::data_models::traits::ScopeRequest;


#[utoipa::path(
    post,
    path = "authorise/",
    tag="Single Sign-On",
    context_path = "api/sso/",
    request_body=AuthRequest,
    responses(
        (status = 200, description = "Authorizes the client", body=AuthResponse)
    )
)]
#[post("/authorise")]
pub async fn authorize_client(payload: Json<AuthRequest>, data: Data<AppState>) -> Result<impl Responder, ApiError> {
    data.validate_client(&payload.client).await?;
    data.save_auth_request(&payload.client, payload.pkce(), payload.nonce.clone(), payload.is_openid()).await?;
    let scopes = data.match_requested_with_registered(&payload.client, payload.scope()).await?;
    let rp_public_key = data.get_client_key(&payload.client).await?;
    Ok(Json(AuthResponse::new(payload.client.id().clone(), rp_public_key, scopes) ))
}



