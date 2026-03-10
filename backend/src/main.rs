mod crypto;
mod data_models;
mod database;
mod errors;
mod jwt;
mod routes;
mod state;
mod smtp;
mod utils;




use crate::routes::sso::auth::{authorize_client, authorize_client_get};
use crate::routes::token::get_token;
use crate::routes::user_info::user_info;
use crate::routes::*;
use crate::state::AppState;
use actix_cors::Cors;
use actix_identity::IdentityMiddleware;
use actix_session::{storage::RedisSessionStore, SessionMiddleware};
use actix_web::{cookie::Key, error, web, web::scope, App, HttpResponse, HttpServer, http::header};
use dotenv::dotenv;
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectOptions, Database};
use std::env;
use std::time::Duration;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use utoipauto::utoipauto;
use actix_web_helmet::{Helmet, HelmetMiddleware, XFrameOptions, ReferrerPolicy, ContentSecurityPolicy};
use helmet_core::Header;

struct CacheControlHeader;

impl Into<Header> for CacheControlHeader {
    fn into(self) -> Header {
        ("Cache-Control", "no-cache, no-store".to_owned())
    }
}

struct PragmaHeader;

impl Into<Header> for PragmaHeader {
    fn into(self) -> Header {
        ("Pragma", "no-cache".to_owned())
    }
}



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

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    #[utoipauto]
    #[derive(OpenApi)]
    #[openapi(
        tags(
            (name = "oidc", description = "OIDC management endpoints.")
        )
    )]

    pub struct ApiDoc;
    let openapi = ApiDoc::openapi();
    let seaorm_connection_path = format!(
        "{}://{}:{}@{}:{}/{}",
        env::var("DB_NAME").expect("Failed to find DB_NAME in .env"),
        env::var("DB_USER").expect("Failed to find DB user in .env"),
        env::var("DB_PASSWORD").expect("Failed to find DB_PASSWORD in .env"),
        env::var("DB_HOST").expect("Failed to find DB_HOST in .env"),
        env::var("DB_PORT").expect("Failed to find DB_PORT in .env"),
        env::var("DB_DATABASE_NAME").expect("Failed to find DB_DATABASE_NAME in .env"),
    );
    let mut opt = ConnectOptions::new(seaorm_connection_path);
    opt.max_connections(100)
        .min_connections(5)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8))
        .sqlx_logging(true) // disable SQLx logging
        .sqlx_logging_level(log::LevelFilter::Info); // set default Postgres schema

    let secret_key = Key::generate();

    let db = Database::connect(opt)
        .await
        .expect("Failed to login to Postgres");
    db.get_schema_registry("entity::*")
        .sync(&db)
        .await
        .expect("Failed to generate schema");

    let redis_connection_path = format!(
        "redis://{}:{}",
        env::var("REDIS_HOST").expect("Failed to find REDIS_HOST in .env"),
        env::var("REDIS_PORT").expect("Failed to find REDIS_PORT in .env")
    );
    let client =
        redis::Client::open(redis_connection_path.clone()).expect("Failed to connect to Redis");

    let state = AppState::new(db.clone(), client);
    state.generate_and_save_jwks().await.expect("Failed to save jwks");
    let api_host = env::var("API_HOST").expect("Failed to find API_HOST in .env");
    let api_port = env::var("API_PORT")
        .expect("Failed to find API_PORT in .env")
        .parse::<u16>()
        .expect("API_PORT should be u16");
    let keep_alive_sec = env::var("KEEP_ALIVE_SEC")
        .expect("Failed to find KEEP_ALIVE_SEC in .env")
        .parse::<u64>()
        .expect("KEEP_ALIVE_SEC should be u64");

    Migrator::up(&db, None)
        .await
        .expect("Failed to run migration");

    let redis_store = RedisSessionStore::new(&redis_connection_path)
        .await
        .unwrap();
    let shadow_state = state.clone();
    actix_rt::spawn(async move {
        let mut interval = actix_rt::time::interval(Duration::from_secs(2 * 86400));

        loop {
            interval.tick().await;
            shadow_state
                .generate_and_save_jwks()
                .await
                .expect("Failed to generate and save jwks");
        }
    });


    HttpServer::new(move || {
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
                SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", openapi.clone()),
            )
            .wrap(
                Cors::default()
                    .allowed_methods(vec!["GET", "POST", "OPTIONS", "PATCH", "PUT", "DELETE"])
                    .allow_any_header()
                    .allowed_origin("https://noone.click")
                    .supports_credentials()
                    .expose_headers([header::CONTENT_DISPOSITION]),
            )
    })
    .keep_alive(Duration::from_secs(keep_alive_sec))
    .bind((api_host, api_port))?
    .run()
    .await
}
