mod common;

use std::collections::{BTreeMap, HashMap};
use std::env;
use std::net::TcpListener;
use std::sync::Arc;
use sea_orm::{DatabaseBackend, DatabaseConnection, IntoMockRow, MockDatabase, MockRow};
use actix_session::storage::RedisSessionStore;
use actix_web::cookie::Key;
use dotenv::dotenv;
use redis::Client;
use time::macros::{date, time};
use time::PrimitiveDateTime;
use uuid::Uuid;
use noone::AppState;
use entity::{auth, consent, redirect_uri, relying_party, users, verification_status};
use entity::sea_orm_active_enums::{OidcAuthMethod, VerificationStatus};
use migration::Value;
use crate::common::common::{get_cookie_store, get_login_rows, login};

struct AppTest {
    pub address: String,
}

fn registration_mock_rows(rp_id: Uuid) -> Vec<MockRow> {
    vec![
        redirect_uri::Model {
            id: 0,
            rp_id,
            uri: "https://example.com/redirect".to_string(),
            created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
            modified_at: None,
        }.into_mock_row(),
        verification_status::Model {
            id: 1,
            name: VerificationStatus::Accepted,
        }.into_mock_row(),
        relying_party::Model {
            id: rp_id.clone(),
            status_id: 1,
            name: "name".to_string(),
            logo: "logo".to_string(),
            secret: None,
            public_key: None,
            auth_method: OidcAuthMethod::ClientSecretBasic,
            contact_email: "email@email.com".to_string(),
            created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
            modified_at: None,
        }.into_mock_row(),
    ]
}

#[actix_web::test]
async fn test_auth_works_client_not_found() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([
            vec![] as Vec<auth::Model>
        ])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.port(), Some(3000));
    assert_eq!(url.path(), "/notFound");
}

#[actix_web::test]
async fn test_auth_unauthorised() {
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([
            vec![] as Vec<relying_party::Model>
        ])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    // different schema for redirect URI
    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&redirect_uri=http://example.com/redirect",
                     app_test.address, Uuid::new_v4()))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.port(), Some(3000));
    assert_eq!(url.path(), "/notFound");
}

#[actix_web::test]
async fn test_auth_no_state() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&redirect_uri=https://example.com/redirect",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    println!("{url:?}");
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=invalid_request"));
}

#[actix_web::test]
async fn test_auth_invalid_prompt() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=none+login",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    println!("{url:?}");
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=invalid_request"));
}

#[actix_web::test]
async fn test_auth_invalid_scope() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=login&scope=openid+test",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/notFound");
}

#[actix_web::test]
async fn test_auth_invalid_id_scope() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=login&scope=openid+name&id_scope=test",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/notFound");
}

#[actix_web::test]
async fn test_auth_invalid_response_type() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=login&scope=openid+name&id_scope=name&\
        response_type=id_token",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/notFound");
}

#[actix_web::test]
async fn test_auth_no_pkce() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=login&scope=openid+name&id_scope=name&\
        response_type=code",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=invalid_request"));
}

#[actix_web::test]
async fn test_auth_wrong_challenge_method() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=login&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=plain",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=invalid_request"));
}

#[actix_web::test]
async fn test_auth_registration_not_supported() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=login&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=S256&registration=true",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=registration_not_supported"));
}

#[actix_web::test]
async fn test_auth_login_required() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=none&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=S256",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=login_required"));
}

#[actix_web::test]
async fn test_auth_login_redirect() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=login&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=S256",
                     app_test.address, rp_id))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/login");
    assert!(url.query().is_some());
}

#[actix_web::test]
async fn test_auth_max_age() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::builder().cookie_store(true).build().unwrap();

    let response = client
        .get(format!("{}/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=login&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=S256&max_age=0",
                     app_test.address, rp_id))
        .header("Set-Cookie", &format!("id={user_id}"))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/login");
    assert!(url.query().is_some());
}

#[actix_web::test]
async fn test_consent_required() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![] as Vec<consent::Model>
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/oauth/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&prompt=none&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=S256&",
                     app_test.address, rp_id))
        .header("Set-Cookie", &format!("id={user_id}"))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().unwrap().contains("error=consent_required"));
}


#[actix_web::test]
async fn test_logged_user_wo_consent() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![] as Vec<consent::Model>
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/oauth/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=S256&",
                     app_test.address, rp_id))
        .header("Set-Cookie", &format!("id={user_id}"))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/auth/oauth/authorise");
}

#[actix_web::test]
async fn test_logged_user_w_consent() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(Uuid::new_v4())),),
            ])]
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/oauth/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&state=abcgdjhfkfg&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=S256&",
                     app_test.address, rp_id))
        .header("Set-Cookie", &format!("id={user_id}"))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    println!("{url:?}");
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().unwrap().contains("code="));
}

