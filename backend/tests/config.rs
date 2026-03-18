use std::collections::BTreeMap;
use std::sync::Arc;
use sea_orm::{DatabaseBackend, IntoMockRow, MockDatabase, Value};
use time::macros::{date, time};
use time::PrimitiveDateTime;
use uuid::Uuid;
use entity::{scope, users};
use entity::sea_orm_active_enums::{ScopeType};
use crate::common::common::{get_cookie_store, get_login_rows, login};

mod common;


#[actix_web::test]
async fn test_config_categories() {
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
                ("name".to_string(), Value::String(Some("test1".to_string())),),
            ]),
            BTreeMap::from([
                ("name".to_string(), Value::String(Some("test2".to_string())),),
            ]),
        ],
    ]).into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/config/profile_categories", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}


#[actix_web::test]
async fn test_available_scopes() {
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
            scope::Model {
                id: 1,
                name: ScopeType::OpenId,
            },
            scope::Model {
                id: 2,
                name: ScopeType::AuthTime,
            },
            scope::Model {
                id: 3,
                name: ScopeType::ProfileAddress,
            }
        ],
    ]).into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/config/scopes", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}