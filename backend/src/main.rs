use dotenv::dotenv;
use noone::AppState;
use noone::run;
use actix_session::{storage::RedisSessionStore};
use actix_web::{cookie::Key};
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectOptions, Database};
use std::env;
use std::net::TcpListener;
use std::time::Duration;
use redis::Client;


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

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
    let client = Client::open(redis_connection_path.clone()).expect("Failed to connect to Redis");


    let state = AppState::new(db.clone(), client, true);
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
    let address = format!("{api_host}:{api_port}");
    let tcp = TcpListener::bind(address).expect("Failed to bind address");
    let server = run(redis_store, secret_key, keep_alive_sec, tcp, state)
        .expect("Failed to start server");
    server.await
}
