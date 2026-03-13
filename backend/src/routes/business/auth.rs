use actix_identity::Identity;
use actix_web::{delete, get, post, HttpMessage, HttpRequest, Responder};
use actix_web::web::{Data, Json};
use crate::data_models::business::{ClientEmail, ClientLogin, NewClient};
use crate::errors::ApiError;
use crate::routes::utils::verify_client;
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "login/",
    tag="Authentication",
    context_path = "api/",
    request_body = ClientEmail,
    responses(
        (status = 200, description = "Logged in user", body = String)
    )
)]
#[post("/login")]
pub async fn client_login(
    payload: Json<ClientEmail>,
    state: Data<AppState>,
) -> Result<impl Responder, ApiError> {
    state.check_client_email(payload.into_inner()).await?;
    Ok(Json("success"))
}

#[utoipa::path(
    post,
    path = "login/",
    tag="Authentication",
    context_path = "api/",
    request_body = ClientEmail,
    responses(
        (status = 200, description = "Logged in user", body = String)
    )
)]
#[post("/login/code")]
pub async fn client_login_code(
    payload: Json<ClientLogin>,
    state: Data<AppState>,
    req: HttpRequest
) -> Result<impl Responder, ApiError> {
    let client_id = state.login_client(payload.into_inner()).await?;
    Identity::login(&req.extensions(), client_id.to_string())
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json("success"))
}


#[utoipa::path(
    post,
    path = "login/",
    tag="Authentication",
    context_path = "api/",
    request_body = ClientEmail,
    responses(
        (status = 200, description = "Logged in user", body = String)
    )
)]
#[get("/")]
pub async fn whoami_client(
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    println!("here! {}", client.is_some());
    let client_id = verify_client(&client, &state).await?;
    let my_info = state.about_client(&client_id).await?;
    Ok(Json(my_info))
}

#[utoipa::path(
    post,
    path = "login/",
    tag="Authentication",
    context_path = "api/",
    request_body = ClientEmail,
    responses(
        (status = 200, description = "Logged in user", body = String)
    )
)]
#[delete("/")]
pub async fn delete_client(
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<(), ApiError> {
    let client_id = verify_client(&client, &state).await?;
    state.delete_client(&client_id).await?;
    if let Some(client) = client {
        client.logout();
    }
    Ok(())
}

#[utoipa::path(
    post,
    path = "login/",
    tag="Authentication",
    context_path = "api/",
    request_body = ClientEmail,
    responses(
        (status = 200, description = "Logged in user", body = String)
    )
)]
#[post("/register")]
pub async fn preregister_client(
    payload: Json<NewClient>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    state.preregister_client(payload.into_inner()).await?;
    Ok(Json("success"))
}

#[utoipa::path(
    post,
    path = "login/",
    tag="Authentication",
    context_path = "api/",
    request_body = ClientEmail,
    responses(
        (status = 200, description = "Logged in user", body = String)
    )
)]
#[post("/register/complete")]
pub async fn create_client(
    payload: Json<ClientLogin>,
    state: Data<AppState>,
    req: HttpRequest,
) -> Result<impl Responder, ApiError> {
    let client_id = state.register_client(payload.into_inner()).await?;
    Identity::login(&req.extensions(), client_id.to_string())
        .map_err(|_| ApiError::InternalError)?;
    Ok(Json("success"))
}
