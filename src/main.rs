mod errors;
mod routes;
mod database;
mod state;
mod data_models;
mod entity;
mod crypto;

use std::time::Duration;
use crate::routes::*;
use actix_web::{cookie::Key,  web, web::scope, App, HttpServer};
use sea_orm::{ConnectOptions, Database};
use crate::state::AppState;
use actix_session::{SessionMiddleware, storage::CookieSessionStore};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    #[derive(OpenApi)]
    #[openapi(
        paths(
            routes::token,
        routes::post_authorize,
            routes::consent,
        routes::jwks,
        routes::register,
        routes::login
        ),
        components(
            schemas(crate::data_models::AuthRequest),
            schemas(crate::data_models::Consent),
            schemas(crate::data_models::TokenRequest),
        schemas(crate::routes::RegistrationCredentials),
        schemas(crate::routes::LoginCredentials),
        ),
        tags(
            (name = "oidc", description = "OIDC management endpoints.")
        )
    )]

    struct ApiDoc;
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
                    scope("/sso").route("/authorize", web::post().to(post_authorize))
                        .route("/token", web::post().to(token))
                        .route("/user_info", web::post().to(user_info))
                )
                .service(scope("/.well-known").route("/jwks", web::get().to(jwks)))
                .service(consent)
                .service(login)
                .service(register)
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



