use actix_web::{post, Responder};
use actix_web::web::{Json, Data};
use crate::state::AppState;
use crate::data_models::{AuthRequest, AuthResponse};
use crate::errors::ApiError;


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
    let auth_req = payload.into_inner();
    data.validate_client(&auth_req.client).await?;
    data.save_auth_request(&auth_req).await?;
    let scopes = data.match_requested_with_registered(&auth_req.client, auth_req.full_scope()).await?;
    let rp_public_key = data.get_client_key(&auth_req.client).await?;
    Ok(Json(AuthResponse::new(auth_req.client.id().clone(), rp_public_key, scopes) ))
}



