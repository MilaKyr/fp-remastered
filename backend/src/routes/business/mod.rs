pub mod auth;

use std::{fs};
use std::path::PathBuf;
use actix_identity::Identity;
use actix_web::{get, patch, post, Responder};
use actix_web::web::{Data, Json};
use actix_files::{NamedFile};
pub use auth::*;
use crate::data_models::business::{AuthSettings, UpdateEmail};
use crate::data_models::RequestedScope;
use crate::errors::{ApiError};
use crate::routes::utils::verify_client;
use crate::state::AppState;
use actix_multipart::form::{tempfile::TempFile, MultipartForm, text::Text};

/**
Document upload form
*/
#[derive(Debug, MultipartForm)]
pub struct UploadForm {
    #[multipart(limit = "25MB")]
    pub file: TempFile,
    pub name: Text<String>,
}

/**
Verifies the client and returns the registered scope
*/
#[get("/scopes")]
pub async fn scopes(
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let scopes = state.registered_scopes(&client_id).await?;
    Ok(Json(scopes))
}

/**
Updates scope
*/
#[post("/scopes")]
pub async fn create_scopes(
    payload: Json<Vec<RequestedScope>>,
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let status = state.register_scopes(&client_id, payload.into_inner()).await?;
    Ok(Json(status))
}

/**
Verifies the client and returns redirect URIs
*/
#[get("/redirects")]
pub async fn redirects(
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let redirects = state.registered_urls(&client_id).await?;
    Ok(Json(redirects))
}

/**
Updates authentication settings after successful RP verification
*/
#[patch("/settings/auth")]
pub async fn update_auth(
    payload: Json<AuthSettings>,
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    state.update_client_auth(&client_id, payload.into_inner()).await?;
    Ok(Json("success"))
}

/**
Gets authentication settings after successful RP verification
*/
#[get("/settings/auth")]
pub async fn get_auth_info(
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let info = state.get_client_auth_info(&client_id).await?;
    Ok(Json(info))
}

/**
Updates contact email after successful RP verification
*/
#[patch("/contact")]
pub async fn update_email(
    payload: Json<UpdateEmail>,
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    state.update_contact_email(&client_id, payload.into_inner()).await?;
    Ok(Json("success"))
}

/**
Gets contact email after successful RP verification
*/
#[get("/contact")]
pub async fn get_email(
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let email = state.get_client_email(&client_id).await?;
    Ok(Json(email))
}

/**
Uploads files
*/
#[post("/files")]
pub async fn upload_files(
    MultipartForm(form): MultipartForm<UploadForm>,
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    state.save_files(&client_id, form).await?;
    Ok(Json("success"))
}

/**
Gets file's directory
*/
fn get_file(current_dir: PathBuf) -> Option<NamedFile> {
    if let Some(exists) =  fs::exists(current_dir.as_path()).ok() {
        if !exists {
            return None;
        }
        if let Some(mut directory) =  fs::read_dir(current_dir).ok() {
            if let Some(file) = directory.next() {
                if let Ok(e) = file {
                    return NamedFile::open(e.path()).ok();
                }
            }
        }
    }
    None
}

/**
Gets domain ownership files
*/
pub async fn get_domain_file(client: Option<Identity>,
                       state: Data<AppState>) -> Result<Option<NamedFile>, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let current_dir = state.get_directory(&client_id)?;
    Ok(get_file(current_dir.join("domain")))
}

/**
Gets features description files
*/
pub async fn get_features_file(client: Option<Identity>,
                             state: Data<AppState>) -> Result<Option<NamedFile>, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let current_dir = state.get_directory(&client_id)?;
    Ok(get_file(current_dir.join("features")))
}


