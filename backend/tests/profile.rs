mod common;
use std::collections::BTreeMap;
use std::sync::Arc;
use sea_orm::{DatabaseBackend, IntoMockRow, MockDatabase, MockExecResult, Value};
use serde_json::json;
use time::macros::{date, time};
use time::PrimitiveDateTime;
use uuid::Uuid;
use entity::{category, profile, profile_claim, users};
use crate::common::common::{get_cookie_store, get_login_rows, login};



#[actix_web::test]
async fn test_api_get_profile() {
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
                ("A_id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("A_user_id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("A_category_id".to_string(), Value::Int(Some(2))),
                ("A_created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                ("id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("rp_id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("rp_name".to_string(), Value::String(Some("name".to_string()))),
                ("rp_logo".to_string(), Value::String(Some("logo".to_string()))),
            ])],
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("profile_id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("claim_id".to_string(), Value::Int(Some(1))),
                ("value".to_string(), Value::String(Some("value".to_string()))),
                ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
            ])],
            [BTreeMap::from([
                ("id".to_string(), Value::Int(Some(1))),
                ("name".to_string(), Value::String(Some("profile_name".to_string()))),
            ])],
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("name".to_string(), Value::String(Some("name".to_string()))),
                ("logo".to_string(), Value::String(Some("logo".to_string()))),
            ])],
            [BTreeMap::from([
                ("id".to_string(), Value::Int(Some(1))),
                ("name".to_string(), Value::String(Some("General".to_string()))),
            ])],
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/profile/{}", app_test.address, auth_uuid))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}

#[actix_web::test]
async fn test_api_get_profiles_for() {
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
                ("A_id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("A_user_id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("A_category_id".to_string(), Value::Int(Some(2))),
                ("A_created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                ("id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("rp_id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("rp_name".to_string(), Value::String(Some("name".to_string()))),
                ("rp_logo".to_string(), Value::String(Some("logo".to_string()))),
            ])],
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("profile_id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("claim_id".to_string(), Value::Int(Some(1))),
                ("value".to_string(), Value::String(Some("value".to_string()))),
                ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
            ])],
            [BTreeMap::from([
                ("id".to_string(), Value::Int(Some(1))),
                ("name".to_string(), Value::String(Some("profile_name".to_string()))),
            ])],
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(auth_uuid.clone()))),
                ("name".to_string(), Value::String(Some("name".to_string()))),
                ("logo".to_string(), Value::String(Some("logo".to_string()))),
            ])],
            [BTreeMap::from([
                ("id".to_string(), Value::Int(Some(1))),
                ("name".to_string(), Value::String(Some("General".to_string()))),
            ])],
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/profiles/", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}

#[actix_web::test]
async fn test_api_create_profile() {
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
            [category::Model {
                id: 1,
                name: "General".to_string(),
            }],
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid.clone()))),
            ])],
        ])
        .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid.clone()))),
            ])],
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let data = json!({
        "category": "General",
        "details": [{
            "id": 1,
            "value": "some_value",
        }],
    });
    let response = another
        .post(format!("{}/api/profile/", app_test.address))
        .json(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}

#[actix_web::test]
async fn test_api_update_profile() {
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let profile_model = profile::Model {
        id: user_uuid.clone(),
        user_id: user_uuid.clone(),
        category_id: 0,
        created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
        modified_at: None,
    };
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
            [profile_model.clone().into_mock_row()],
            [category::Model {
                id: 1,
                name: "General".to_string(),
            }.into_mock_row()],
            [profile_model.clone().into_mock_row()],
        ])
        .append_query_results([
            vec![] as Vec<profile_claim::Model>,
        ])
        .append_exec_results([MockExecResult::default()])
        .append_query_results([
            vec![profile_claim::Model {
                id: auth_uuid.clone(),
                profile_id: auth_uuid.clone(),
                claim_id: 0,
                value: "value".to_string(),
                created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                modified_at: None,
            }]
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let data = json!({
        "category": "General",
        "details": [{
            "id": 1,
            "value": "some_value",
        }],
    });
    let response = another
        .put(format!("{}/api/profile/{}", app_test.address, user_uuid))
        .json(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}
