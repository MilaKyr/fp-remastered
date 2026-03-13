mod common;

use std::collections::BTreeMap;
use std::sync::Arc;
use sea_orm::{DatabaseBackend, IntoMockRow, MockDatabase, MockExecResult, MockRow, Value};
use serde_json::json;
use time::macros::{date, time};
use time::PrimitiveDateTime;
use uuid::Uuid;
use entity::{otp_security_codes, user_setting, users};
use entity::sea_orm_active_enums::ThemeType;
use crate::common::common::{get_cookie_store, get_login_rows, login};




#[actix_web::test]
async fn test_otp_enabled() {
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
        .get(format!("{}/api/user/otp/enabled", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}

#[actix_web::test]
async fn test_otp_generate() {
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
            BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])
        ]])
        .append_query_results([[
            user_setting::Model {
                id: 1,
                user_id: user_uuid.clone(),
                theme: ThemeType::Dark,
                otp_enabled: false,
                otp_verified: false,
                otp_secret: None,
                login_history: true,
                modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }.into_mock_row(),
        ],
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
            }.into_mock_row(),
        ],
    ]).into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/user/otp/generate", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}


#[actix_web::test]
async fn test_forgot_otp() {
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
            otp_security_codes::Model {
                id: 1,
                user_id: user_uuid.clone(),
                code: "token".to_string(),
            }
        ]])
        .append_exec_results([MockExecResult { last_insert_id: 0, rows_affected: 1 }])
       .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let data = json!({
        "token": "token"
    });
    let response = another
        .post(format!("{}/api/user/otp/forgot", app_test.address))
        .json(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}

#[actix_web::test]
async fn test_disable_otp() {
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
                login_history: true,
                modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            }.into_mock_row(),
        ],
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
            }.into_mock_row(),
        ]])
        .append_exec_results([MockExecResult { last_insert_id: 0, rows_affected: 1 }])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/user/otp/disable", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}