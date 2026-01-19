use actix_session::Session;
use actix_web::{get, post, HttpResponse, Responder};
use actix_web::cookie::{Cookie, SameSite};
use actix_web::web::{Data, Json};
use time::Duration;
use crate::errors::{ApiError, StateError};
use crate::jwt::generate_user_jwt;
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
pub async fn login(payload: Json<LoginCredentials>, state: Data<AppState>,) -> Result<HttpResponse, ApiError> {
    let (user_id, key) = state.login_user(&payload.into_inner()).await?;
    let jwt = generate_user_jwt(user_id).map_err(|err|  <StateError as Into<ApiError>>::into(StateError::JwtError(err)))?;
    let cookie = Cookie::build("token", jwt)
        .path("/")
        .max_age(Duration::days(1))
        .http_only(true)
        .secure(true)
        .same_site(SameSite::None)
        .finish();
    Ok(
        HttpResponse::Ok()
            .cookie(cookie)
            .json(key)
    )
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
