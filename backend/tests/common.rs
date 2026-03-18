pub mod common {
    use std::env;
    use std::net::TcpListener;
    use std::sync::Arc;
    use actix_session::storage::RedisSessionStore;
    use actix_web::cookie::Key;
    use argon2::{Argon2, PasswordHasher};
    use argon2::password_hash::rand_core::OsRng;
    use argon2::password_hash::SaltString;
    use dotenv::dotenv;
    use redis::Client;
    use reqwest_cookie_store::CookieStoreMutex;
    use sea_orm::{DatabaseConnection, IntoMockRow, MockRow};
    use serde_json::json;
    use time::macros::{date, time};
    use time::PrimitiveDateTime;
    use uuid::Uuid;
    use entity::sea_orm_active_enums::ThemeType;
    use entity::{auth, user_setting, users};
    use noone::AppState;
    use noone::Settings;

    pub struct AppTest {
        pub address: String,
    }

    #[allow(dead_code)]
    pub fn get_login_rows(auth_id: &Uuid, user_id: &Uuid) -> Vec<Vec<MockRow>> {
        let password = "password".to_string();
        let salt =  SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let output = argon2
            .hash_password(password.as_bytes(), &salt)
            .unwrap();
        let encoded = output.to_string();
        vec![
            vec![
                auth::Model {
                    id: auth_id.clone(),
                    email: "test@example.com".to_string(),
                    password: encoded.clone(),
                    key: "key".to_string(),
                    registered: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    last_authenticated: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }.into_mock_row(),
                users::Model {
                    id: user_id.clone(),
                    auth_id: auth_id.clone(),
                    photo: None,
                    username: None,
                    name: None,
                    created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()],

            vec![users::Model {
                id: user_id.clone(),
                auth_id: auth_id.clone(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row(),
            ],
            vec![auth::Model {
                id: auth_id.clone(),
                email: "test@example.com".to_string(),
                password: encoded.clone(),
                key: "key".to_string(),
                registered: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                last_authenticated: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }.into_mock_row(),
            ],
            vec![auth::Model {
                id: auth_id.clone(),
                email: "test@example.com".to_string(),
                password: encoded.clone(),
                key: "key".to_string(),
                registered: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                last_authenticated: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }.into_mock_row(),
            ],
            vec![user_setting::Model {
                id: 1,
                user_id: user_id.clone(),
                theme: ThemeType::Dark,
                otp_enabled: false,
                otp_verified: false,
                otp_secret: None,
                login_history: false,
                modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }.into_mock_row(),
            ],
            vec![user_setting::Model {
                id: 1,
                user_id: user_id.clone(),
                theme: ThemeType::Dark,
                otp_enabled: false,
                otp_verified: false,
                otp_secret: None,
                login_history: false,
                modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }.into_mock_row(),
            ]
        ]
    }

    pub fn get_cookie_store() -> Arc<CookieStoreMutex> {
        let cookie_store = {
            if let Ok(file) = std::fs::File::open("cookies.json")
                .map(std::io::BufReader::new) {
                cookie_store::serde::json::load(file).unwrap()
            }
            else {
                reqwest_cookie_store::CookieStore::new()
            }
        };
        let cookie_store = CookieStoreMutex::new(cookie_store);
        Arc::new(cookie_store)
    }

    pub async fn spawn_app(db: DatabaseConnection) -> AppTest {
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
            address: format!("http://127.0.0.1:{}", port),
        }
    }

    #[allow(dead_code)]
    pub async fn login(cookie_store: Arc<CookieStoreMutex>,
                   db: DatabaseConnection) -> AppTest {
        let password = "password".to_string();
        let app_test = spawn_app(db).await;
        let client = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
        let data = json!({
        "email": "test@example.com",
        "master_password_hash": password.clone(),
    });
        let response = client
            .post(format!("{}/api/login", app_test.address))
            .json(&data)
            .send()
            .await
            .expect("Failed to execute request.");
        assert!(response.status().is_success());
        app_test
    }
}