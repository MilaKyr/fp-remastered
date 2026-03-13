mod common;

use std::sync::Arc;
use sea_orm::{DatabaseBackend, IntoMockRow, MockDatabase};
use serde_json::json;
use time::macros::{date, time};
use time::PrimitiveDateTime;
use uuid::Uuid;
use entity::{relying_party};
use entity::sea_orm_active_enums::{OidcAuthMethod};
use crate::common::common::{get_cookie_store, spawn_app};


#[actix_web::test]
async fn test_login_business() {
    let cookie_store = get_cookie_store();
    let rp_id = Uuid::new_v4();
    let rp_model = relying_party::Model {
        id: rp_id.clone(),
        status_id: 0,
        name: "".to_string(),
        logo: "".to_string(),
        secret: None,
        public_key: None,
        auth_method: OidcAuthMethod::ClientSecretBasic,
        contact_email: "new_email".to_string(),
        created_at:  PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
        modified_at: None,
    };
    let conn = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results([[rp_model]])
        .into_connection();
    let app_test = spawn_app(conn).await;
    let another = reqwest::Client::builder().cookie_provider(Arc::clone(&cookie_store)).build().unwrap();
    let data = json!({
        "email": "email@email.com"
    });
    let response = another
        .post(format!("{}/api/business/login", app_test.address))
        .json(&data)
        .send()
        .await
        .expect("Failed to execute request.");
    assert!(response.status().is_success());
}
