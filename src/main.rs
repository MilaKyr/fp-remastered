mod errors;
mod routes;
mod database;
mod state;
mod data_models;
mod entity;
mod crypto;

use utoipauto::utoipauto;
use std::time::Duration;
use crate::routes::*;
use actix_web::{cookie::Key,  web, web::scope, App, HttpServer};
use sea_orm::{ConnectOptions, Database};
use crate::state::AppState;
use actix_session::{SessionMiddleware, storage::CookieSessionStore};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use crate::routes::sso::auth::authorize_client;
use crate::routes::token::get_token;
use crate::routes::user_info::user_info;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    #[utoipauto]
    #[derive(OpenApi)]
    #[openapi(
        tags(
            (name = "oidc", description = "OIDC management endpoints.")
        )
    )]

    pub struct ApiDoc;
    let openapi = ApiDoc::openapi();

    let mut opt = ConnectOptions::new("postgres://postgres:password@127.0.0.1:5432/postgres");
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
    db.get_schema_registry("noone::entity::*").sync(&db).await.expect("Failed to generate schema");

    let client = redis::Client::open("redis://127.0.0.1:6379/").expect("Failed to connect to Redis");
    let state = AppState::new(db, client);

    // state.generate_and_save_jwks().await.expect("Failed to save jwks");
    println!("Listening on http://127.0.0.1:{}", 3000);
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            .wrap(SessionMiddleware::new(CookieSessionStore::default(), secret_key.clone()))
            .service(scope("/api")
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
                    scope("/consent")
                        .service(create_consent)
                        .service(get_consent)
                        .service(revoke_consent)
                        .service(change_expiration)
                        .service(partial_edit_shared_claims)
                        .service(edit_shared_claims)
                )
                .service(login)
                .service(register)
                .service(logout)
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
                        .service(profiles_for)
                        .service(update_profile)
                        .service(partial_update_profile)
                        .service(delete_profile)
                        .service(create_profile)
                )
                .service(
                    scope("/access")
                        .service(access_history_for_profile)
                        .service(access_history_for_user)
                )

                )

            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", openapi.clone()),
            )
    })
        .keep_alive(Duration::from_secs(75))
        .bind(("127.0.0.1", 3000))?
        .run()
        .await
}



