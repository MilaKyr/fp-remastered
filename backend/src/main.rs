use dotenv::dotenv;
use noone::{get_configuration, AppState, Database as MainDatabase};
use noone::run;
use actix_session::{storage::RedisSessionStore};
use actix_web::{cookie::Key};
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use std::net::TcpListener;
use std::time::Duration;
use redis::Client;


/**
Sets up SQL database connection
*/
async fn setup_sql_db(db_url: String) -> std::io::Result<DatabaseConnection> {
    let mut opt = ConnectOptions::new(db_url);
    opt.max_connections(100)
        .min_connections(5)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8))
        .sqlx_logging(false);
    let db = Database::connect(opt)
        .await
        .expect("Failed to login to Postgres");
    db.get_schema_registry("entity::*")
        .sync(&db)
        .await
        .expect("Failed to generate schema");
    Migrator::up(&db, None)
        .await
        .expect("Failed to run migration");
    Ok(db)
}


#[actix_web::main]
#[cfg(not(tarpaulin_include))]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let configuration = get_configuration().expect("Failed to read configuration");
    let db = setup_sql_db(configuration.sql_database.db_url()).await?;
    let redis_connection_path = configuration.redis.db_url();
    let client = Client::open(redis_connection_path.clone()).expect("Failed to connect to Redis");
    let db = MainDatabase::new(db.clone(), client);
    let state = AppState::new(db, configuration.clone(), true);
    state.generate_and_save_jwks().await.expect("Failed to save jwks");
    let redis_store = RedisSessionStore::new(&redis_connection_path)
        .await
        .unwrap();

    // Spawns additional threat to renew JWKS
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

    // binds adddress to the application
    let address = format!("{}:{}", configuration.application.host, configuration.application.port);
    let tcp = TcpListener::bind(address).expect("Failed to bind address");
    let server = run(redis_store,
                     Key::generate(),
                     configuration.application.keep_alive,
                     tcp,
                     state)
        .expect("Failed to start server");
    println!("Ready to accept connection!");
    server.await
}