#[actix_web::test]
async fn test_logged_user_w_consent_prompt_login_consent() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(Uuid::new_v4())),),
            ])]
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/oauth/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&prompt=login+consent&state=abcgdjhfkfg&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=S256&",
                     app_test.address, rp_id))
        .header("Set-Cookie", &format!("id={user_id}"))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    println!("{url:?}");
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/auth/oauth/authorise");
    assert!(url.query().unwrap().contains("login_required=true"));
}



#[actix_web::test]
async fn test_logged_user_w_consent_prompt_login() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(Uuid::new_v4())),),
            ])]
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/oauth/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&prompt=login&state=abcgdjhfkfg&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=S256&",
                     app_test.address, rp_id))
        .header("Set-Cookie", &format!("id={user_id}"))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/login");
    assert!(url.query().unwrap().contains("oauth/redirect/default"));
}


#[actix_web::test]
async fn test_logged_user_w_consent_prompt_consent() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(Uuid::new_v4())),),
            ])]
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let response = another
        .get(format!("{}/oauth/authorise?response_mode=code&client_id={}&\
        redirect_uri=https://example.com/redirect&prompt=consent&state=abcgdjhfkfg&scope=openid+name&id_scope=name&\
        response_type=code&code_challenge=abs&code_challenge_method=S256&",
                     app_test.address, rp_id))
        .header("Set-Cookie", &format!("id={user_id}"))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/auth/oauth/authorise");
}


#[actix_web::test]
async fn test_post_auth_works_client_not_found() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([
            vec![] as Vec<auth::Model>
        ])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str())
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise",
                     app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.port(), Some(3000));
    assert_eq!(url.path(), "/notFound");
}

#[actix_web::test]
async fn test_post_auth_unauthorised() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([
            vec![] as Vec<relying_party::Model>
        ])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    // different schema for redirect URI
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "http://example.com/redirect")
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise",
                      app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.port(), Some(3000));
    assert_eq!(url.path(), "/notFound");
}

#[actix_web::test]
async fn test_post_auth_no_state() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "https://example.com/redirect")
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise",
                      app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    println!("{url:?}");
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=invalid_request"));
}

#[actix_web::test]
async fn test_post_auth_invalid_prompt() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "https://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("prompt", "none login")
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise",
                      app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    println!("{url:?}");
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=invalid_request"));
}

#[actix_web::test]
async fn test_post_auth_invalid_scope() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "https://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid test")
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/notFound");
}

#[actix_web::test]
async fn test_post_auth_invalid_id_scope() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ("redirect_uri", "https://example.com/redirect"),
        ("state","abcgdjhfkfg"),
        ("openid name","scope"),
        ("id_scope", "test")
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/notFound");
}

#[actix_web::test]
async fn test_post_auth_invalid_response_type() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "https://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "unknwon")
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/notFound");
}

#[actix_web::test]
async fn test_post_auth_no_pkce() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "https://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code")
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=invalid_request"));
}

#[actix_web::test]
async fn test_post_auth_wrong_challenge_method() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "https://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "plain")
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=invalid_request"));
}

#[actix_web::test]
async fn test_post_auth_registration_not_supported() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "https://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "S256"),
        ("registration", "true")
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=registration_not_supported"));
}

#[actix_web::test]
async fn test_post_auth_login_required() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "https://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "S256"),
        ("prompt", "none"),
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().is_some());
    assert!(url.query().unwrap().contains("error=login_required"));
}

#[actix_web::test]
async fn test_post_auth_login_redirect() {
    let rp_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([registration_mock_rows(rp_id)])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::new();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "https://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "S256"),
        ("prompt", "login"),
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/login");
    assert!(url.query().is_some());
}

#[actix_web::test]
async fn test_post_auth_max_age() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .into_connection();
    let app_test = spawn_app(db).await;
    let client = reqwest::Client::builder().cookie_store(true).build().unwrap();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "https://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "S256"),
        ("prompt", "login"),
        ("max_age", "0")
    ].into_iter().collect();
    let response = client
        .post(format!("{}/authorise", app_test.address))
        .form(&data)
        .header("Set-Cookie", &format!("id={user_id}"))
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/login");
    assert!(url.query().is_some());
}

