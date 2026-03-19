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


#[derive(Debug, MultipartForm)]
pub struct UploadForm {
    #[multipart(limit = "25MB")]
    pub file: TempFile,
    pub name: Text<String>,
}

#[get("/scopes")]
pub async fn scopes(
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let scopes = state.registered_scopes(&client_id).await?;
    Ok(Json(scopes))
}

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

#[get("/redirects")]
pub async fn redirects(
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let redirects = state.registered_urls(&client_id).await?;
    Ok(Json(redirects))
}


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

#[get("/settings/auth")]
pub async fn get_auth_info(
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let info = state.get_client_auth_info(&client_id).await?;
    Ok(Json(info))
}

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

#[get("/contact")]
pub async fn get_email(
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let email = state.get_client_email(&client_id).await?;
    Ok(Json(email))
}

#[post("/files")]
pub async fn upload_files(
    MultipartForm(form): MultipartForm<UploadForm>,
    client: Option<Identity>,
    state: Data<AppState>
) -> Result<impl Responder, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    state.save_files(&client_id, form).await.map_err(|err| {println!("{err:?}"); err })?;
    Ok(Json("success"))
}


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

pub async fn get_domain_file(client: Option<Identity>,
                             state: Data<AppState>) -> Result<Option<NamedFile>, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let current_dir = state.get_directory(&client_id)?;
    Ok(get_file(current_dir.join("domain")))
}

pub async fn get_features_file(client: Option<Identity>,
                               state: Data<AppState>) -> Result<Option<NamedFile>, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let current_dir = state.get_directory(&client_id)?;
    Ok(get_file(current_dir.join("features")))
}


