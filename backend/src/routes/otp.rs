use crate::data_models::{OtpVerification};
use crate::errors::ApiError;
use crate::routes::utils::verify_user;
use crate::state::AppState;
use actix_identity::Identity;
use actix_web::web::{Data, Json};
use actix_web::{get, post, Responder};

/**
Check if 2FA is enabled
*/
#[get("/enabled")]
pub async fn enabled_otp(
    state: Data<AppState>,
    user: Option<Identity>,
) -> Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let enabled = state.enabled_otp(&user_id).await?;
    Ok(Json(enabled))
}

/**
Generate OTP secret 
*/
#[get("/generate")]
pub async fn generate_otp(
    state: Data<AppState>,
    user: Option<Identity>,
) -> Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let otp = state.generate_otp(&user_id).await?;
    Ok(Json(otp))
}

/**
Verify OTP code at set-up
*/
#[post("/verify")]
pub async fn verify_opt(
    state: Data<AppState>,
    user: Option<Identity>,
    payload: Json<OtpVerification>,
) -> Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    let codes = state.verify_otp(&user_id, payload.into_inner()).await?;
    Ok(Json(codes))
}

/**
Validate OTP code
*/
#[post("/validate")]
pub async fn validate_otp(
    state: Data<AppState>,
    user: Option<Identity>,
    payload: Json<OtpVerification>,
) -> Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state.validate_otp(&user_id, payload.into_inner()).await?;
    Ok(Json("success"))
}

/**
Use recovery code instead of OTP
*/
#[post("/forgot")]
pub async fn validate_security_code(
    state: Data<AppState>,
    user: Option<Identity>,
    payload: Json<OtpVerification>,
) -> Result<impl Responder, ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state
        .validate_security_code(&user_id, payload.into_inner())
        .await?;
    Ok(Json("success"))
}

/**
Disable OTP
*/
#[get("/disable")]
pub async fn disable_otp(state: Data<AppState>, user: Option<Identity>) -> Result<(), ApiError> {
    let user_id = verify_user(&user, &state).await?;
    state.disable_otp(&user_id).await?;
    Ok(())
}
