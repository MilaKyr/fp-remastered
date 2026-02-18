use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::routes::{LoginCredentials, RegistrationCredentials};
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json};
use actix_web::{get, post, HttpMessage, HttpRequest, HttpResponse, Responder};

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
pub async fn login(
    payload: Json<LoginCredentials>,
    state: Data<AppState>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let user_agent = req
        .headers()
        .get("User-Agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("Unknown");
    let logged_user = state
        .login_user(&payload.into_inner(), user_agent.to_string())
        .await?;
    Identity::login(&req.extensions(), logged_user.id.to_string())
        .map_err(|_| ApiError::InternalError)?;
    Ok(HttpResponse::Ok().json(logged_user))
}

#[get("/whoami")]
pub async fn who_am_i(
    user: Option<Identity>,
    state: Data<AppState>,
) -> Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let me = state
        .get_user(&user_id)
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    Ok(Json(me))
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
pub async fn register(
    payload: Json<RegistrationCredentials>,
    state: Data<AppState>,
) -> Result<impl Responder, ApiError> {
    let _ = state.register(payload.into_inner()).await?;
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
pub async fn logout(user: Option<Identity>) -> impl Responder {
    if let Some(user) = user {
        user.logout();
    }
    HttpResponse::Ok().finish()
}
