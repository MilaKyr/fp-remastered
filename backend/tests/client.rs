mod common;
use std::collections::BTreeMap;
use std::sync::Arc;
use sea_orm::{DatabaseBackend, IntoMockRow, MockDatabase, Value};
use serde_json::json;
use time::macros::{date, time};
use time::PrimitiveDateTime;
use uuid::Uuid;
use entity::{users};
use crate::common::common::{get_cookie_store, get_login_rows, login};



#[actix_web::test]
async fn test_api_get_client() {
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let conn = db
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("name".to_string(), Value::String(Some("name".to_string()))),
                ("logo".to_string(), Value::String(Some("logo".to_string()))),
                ("public_key".to_string(), Value::String(Some("key".to_string()))),
            ])],
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/client/{}", app_test.address, auth_uuid))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}



#[actix_web::test]
async fn test_api_verify_client_scopes() {
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let conn = db.append_query_results([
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
        ]])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Int(Some(1))),
                ("optional".to_string(), Value::Bool(Some(true))),
                ("purpose".to_string(), Value::String(Some("purpose".to_string()))),
                ("claim_id".to_string(), Value::Int(Some(1))),
                ("claim_name".to_string(), Value::String(Some("profile_name".to_string()))),
                ("name".to_string(), Value::String(Some("profile_name".to_string()))),
            ])],
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid.clone()))),
                ("name".to_string(), Value::String(Some("name".to_string()))),
                ("logo".to_string(), Value::String(Some("logo".to_string()))),
                ("public_key".to_string(), Value::String(Some("key".to_string()))),
            ])],
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let data = json!({
        "scopes": "openid name"
    });
    let response = another
        .post(format!("{}/api/client/scopes/{}", app_test.address, auth_uuid))
        .json(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}
