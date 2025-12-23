
use actix_web::{web, HttpResponse};
use actix_web::web::Json;
use crate::data_models::TokenRequest;
use crate::state::AppState;


// pub async fn get_profile(payload: Json<TokenRequest>, data: web::Data<AppState>) -> Result<TokenResponse, StateError> {
//     let client = Client::try_from(&*payload).map_err(|err| StateError::Request(Auth(err)))?;
//     data.validate_client(&client).await?;
//     let pkce = data.get_pkce(&client).await?;
//     if !pkce.verify(payload.code_verifier()) {
//         return Err(StateError::Request(Token(AccessTokenError::InvalidClient)));
//     }
//     let consent_id = data.validate_auth_code(&client, &payload.code()).await?;
//     data.validate_redirect_url_with_auth(&client, &payload.redirect_uri()).await?;
//     let (access, refresh) = data.create_tokens(consent_id, &client.id()).await?;
//     let mut oidc_token = None;
//     if data.has_open_id(&client).await? {
//         let user_id = data.get_user_id_from_consent(consent_id).await?;
//         oidc_token = AppState::create_oidc_token(&user_id, &client.id()).ok();
//     }
//     let scopes = data.get_available_scopes(consent_id).await?;
//     let token_response = TokenResponse::new(access, refresh, scopes, oidc_token);
//     data.delete_after_token(&client, &payload.code()).await?;
//     Ok(token_response)
//
// }

pub async fn user_info(_payload: Json<TokenRequest>, _data: web::Data<AppState>) -> HttpResponse {
    // match get_profile(payload, data).await {
    //     Ok(response) => (HttpResponse::Ok()
    //         .append_header(CacheControl(vec![CacheDirective::NoStore]))
    //         .append_header((PRAGMA, "no_store"))
    //         .json(response)),
    //     Err(err) => {
    //         println!("{err:?}");
    //         HttpResponse::InternalServerError().finish()
    //     }
    // }
    HttpResponse::InternalServerError().finish()
}