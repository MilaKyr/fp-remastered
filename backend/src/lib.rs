extern crate core;

mod crypto;
mod data_models;
mod database;
mod errors;
mod jwt;
mod routes;
mod state;
mod smtp;
mod utils;
mod configuration;

use std::net::TcpListener;
pub use state::AppState;
pub use database::Database;
pub use configuration::{get_configuration, Settings};

use crate::routes::sso::auth::{authorize_client, authorize_client_get};
use crate::routes::token::get_token;
use crate::routes::user_info::user_info;
use crate::routes::*;
use actix_cors::Cors;
use actix_identity::IdentityMiddleware;
use actix_session::{storage::RedisSessionStore, SessionMiddleware};
use actix_web::{cookie::Key, error, web, web::scope, App, HttpResponse, HttpServer, http::header};
use std::time::Duration;
use actix_web::dev::Server;
use actix_web_helmet::{Helmet, HelmetMiddleware, XFrameOptions, ReferrerPolicy, ContentSecurityPolicy};
use helmet_core::Header;
use crate::errors::StateError;
use utoipa::OpenApi;
use utoipa_swagger_ui::{Config, SwaggerUi};
use utoipauto::utoipauto;


/**
Cache control header for response headers
*/
struct CacheControlHeader;

impl Into<Header> for CacheControlHeader {
    fn into(self) -> Header {
        ("Cache-Control", "no-cache, no-store".to_owned())
    }
}

/**
Pargma header for response headers
*/
struct PragmaHeader;

impl Into<Header> for PragmaHeader {
    fn into(self) -> Header {
        ("Pragma", "no-cache".to_owned())
    }
}


/**
Add routes to the service
*/
fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        scope("/.well-known")
            .wrap(
                Cors::default()
                    .allowed_methods(["GET"])
                    .allow_any_origin()
            )
            .service(jwks)
            .service(get_oidc_config)
            .service(get_oauth_config),
    )
        .service(
            scope("/oauth")
                .wrap(HelmetMiddleware::try_from(Helmet::new()
                    .add(ReferrerPolicy::NoReferrer)
                    .add(CacheControlHeader)
                    .add(PragmaHeader)
                    .add(XFrameOptions::deny())
                    .add(ContentSecurityPolicy::new().default_src(vec!["'self'"])
                        .base_uri(vec!["'self'"])
                        .font_src(vec!["'self'", "https:", "data:"])
                        .form_action(vec!["'self'"])
                        .frame_ancestors(vec!["'self'"])
                        .img_src(vec!["'self'", "data:"])
                        .object_src(vec!["'none'"])
                        .script_src(vec!["'self'"])
                        .script_src_attr(vec!["'none'"])
                        .style_src(vec!["'self'", "https:", "'unsafe-inline'"])
                        .upgrade_insecure_requests()))
                    .expect("invalid headers"))
                .wrap(
                    Cors::default()
                        .allowed_methods(["GET", "POST"])
                        .allowed_header(header::AUTHORIZATION)
                        .expose_headers([header::X_FRAME_OPTIONS,
                            header::PRAGMA, header::CACHE_CONTROL, header::CONTENT_SECURITY_POLICY])
                        .allow_any_origin()
                )
                .service(authorize_client)
                .service(authorize_client_get)
                .service(get_token)
                .service(revoke_token)
                .service(introspect)
                .service(redirect)
                .service(redirect_canceled)
                .service(redirect_to_rp)
                .service(user_info)
        )
        .service(
            scope("/api")
                .service(
                    scope("/consents")
                        .service(get_consents_for)
                        .service(delete_all_consents_for),
                )
                .service(
                    scope("/consent")
                        .service(create_consent)
                        .service(get_consent)
                        .service(revoke_consent)
                        .service(change_expiration)
                        .service(update_shared_claims)
                        .service(get_shared_claims)
                )
                .service(login)
                .service(register)
                .service(logout)
                .service(
                    scope("/config")
                        .service(profile_categories)
                        .service(available_scopes),
                )
                .service(
                    scope("/user")
                        .service(who_am_i)
                        .service(update_credentials)
                        .service(partial_update_user)
                        .service(delete_user)
                        .service(data_request)
                        .service(get_login_history)
                        .service(set_login_history)
                        .service(
                            scope("/otp")
                                .service(generate_otp)
                                .service(verify_opt)
                                .service(disable_otp)
                                .service(validate_otp)
                                .service(enabled_otp)
                                .service(validate_security_code),
                        ),
                )
                .service(
                    scope("/profile")
                        .service(profile_detail)
                        .service(update_profile)
                        .service(delete_profile)
                        .service(create_profile),
                )
                .service(
                    scope("/profiles")
                        .service(delete_profiles)
                        .service(profiles_for),
                )
                .service(
                    scope("/client")
                        .service(check_client_scopes)
                        .service(get_client_basic),
                )
                .service(
                    scope("/business")
                        .service(delete_client)
                        .service(whoami_client)
                        .service(preregister_client)
                        .service(create_client)
                        .service(client_login)
                        .service(client_login_code)
                        .service(scopes)
                        .service(create_scopes)
                        .service(redirects)
                        .service(get_email)
                        .service(update_email)
                        .service(update_auth)
                        .service(upload_files)
                        .service(get_auth_info)
                        .route("/files/domain", web::get().to(get_domain_file))
                        .route("/files/features", web::get().to(get_features_file))
                )

        )
        .service(healthcheck);
}


/**
Configures the server
*/
pub fn run(
           redis_store: RedisSessionStore,
           secret_key: Key,
           keep_alive_sec: u64,
           address: TcpListener,
           state: AppState,
) -> Result<Server, StateError> {
    // Swagger documents
    #[utoipauto]
    #[derive(OpenApi)]
    #[openapi(
        tags(
            (name = "oidc", description = "OIDC management endpoints.")
        )
    )]

    pub struct ApiDoc;

    Ok(HttpServer::new(move || {
        let json_config = web::JsonConfig::default()
            .limit(6_000_000)
            .error_handler(|err, _req| {
                // create custom error response
                error::InternalError::from_response(err, HttpResponse::Conflict().finish()).into()
            });

        App::new()
            .app_data(web::Data::new(state.clone()))
            .app_data(web::PayloadConfig::new(1000000 * 250))
            .app_data(json_config)
            .configure(init)
            .wrap(IdentityMiddleware::default())
            .wrap(SessionMiddleware::new(
                redis_store.clone(),
                secret_key.clone(),
            ))
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", ApiDoc::openapi())
                    .config(Config::from("/api-docs/openapi.json").use_base_layout().try_it_out_enabled(false).supported_submit_methods([""])),
            )
            .wrap(
                Cors::default()
                    .allowed_methods(vec!["GET", "POST", "OPTIONS", "PATCH", "PUT", "DELETE"])
                    .allow_any_header()
                    .allowed_origin("http://127.0.0.1:3000")
                    .allowed_origin("http://127.0.0.1:8000")
                    .supports_credentials()
                    .expose_headers([header::CONTENT_DISPOSITION]),
            )
    })
        .keep_alive(Duration::from_secs(keep_alive_sec))
        .listen(address)?
        .run())
}