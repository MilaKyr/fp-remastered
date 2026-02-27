pub mod auth;

use std::{fs};
use actix_identity::Identity;
use actix_web::{get, patch, post, Responder};
use actix_web::web::{Data, Json};
use actix_files::{NamedFile};
pub use auth::*;
use crate::data_models::business::{AuthSettings, UpdateEmail};
use crate::data_models::RequestedScope;
use crate::errors::{ApiError, StateError};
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


pub async fn get_domain_file(client: Option<Identity>,
                       state: Data<AppState>) -> Result<Option<NamedFile>, ApiError> {
let client_id = verify_client(&client, &state).await?;
    let current_dir = state.get_directory(&client_id)?;
    let mut domain_file = None;
    if let Some(file) =  fs::read_dir(current_dir.join("domain")).map_err(|err| StateError::IOError(err))?.next() {
        if let Ok(e) = file {
            domain_file = NamedFile::open(e.path()).ok();
        }
    }
    Ok(domain_file)
}

pub async fn get_features_file(client: Option<Identity>,
                             state: Data<AppState>) -> Result<Option<NamedFile>, ApiError> {
    let client_id = verify_client(&client, &state).await?;
    let current_dir = state.get_directory(&client_id)?;
    let mut features_file = None;
    if let Some(file) =  fs::read_dir(current_dir.join("features")).map_err(|err| StateError::IOError(err))?.next() {
        if let Ok(e) = file {
            features_file = NamedFile::open(e.path()).ok();
        }
    }
    Ok(features_file)
}


