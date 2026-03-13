use crate::common::common::{get_cookie_store, spawn_app};
use std::sync::Arc;
use sea_orm::{DatabaseBackend, IntoMockRow, MockDatabase};
use serde_json::json;
use argon2::{Argon2, PasswordHasher};
use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::SaltString;
use time::macros::{date, time};
use time::PrimitiveDateTime;
use uuid::Uuid;
use entity::{auth, user_setting, users};
use entity::sea_orm_active_enums::ThemeType;

mod common;


#[actix_web::test]
async fn health_check_works() {
    let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/health", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");

    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());
}

#[actix_web::test]
async fn register_user() {
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([
            vec![] as Vec<auth::Model>
        ])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let data = json!({
        "email": "test@example.com",
        "master_password_hash": "password",
        "protected_symmetric_key": "key"
    });
    let response = client
        .post(format!("{}/api/register", app_test.address))
        .json(&data)
        .send()
        .await
        .expect("Failed to execute request.");

    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());
}


#[actix_web::test]
async fn test_login_user() {
    let password = "password".to_string();
    let salt =  SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let output = argon2
        .hash_password(password.as_bytes(), &salt)
        .unwrap();
    let encoded = output.to_string();
    let user_id = Uuid::new_v4();
    let auth_uuid = Uuid::default();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([
            vec![
                auth::Model {
                id: auth_uuid.clone(),
                email: "test@example.com".to_string(),
                password: encoded.clone(),
                key: "key".to_string(),
                registered: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                last_authenticated: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }.into_mock_row(),
                users::Model {
                    id: user_id,
                    auth_id: auth_uuid.clone(),
                    photo: None,
                    username: None,
                    name: None,
                    created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()],
        ])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: auth_uuid.clone(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row(),
               ],
            [auth::Model {
                id: auth_uuid.clone(),
                email: "test@example.com".to_string(),
                password: encoded.clone(),
                key: "key".to_string(),
                registered: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                last_authenticated: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }.into_mock_row(),
            ],
            [auth::Model {
                id: auth_uuid.clone(),
                email: "test@example.com".to_string(),
                password: encoded.clone(),
                key: "key".to_string(),
                registered: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                last_authenticated: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }.into_mock_row(),
            ],
            [user_setting::Model {
                id: 1,
                user_id,
                theme: ThemeType::Dark,
                otp_enabled: false,
                otp_verified: false,
                otp_secret: None,
                login_history: false,
                modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }.into_mock_row(),
            ],
                              [user_setting::Model {
                                  id: 1,
                                  user_id,
                                  theme: ThemeType::Dark,
                                  otp_enabled: false,
                                  otp_verified: false,
                                  otp_secret: None,
                                  login_history: false,
                                  modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                              }.into_mock_row(),
                              ]
        ])
        .into_connection();
    let cookie_store = get_cookie_store();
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
}

#[actix_web::test]
async fn test_logout() {
    let cookie_store = get_cookie_store();
    let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = client
        .get(format!("{}/api/logout", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}