#[actix_web::test]
async fn test_post_consent_required() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![] as Vec<consent::Model>
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "http://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "S256"),
        ("prompt", "none"),
    ].into_iter().collect();
    let response = another
        .post(format!("{}/oauth/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().unwrap().contains("error=consent_required"));
}


#[actix_web::test]
async fn test_post_logged_user_wo_consent() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![] as Vec<consent::Model>
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ( "redirect_uri", "http://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "S256"),
    ].into_iter().collect();
    let response = another
        .post(format!("{}/oauth/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/auth/oauth/authorise");
}

#[actix_web::test]
async fn test_post_logged_user_w_consent() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(Uuid::new_v4())),),
            ])]
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ("redirect_uri", "http://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "S256"),
        ("nonce", "abskd"),
    ].into_iter().collect();
    let response = another
        .post(format!("{}/oauth/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    println!("{url:?}");
    assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
    assert_eq!(url.path(), "/redirect");
    assert!(url.query().unwrap().contains("code="));
}

#[actix_web::test]
async fn test_post_logged_user_w_consent_prompt_login_consent() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(Uuid::new_v4())),),
            ])]
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ("redirect_uri", "http://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "S256"),
        ("nonce", "abskd"),
        ("prompt", "login consent")
    ].into_iter().collect();
    let response = another
        .post(format!("{}/oauth/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    println!("{url:?}");
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/auth/oauth/authorise");
    assert!(url.query().unwrap().contains("login_required=true"));
}



#[actix_web::test]
async fn test_post_logged_user_w_consent_prompt_login() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(Uuid::new_v4())),),
            ])]
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ("redirect_uri", "http://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "S256"),
        ("nonce", "abskd"),
        ("prompt", "login")
    ].into_iter().collect();
    let response = another
        .post(format!("{}/oauth/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/login");
    assert!(url.query().unwrap().contains("oauth/redirect/default"));
}


