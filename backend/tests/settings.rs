use std::collections::BTreeMap;
use std::sync::Arc;
use sea_orm::{DatabaseBackend, IntoMockRow, MockDatabase, MockRow, Value};
use serde_json::json;
use time::macros::{date, time};
use time::PrimitiveDateTime;
use uuid::Uuid;
use entity::{user_setting, users};
use entity::sea_orm_active_enums::ThemeType;
use crate::common::common::{get_cookie_store, get_login_rows, login};

mod common;


#[actix_web::test]
async fn test_get_login_settings() {
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    db = db.append_query_results([
        vec![
            users::Model {
                id: user_uuid.clone(),
                auth_id: auth_uuid.clone(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row(),
        ]]);
    let conn = db.append_query_results([
        [
            user_setting::Model {
                id: 1,
                user_id: user_uuid.clone(),
                theme: ThemeType::Dark,
                otp_enabled: false,
                otp_verified: false,
                otp_secret: None,
                login_history: false,
                modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }
        ],
    ]).into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/user/auth/login", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}


#[actix_web::test]
async fn test_update_login_settings() {
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    db = db.append_query_results([
        vec![
            users::Model {
                id: user_uuid.clone(),
                auth_id: auth_uuid.clone(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row(),
        ]]);
    let conn = db.append_query_results([
        [
            user_setting::Model {
                id: 1,
                user_id: user_uuid.clone(),
                theme: ThemeType::Dark,
                otp_enabled: false,
                otp_verified: false,
                otp_secret: None,
                login_history: false,
                modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            },
        ],
    ])
        .append_query_results([
            [
                user_setting::Model {
                    id: 1,
                    user_id: user_uuid.clone(),
                    theme: ThemeType::Dark,
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: None,
                    login_history: true,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }
            ],
        ]).into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let data = json!({
        "on": true
    });
    let response = another
        .patch(format!("{}/api/user/settings/login", app_test.address))
        .json(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    println!("{:?}", response.status());
    assert!(response.status().is_success());
}



#[actix_web::test]
async fn test_data_request_empty_profiles() {
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    db = db.append_query_results([
        vec![
            users::Model {
                id: user_uuid.clone(),
                auth_id: auth_uuid.clone(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row(),
        ]]);
    let conn = db.append_query_results([vec![] as Vec<MockRow>])
        .append_query_results([
            [
                user_setting::Model {
                    id: 1,
                    user_id: user_uuid.clone(),
                    theme: ThemeType::Dark,
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: None,
                    login_history: true,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }
            ],
        ]).into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/user/gdpr/profiles", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    println!("{:?}", response.status());
    assert!(response.status().is_success());
}


#[actix_web::test]
async fn test_data_request_fails() {
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    db = db.append_query_results([
        vec![
            users::Model {
                id: user_uuid.clone(),
                auth_id: auth_uuid.clone(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row(),
        ]]);
    let conn = db.append_query_results([
        vec![
            BTreeMap::from([
                ("A_id".to_string(), Value::Uuid(Some(auth_uuid)),),
                ("A_user_id".to_string(), Value::Uuid(Some(auth_uuid)),),
                ("A_category_id".to_string(), Value::Int(Some(1)),),
                ("A_created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("id".to_string(), Value::Int(Some(1)),),
            ]),
        ],
    ])
        .append_query_results([
            [
                user_setting::Model {
                    id: 1,
                    user_id: user_uuid.clone(),
                    theme: ThemeType::Dark,
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: None,
                    login_history: true,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }
            ],
        ]).into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/user/gdpr/profiles", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_server_error());
}