use std::env;
use std::net::TcpListener;
use sea_orm::{DatabaseBackend, DatabaseConnection, MockDatabase};
use actix_session::storage::RedisSessionStore;
use actix_web::cookie::Key;
use dotenv::dotenv;
use redis::Client;
use noone::{AppState, Settings};

struct AppTest {
    pub address: String,
}


#[actix_web::test]
async fn health_jwks_works() {
    let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/jwks", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");

    assert!(response.status().is_success());
}

#[actix_web::test]
async fn health_openid_config_works() {
    let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/openid-configuration", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");

    assert!(response.status().is_success());
}


#[actix_web::test]
async fn health_oauth_config_works() {
    let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/oauth-authorization-server", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");

    assert!(response.status().is_success());
}

async fn spawn_app(db: DatabaseConnection) -> AppTest {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
    dotenv().ok();
    let secret_key = Key::generate();
    let redis_connection_path = format!(
        "redis://{}:{}",
        env::var("REDIS_HOST").expect("Failed to find REDIS_HOST in .env"),
        env::var("REDIS_PORT").expect("Failed to find REDIS_PORT in .env")
    );
    let client = Client::open(redis_connection_path.clone()).expect("Failed to connect to Redis");
    let config = Settings::test();
    let state = AppState::new(db.clone(), config, client, false);
    state.generate_and_save_jwks().await.expect("Failed to save jwks");
    let redis_store = RedisSessionStore::new(&redis_connection_path)
        .await
        .unwrap();
    let port = listener.local_addr().unwrap().port();
    let server =
        noone::run(redis_store, secret_key, 2000, listener, state).expect("Failed to bind address");
    let _ = actix_web::rt::spawn(server);
    AppTest {
        address: format!("http://127.0.0.1:{}/.well-known", port),
    }
}