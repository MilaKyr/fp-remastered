mod common;
use std::collections::BTreeMap;
use std::sync::Arc;
use sea_orm::{DatabaseBackend, IntoMockRow, MockDatabase, MockExecResult, Value};
use serde_json::json;
use time::macros::{date, time};
use time::PrimitiveDateTime;
use uuid::Uuid;
use entity::{consent, consent_status, sea_orm_active_enums, shared_profile_claims, users};
use crate::common::common::{get_cookie_store, get_login_rows, login};



#[actix_web::test]
async fn test_api_get_consent() {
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
                ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
                ("profile_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                ("status_name".to_string(), Value::String(Some("accepted".to_string()))),
                ("expire_at".to_string(), Value::TimeDate(Some(date!(2026-01-01)))),
                ("created_at".to_string(), Value::TimeDate(Some(date!(2026-01-01)))),
                ("consent_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                ("relying_party_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                ("relying_party_name".to_string(), Value::String(Some("name".to_string()))),
                ("relying_party_logo".to_string(), Value::String(Some("logo".to_string()))),
                ("relying_party_public_key".to_string(), Value::String(Some("key".to_string()))),
            ])],
            [BTreeMap::from([
                ("claim_id".to_string(), Value::Int(Some(1))),
                ("claim_name".to_string(), Value::String(Some("profile_name".to_string()))),
                ("value".to_string(), Value::String(Some("some_value".to_string()))),
                ("original_value".to_string(), Value::String(Some("original_value".to_string()))),
            ])],
        ])
        .append_query_results([
            [
                BTreeMap::from([
                    ("datetime".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                ])],
        ])
        .append_query_results([
            [BTreeMap::from([
                ("claim_id".to_string(), Value::Int(Some(1))),
                ("optional".to_string(), Value::Bool(Some(true))),
            ])],
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/consent/{}", app_test.address, auth_uuid))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}

#[actix_web::test]
async fn test_api_get_consents_for() {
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
                ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
                ("profile_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                ("status_name".to_string(), Value::String(Some("accepted".to_string()))),
                ("expire_at".to_string(), Value::TimeDate(Some(date!(2026-01-01)))),
                ("created_at".to_string(), Value::TimeDate(Some(date!(2026-01-01)))),
                ("consent_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                ("relying_party_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                ("relying_party_name".to_string(), Value::String(Some("name".to_string()))),
                ("relying_party_logo".to_string(), Value::String(Some("logo".to_string()))),
                ("relying_party_public_key".to_string(), Value::String(Some("key".to_string()))),
            ])],
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/consents/", app_test.address))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}

#[actix_web::test]
async fn test_api_create_consent() {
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
            [consent_status::Model {
                id: 0,
                name: sea_orm_active_enums::ConsentStatus::Accepted,
            }],
        ])
        .append_query_results([
            vec![] as Vec<consent::Model>,
        ])
        .append_query_results([
            [consent::Model {
                id: Default::default(),
                rp_id: Default::default(),
                user_id: Default::default(),
                status_id: 0,
                profile_id: Default::default(),
                key: "".to_string(),
                expire_at: date!(2026-01-01),
                created_at: date!(2026-01-01)
            }],
        ])
        .append_query_results([
            [shared_profile_claims::Model {
                id: Default::default(),
                consent_id: Default::default(),
                claim_id: 0,
                status_id: 0,
                value: "".to_string(),
                original_value: "".to_string(),
                created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                modified_at: None,
            }],
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let data = json!({
        "rp_id": user_uuid.clone(),
        "key": "key".to_string(),
        "profile_id": user_uuid.clone(),
        "scopes": [ {
            "scope_type_id": 1,
            "scope_type": "name",
            "value": "value".to_string(),
            "original_value": "original_value".to_string(),
        }]
    });
    let response = another
        .post(format!("{}/api/consent/", app_test.address))
        .json(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}


#[actix_web::test]
async fn test_api_update_expiration() {
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let consent_model = consent::Model {
        id: Default::default(),
        rp_id: Default::default(),
        user_id: Default::default(),
        status_id: 0,
        profile_id: Default::default(),
        key: "".to_string(),
        expire_at: date!(2026-01-01),
        created_at: date!(2026-01-01)
    };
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
            [consent_model.clone()],
            [consent_model.clone()]
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let data = json!({
        "new_date": date!(2026-01-01),
    });
    let response = another
        .patch(format!("{}/api/consent/expiration/{}", app_test.address, user_uuid))
        .json(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}

#[actix_web::test]
async fn test_api_update_shared_claims() {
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
            [consent::Model {
                id: Default::default(),
                rp_id: Default::default(),
                user_id: Default::default(),
                status_id: 0,
                profile_id: Default::default(),
                key: "".to_string(),
                expire_at: date!(2026-01-01),
                created_at: date!(2026-01-01)
            }],
        ])
        .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let data = json!({
        "ids": [0],
        "address_claims": [],
    });
    let response = another
        .patch(format!("{}/api/consent/shared/{}", app_test.address, user_uuid))
        .json(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}

#[actix_web::test]
async fn test_api_get_shared_claims() {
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
            [consent::Model {
                id: auth_uuid.clone(),
                rp_id: auth_uuid.clone(),
                user_id: auth_uuid.clone(),
                status_id: 0,
                profile_id: auth_uuid.clone(),
                key: "key".to_string(),
                expire_at: date!(2026-01-01),
                created_at: date!(2026-01-01)
            }]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("claim_id".to_string(), Value::Int(Some(1))),
                ("claim_name".to_string(), Value::String(Some("profile_name".to_string()))),
                ("value".to_string(), Value::String(Some("value".to_string()))),
                ("original_value".to_string(), Value::String(Some("original_value".to_string()))),
            ])],
        ])
        .append_query_results([
            [BTreeMap::from([
                ("claim_id".to_string(), Value::Int(Some(1))),
                ("optional".to_string(), Value::Bool(Some(true))),
            ])],
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/api/consent/shared/{}", app_test.address, user_uuid))
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}