#[actix_web::test]
async fn test_post_logged_user_w_consent_prompt_consent() {
    let rp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let cookie_store = get_cookie_store();
    let auth_uuid = Uuid::new_v4();
    let user_uuid = Uuid::new_v4();
    let rows = get_login_rows(&auth_uuid, &user_uuid);
    let mut db = MockDatabase::new(DatabaseBackend::Postgres);
    for row in rows {
        db = db.append_query_results([row]);
    }
    let db = db
        .append_query_results([registration_mock_rows(rp_id)])
        .append_query_results([
            [users::Model {
                id: user_id,
                auth_id: Uuid::default(),
                photo: None,
                username: None,
                name: None,
                created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
                modified_at: None,
            }.into_mock_row()]
        ])
        .append_query_results([
            [BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(user_uuid)),),
                ("username".to_string(), Value::String(None)),
                ("name".to_string(), Value::String(None)),
                ("photo".to_string(), Value::String(None),),
                ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
            ])]
        ])
        .append_query_results([
            vec![BTreeMap::from([
                ("id".to_string(), Value::Uuid(Some(Uuid::new_v4())),),
            ])]
        ])
        .into_connection();
    let app_test = login(Arc::clone(&cookie_store), db).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let rp_id_s = rp_id.to_string();
    let data: HashMap<_, _> = vec![
        ("response_mode", "code"),
        ("client_id", rp_id_s.as_str()),
        ("redirect_uri", "https://example.com/redirect"),
        ("state", "abcgdjhfkfg"),
        ("scope", "openid name"),
        ("id_scope", "name"),
        ("response_type", "code"),
        ("code_challenge", "abs"),
        ("code_challenge_method", "S256"),
        ("nonce", "abskd"),
        ("prompt", "consent")
    ].into_iter().collect();
    let response = another
        .post(format!("{}/oauth/authorise", app_test.address))
        .form(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    let url = response.url();
    assert_eq!(url.host().unwrap().to_string(), "127.0.0.1".to_string());
    assert_eq!(url.path(), "/auth/oauth/authorise");
}
//
// #[actix_web::test]
// async fn test_token() {
//     let rp_id = Uuid::new_v4();
//     let user_id = Uuid::new_v4();
//     let cookie_store = get_cookie_store();
//     let auth_uuid = Uuid::new_v4();
//     let user_uuid = Uuid::new_v4();
//     let rows = get_login_rows(&auth_uuid, &user_uuid);
//     let mut db = MockDatabase::new(DatabaseBackend::Postgres);
//     for row in rows {
//         db = db.append_query_results([row]);
//     }
//     let db = db
//         .append_query_results([registration_mock_rows(rp_id)])
//         .append_query_results([
//             [users::Model {
//                 id: user_id,
//                 auth_id: Uuid::default(),
//                 photo: None,
//                 username: None,
//                 name: None,
//                 created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
//                 modified_at: None,
//             }.into_mock_row()]
//         ])
//         .append_query_results([
//             [BTreeMap::from([
//                 ("id".to_string(), Value::Uuid(Some(user_uuid)),),
//                 ("username".to_string(), Value::String(None)),
//                 ("name".to_string(), Value::String(None)),
//                 ("photo".to_string(), Value::String(None),),
//                 ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
//                 ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
//                 ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
//                 ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
//             ])]
//         ])
//         .append_query_results([
//             vec![BTreeMap::from([
//                 ("id".to_string(), Value::Uuid(Some(Uuid::new_v4())),),
//             ])]
//         ])
//         .append_query_results([
//             vec![
//                 redirect_uri::Model {
//                     id: 0,
//                     rp_id,
//                     uri: "https://example.com/redirect".to_string(),
//                     created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
//                     modified_at: None,
//                 }.into_mock_row(),
//                 verification_status::Model {
//                     id: 1,
//                     name: VerificationStatus::Accepted,
//                 }.into_mock_row(),
//                 relying_party::Model {
//                     id: rp_id.clone(),
//                     status_id: 1,
//                     name: "name".to_string(),
//                     logo: "logo".to_string(),
//                     secret: None,
//                     public_key: None,
//                     auth_method: OidcAuthMethod::ClientSecretBasic,
//                     contact_email: "email@email.com".to_string(),
//                     created_at: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
//                     modified_at: None,
//                 }.into_mock_row(),
//             ]
//         ]).append_query_results([
//         vec![
//             BTreeMap::from([
//                 ("id".to_string(), Value::Uuid(Some(rp_id)),),
//                 ("public_key".to_string(), Value::String(Some("key".to_string()))),
//                 ("secret".to_string(), Value::String(Some("secret".to_string()))),
//                 ("auth_method".to_string(), Value::String(Some("client_secret_basic".to_string())),),
//             ])
//         ]
//     ]).append_query_results([
//         vec![
//             consent::Model {
//                 id: Default::default(),
//                 rp_id,
//                 user_id,
//                 status_id: 0,
//                 profile_id: Default::default(),
//                 key: "".to_string(),
//                 expire_at: (),
//                 created_at: (),
//             }
//         ]
//     ])
//         .into_connection();
//     let app_test = login(Arc::clone(&cookie_store), db).await;
//     let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
//     let rp_id_s = rp_id.to_string();
//     let original = "dskvdajsdviaerijwoievjndfnvaoduhvfraenv".to_string();
//     let challenge = base64_url::encode(&Sha256::digest(original.clone()));
//     let data: HashMap<_, _> = vec![
//         ("response_mode", "code"),
//         ("client_id", rp_id_s.as_str()),
//         ("redirect_uri", "https://example.com/redirect"),
//         ("state", "abcgdjhfkfg"),
//         ("scope", "openid name"),
//         ("id_scope", "name"),
//         ("response_type", "code"),
//         ("code_challenge", challenge.as_str()),
//         ("code_challenge_method", "S256"),
//         ("nonce", "abskd"),
//     ].into_iter().collect();
//     let response = another
//         .post(format!("{}/oauth/authorise", app_test.address))
//         .form(&data)
//         .send()
//         .await
//         .expect("Failed to execute request.");
//     let url = response.url();
//     println!("{url:?}");
//     assert_eq!(url.host().unwrap().to_string(), "example.com".to_string());
//     assert_eq!(url.path(), "/redirect");
//     let query = url.query().unwrap();
//     let mut query_s = query.to_string();
//     query_s = query_s
//         .replace("code=", "")
//         .replace("iss=Noone.click", "")
//         .replace("state=abcgdjhfkfg", "")
//         .replace("#_", "")
//         .replace("&&", "");
//     println!("code {query_s:?}");
//     let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
//     let rp_id_s = rp_id.to_string();
//     let data: HashMap<_, _> = vec![
//         ("response_mode", "code"),
//         ("client_id", rp_id_s.as_str()),
//         ("redirect_uri", "https://example.com/redirect"),
//         ("state", "abcgdjhfkfg"),
//         ("scope", "openid name"),
//         ("code", query_s.as_str()),
//         ("code_verifier", original.as_str()),
//         ("grant_type", "authorization_code"),
//     ].into_iter().collect();
//     let response = another
//         .post(format!("{}/oauth/token", app_test.address))
//         .basic_auth(rp_id_s, Some("secret".to_string()))
//         .form(&data)
//         .send()
//         .await
//         .expect("Failed to execute request.");
//     assert!(false);
// }


async fn spawn_app(db: DatabaseConnection) -> AppTest {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
    dotenv().ok();
    let secret_key = Key::generate();
    let redis_connection_path = format!(
        "redis://{}:{}",
        env::var("REDIS_HOST").expect("Failed to find REDIS_HOST in .env"),
        env::var("REDIS_PORT").expect("Failed to find REDIS_PORT in .env")
    );
    let client = Client::open(redis_connection_path.clone()).expect("Failed to connect to Redis");
    let state = AppState::new(db.clone(), client, false);
    state.generate_and_save_jwks().await.expect("Failed to save jwks");
    let redis_store = RedisSessionStore::new(&redis_connection_path)
        .await
        .unwrap();
    let port = listener.local_addr().unwrap().port();
    let server =
        noone::run(redis_store, secret_key, 2000, listener, state).expect("Failed to bind address");
    let _ = actix_web::rt::spawn(server);
    AppTest {
        address: format!("http://127.0.0.1:{}/oauth", port),
    }
}