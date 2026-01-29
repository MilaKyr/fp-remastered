mod errors;
mod routes;
mod database;
mod state;
mod data_models;
mod crypto;
mod jwt;

use utoipauto::utoipauto;
use std::time::Duration;
use crate::routes::*;
use actix_web::{cookie::Key, error, web, web::scope, App, HttpResponse, HttpServer};
use sea_orm::{ConnectOptions, Database};
use crate::state::AppState;
use actix_session::{SessionMiddleware, storage::CookieSessionStore};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use crate::routes::sso::auth::authorize_client;
use crate::routes::token::get_token;
use crate::routes::user_info::user_info;
use dotenv::dotenv;
use std::env;
use actix_cors::Cors;
use migration::{Migrator, MigratorTrait};

fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        scope("/api")
            .service(
                scope("/sso")
                    .service(authorize_client)
                    .service(get_token)
                    .service(user_info)
                    .service(revoke_token)
                    .service(introspect)
            )
            .service(
                scope("/.well-known")
                    .route("/jwks", web::get().to(jwks))
                    .route("/openid-configuration", web::get().to(get_oidc_config))
            )
            .service(
                scope("/consents")
                    .service(get_consents_for)
                    .service(delete_all_consents_for)
            )
            .service(
                scope("/consent")
                    .service(create_consent)
                    .service(get_consent)
                    .service(revoke_consent)
                    .service(change_expiration)
                    .service(partial_edit_shared_claims)
                    .service(update_shared_claims)
                    .service(delete_shared_claims)
            )
            .service(login)
            .service(register)
            .service(logout)
            .service(dashboard)
            .service(
                scope("/config")
                    .service(profile_categories)
                    .service(available_scopes)
            )
            .service(
                scope("/user")
                    .service(user_detail)
                    .service(update_user)
                    .service(partial_update_user)
                    .service(delete_user)
            )
            .service(
                scope("/profile")
                    .service(profile_detail)
                    .service(update_profile)
                    .service(delete_profile)
                    .service(create_profile)
            )
            .service(who_am_i)
            .service(
                scope("/profiles")
                    .service(delete_profiles)
                    .service(profiles_for)
            )
            .service(
                scope("/access")
                    .service(access_history_for_profile)
                    .service(access_history_for_user)
            )
    );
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
    let jwt_path = env::var("JWT_FOLDER_NAME")
        .expect("Failed to find JWT_FOLDER_NAME in .env");
    let seaorm_connection_path = format!("{}://{}:{}@{}:{}/{}", env::var("DB_NAME")
        .expect("Failed to find DB_NAME in .env"),
                                         env::var("DB_USER").expect("Failed to find DB user in .env"),
                                         env::var("DB_PASSWORD").expect("Failed to find DB_PASSWORD in .env"),
                                         env::var("DB_HOST").expect("Failed to find DB_HOST in .env"),
                                         env::var("DB_PORT").expect("Failed to find DB_PORT in .env"),
                                         env::var("DB_DATABASE_NAME")
                                             .expect("Failed to find DB_DATABASE_NAME in .env"),
        );
   println!("seaorm_connection_path {seaorm_connection_path:?}");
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

    let db = Database::connect(opt).await.expect("Failed to login to Postgres");
    db.get_schema_registry("entity::*").sync(&db).await.expect("Failed to generate schema");


    let redis_connection_path = format!("redis://{}:{}", env::var("REDIS_HOST")
        .expect("Failed to find REDIS_HOST in .env"),
                                         env::var("REDIS_PORT")
                                             .expect("Failed to find REDIS_PORT in .env")
    );
    let client = redis::Client::open(redis_connection_path).expect("Failed to connect to Redis");

    let state = AppState::new(db.clone(), client, jwt_path);
    // state.generate_and_save_jwks().await.expect("Failed to save jwks");
    let api_host = env::var("API_HOST").expect("Failed to find API_HOST in .env");
    let api_port = env::var("API_PORT").expect("Failed to find API_PORT in .env")
        .parse::<u16>().expect("API_PORT should be u16");
    let keep_alive_sec = env::var("KEEP_ALIVE_SEC")
        .expect("Failed to find KEEP_ALIVE_SEC in .env")
        .parse::<u64>().expect("KEEP_ALIVE_SEC should be u64");



    println!("Listening on http://{}:{}", api_host, api_port);
    Migrator::up(&db, None).await.expect("Failed to run migration");

    HttpServer::new(move || {
        let json_config = web::JsonConfig::default()
            .limit(6_000_000)
            .error_handler(|err, _req| {
                // create custom error response
                error::InternalError::from_response(err, HttpResponse::Conflict().finish())
                    .into()
            });

        App::new()
            .app_data(web::Data::new(state.clone()))
            .app_data(web::PayloadConfig::new(1000000 * 250))
            .app_data(json_config)
            .configure(init)
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", openapi.clone()),
            )
            .wrap(Cors::default()
                .allow_any_method()
                .allow_any_header()
                .allow_any_origin()
                .supports_credentials())
            .wrap(SessionMiddleware::new(CookieSessionStore::default(), secret_key.clone()))

    })
        .keep_alive(Duration::from_secs(keep_alive_sec))
        .bind((api_host, api_port))?
        .run()
        .await
}



