use actix_session::Session;
use actix_web::{get, post, HttpResponse, Responder};
use actix_web::web::{Data, Json};
use crate::errors::ApiError;
use crate::routes::{LoginCredentials, RegistrationCredentials};
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "login/",
    tag="Authentication",
    context_path = "api/",
    request_body = LoginCredentials,
    responses(
        (status = 200, description = "Logged in user", body = String)
    )
)]
#[post("/login")]
pub async fn login(payload: Json<LoginCredentials>, state: Data<AppState>, session: Session) -> Result<impl Responder, ApiError> {
    let (user_id, key) = state.login_user(&payload.email, payload.master_password_hash.clone()).await?;
    session.insert("user", user_id).expect("Failed to create session");
    Ok(Json(key))
}


#[utoipa::path(
    post,
    path = "register/",
    tag="Authentication",
    context_path = "api/",
    request_body = RegistrationCredentials,
    responses(
        (status = 201, description = "User registration")
    )
)]
#[post("/register")]
pub async fn register(payload: Json<RegistrationCredentials>,state: Data<AppState>, session: Session) -> Result<impl Responder, ApiError> {
    let user_id = state.register(payload.into_inner()).await?;
    session.insert("user", user_id).expect("Failed to create session");
    Ok(HttpResponse::Ok().finish())
}

#[utoipa::path(
    get,
    path = "logout/",
    tag="Authentication",
    context_path = "api/",
    params(("user_id" = Uuid, Cookie,)),
    responses(
        (status = 200, description = "Log out")
    )
)]
#[get("/logout")]
pub async fn logout(session: Session) -> Result<impl Responder, ApiError> {
    session.purge();
    Ok(HttpResponse::Ok().finish())
}
