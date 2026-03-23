
#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use sea_orm::{DatabaseBackend, IntoMockRow, MockDatabase, MockExecResult};
    use time::macros::{date, time};
    use migration::Value;
    use crate::data_models::{ClaimName, ClaimValue, FlatSharedProfileDetail, ProfileClaim};
    use crate::database::SQLDb;
    use crate::data_models::scope::ScopeType;
    use crate::data_models::{AcceptedScope, AccessHistory, Client, Consent, ConsentFull, ConsentStatus, FlatSharedProfile, ProfileCategory, ProfileScopeIds, RelyingPartyUserBrief, RequestedScope, UpdatedClaims, TokenType, UploadProfile, User};
    use crate::errors::DatabaseError;
    use entity::sea_orm_active_enums::{IssuedTokenType, OidcAuthMethod, ScopeType as ScopeTypeSeaOrm, VerificationStatus};
    use entity::*;
    use time::{PrimitiveDateTime};
    use uuid::Uuid;
    use crate::data_models::business::NewClient;


    #[actix_web::test]
    async fn test_find_user() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id)),),
                    ("username".to_string(), Value::String(None)),
                    ("name".to_string(), Value::String(None)),
                    ("photo".to_string(), Value::String(None),),
                    ("auth_email".to_string(), Value::String(Some("test@example.com".to_string())),),
                    ("auth_last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                    ("user_settings_otp_enabled".to_string(), Value::Bool(Some(false)),),
                    ("user_settings_otp_verified".to_string(), Value::Bool(Some(false)),),
                ])]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let result = sql_db.get_user(&look_up_id).await?;
        let expected = User {
            id: look_up_id.clone(),
            email: "test@example.com".to_string(),
            username: None,
            name: None,
            photo: None,
            last_authenticated: PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)),
            otp_enabled: false,
        };
        assert_eq!(result, expected.into());
        Ok(())
    }

    #[actix_web::test]
    async fn test_register_client() -> Result<(), DatabaseError> {
        let client = NewClient {
            logo: "logo".to_string(),
            name: "name".to_string(),
            contact_email: "contact_email".to_string(),
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [verification_status::Model {
                    id: 1,
                    name: VerificationStatus::Accepted,
                }.into_mock_row()],
                [relying_party::Model {
                    id: Default::default(),
                    status_id: 0,
                    name: "".to_string(),
                    logo: "".to_string(),
                    secret: None,
                    public_key: None,
                    auth_method: OidcAuthMethod::ClientSecretBasic,
                    contact_email: "".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let client_id = sql_db.register_client(client).await.ok();
        assert!(client_id.is_some());
        Ok(())
    }


    #[actix_web::test]
    async fn test_update_client_email() -> Result<(), DatabaseError> {
        let rp_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [relying_party::Model {
                    id: rp_id.clone(),
                    status_id: 0,
                    name: "".to_string(),
                    logo: "".to_string(),
                    secret: None,
                    public_key: None,
                    auth_method: OidcAuthMethod::ClientSecretBasic,
                    contact_email: "old_email".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()],
                [relying_party::Model {
                    id: rp_id.clone(),
                    status_id: 0,
                    name: "".to_string(),
                    logo: "".to_string(),
                    secret: None,
                    public_key: None,
                    auth_method: OidcAuthMethod::ClientSecretBasic,
                    contact_email: "new_email".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let client_id = sql_db.update_contact_email(&rp_id, &"new_email".to_string()).await.ok();
        assert!(client_id.is_some());
        assert_eq!(client_id.unwrap(), "old_email".to_string());
        Ok(())
    }

    #[actix_web::test]
    async fn test_update_client_auth() -> Result<(), DatabaseError> {
        let rp_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [relying_party::Model {
                    id: rp_id.clone(),
                    status_id: 0,
                    name: "".to_string(),
                    logo: "".to_string(),
                    secret: None,
                    public_key: None,
                    auth_method: OidcAuthMethod::ClientSecretBasic,
                    contact_email: "old_email".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()],
                [relying_party::Model {
                    id: rp_id.clone(),
                    status_id: 0,
                    name: "".to_string(),
                    logo: "".to_string(),
                    secret: None,
                    public_key: None,
                    auth_method: OidcAuthMethod::ClientSecretBasic,
                    contact_email: "new_email".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.update_client_auth(&rp_id, "new_key".to_string(), OidcAuthMethod::ClientSecretPost).await;
        assert!(res.is_ok());
        Ok(())
    }


    #[actix_web::test]
    async fn test_update_redirects() -> Result<(), DatabaseError> {
        let rp_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [redirect_uri::Model {
                    id: 0,
                    rp_id,
                    uri: "".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }]
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.update_redirects(&rp_id,
                                          vec!["New redirect".to_string()],
                                          vec!["Old redirect".to_string()]).await;
        assert!(res.is_ok());
        Ok(())
    }
    
    #[actix_web::test]
    async fn test_get_registered_urls() -> Result<(), DatabaseError> {
        let rp_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("uri".to_string(), Value::String(Some("some_uri".to_string())),),
                ])]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.registered_urls(&rp_id).await;
        assert!(res.is_ok());
        assert!(res.unwrap().len() > 0);
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_client() -> Result<(), DatabaseError> {
        let rp_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [relying_party::Model {
                    id: rp_id.clone(),
                    status_id: 0,
                    name: "".to_string(),
                    logo: "".to_string(),
                    secret: None,
                    public_key: None,
                    auth_method: OidcAuthMethod::ClientSecretBasic,
                    contact_email: "new_email".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }
                ]
            ])
            .append_query_results([
                vec![
                    BTreeMap::from([
                        ("id".to_string(), Value::Uuid(Some(rp_id.clone()))),
                        ("rp_id".to_string(), Value::Uuid(Some(rp_id.clone())),),
                        ("user_id".to_string(), Value::Uuid(Some(rp_id.clone()))),
                        ("status_id".to_string(), Value::Int(Some(1))),
                        ("profile_id".to_string(), Value::Uuid(Some(rp_id.clone()))),
                        ("key".to_string(), Value::String(Some("key".to_string()))),
                        ("expire_at".to_string(), Value::TimeDate(Some(date!(2019-01-01)))),
                        ("created_at".to_string(), Value::TimeDate(Some(date!(2019-01-01))))
                    ])
                ],
                vec![
                    BTreeMap::from([
                        ("id".to_string(), Value::Uuid(Some(rp_id.clone()))),
                        ("rp_id".to_string(), Value::Uuid(Some(rp_id.clone())),),
                        ("user_id".to_string(), Value::Uuid(Some(rp_id.clone()))),
                        ("status_id".to_string(), Value::Int(Some(1))),
                        ("profile_id".to_string(), Value::Uuid(Some(rp_id.clone())),),
                        ("key".to_string(), Value::String(Some("key".to_string())),),
                        ("expire_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                        ("consent_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                        ("claim_id".to_string(), Value::Int(Some(1))),
                        ("value".to_string(), Value::String(Some("value".to_string()))),
                        ("original_value".to_string(), Value::String(Some("original_value".to_string()))),
                        ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                    ])
                ]
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Int(Some(1))),
                    ("issued_token_id".to_string(), Value::Uuid(Some(rp_id.clone())),),
                    ("shared_profile_claim_id".to_string(), Value::Uuid(Some(rp_id.clone())),),
                ])],
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Int(Some(1))),
                    ("consent_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("datetime".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ])],
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("consent_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("token_type_id".to_string(), Value::Int(Some(1))),
                    ("token".to_string(), Value::String(Some("token".to_string()))),
                    ("expire_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ])],
                [BTreeMap::from([
                    ("id".to_string(), Value::Int(Some(1))),
                    ("issued_token_id".to_string(), Value::Uuid(Some(rp_id.clone())),),
                    ("shared_profile_claim_id".to_string(), Value::Uuid(Some(rp_id.clone())),),
                    ("token".to_string(), Value::String(Some("token".to_string()))),
                    ("expire_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ])],
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("rp_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("id".to_string(), Value::Int(Some(1))),
                    ("uri".to_string(), Value::String(Some("uri".to_string())),),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ])],
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("claim_id".to_string(), Value::Int(Some(1))),
                    ("rp_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("optional".to_string(), Value::Bool(Some(true))),
                    ("id".to_string(), Value::Int(Some(1))),
                    ("purpose".to_string(), Value::String(Some("purpose".to_string())),),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ])],
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("file_name".to_string(), Value::String(Some("file_name".to_string())),),
                    ("file_location".to_string(), Value::String(Some("file_location".to_string())),),
                    ("rp_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("id".to_string(), Value::Int(Some(1))),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2019-01-01), time!(0:00)))),),
                ])],
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .append_exec_results([
                MockExecResult { last_insert_id: 0, rows_affected: 0 },
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.delete_client(&rp_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_client_scope() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_exec_results([MockExecResult { last_insert_id: 0, rows_affected: 0 }])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.delete_client_scopes(&Uuid::new_v4(), vec![0]).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_client_by_email() -> Result<(), DatabaseError> {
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
            created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            modified_at: None,
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([[rp_model]])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_client_by_email(&"new_email".to_string()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_client_credentials() -> Result<(), DatabaseError> {
        let rp_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("secret".to_string(), Value::String(Some("secret".to_string())),),
                    ("public_key".to_string(), Value::String(Some("public_key".to_string())),),
                    ("auth_method".to_string(), Value::String(Some("client_secret_basic".to_string())),),
                    ("verification_status_name".to_string(), Value::String(Some("accepted".to_string())),),
                    ("contact_email".to_string(), Value::String(Some("email".to_string())),),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_client_credentials(&rp_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_update_client_scope() -> Result<(), DatabaseError> {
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
            created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            modified_at: None,
        };
        let rp_claim_model = rp_claims::Model {
            id: 1,
            rp_id,
            claim_id: 1,
            optional: false,
            purpose: "".to_string(),
            created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            modified_at: None,
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_exec_results([MockExecResult { last_insert_id: 0, rows_affected: 0 }])
            .append_query_results([[BTreeMap::from([("id".to_string(), Value::Int(Some(1)))])]])
            .append_query_results([[rp_claim_model.clone().into_mock_row()]])
            .append_query_results([
                [rp_claim_model.clone().into_mock_row()],
                [rp_model.clone().into_mock_row()],
                [verification_status::Model {
                    id: 1,
                    name: VerificationStatus::Accepted,
                }.into_mock_row()],
                [rp_model.into_mock_row()],
            ])

            .into_connection();
        let sql_db = SQLDb::new(conn);
        let scopes = vec![RequestedScope::default()];
        let res = sql_db.update_client_scopes(&rp_id,
                                              scopes.clone(), scopes).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_find_user_fails() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.get_user(&look_up_id).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_address_claim() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [
                    scope::Model {
                        id: 1,
                        name: entity::sea_orm_active_enums::ScopeType::ProfileAddress,
                    }.into_mock_row()
                ],
                [shared_profile_claims::Model {
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    claim_id: 1,
                    status_id: 1,
                    value: "{\"country\":\"country\",\"city\":\"city\",\"street\":\"street\",\"street_number\":\"street_number\"}".to_string(),
                    original_value: "{\"country\":\"country\",\"city\":\"city\",\"street\":\"street\",\"street_number\":\"street_number\"}".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()],
            ])
            .append_exec_results([MockExecResult { last_insert_id: 0, rows_affected: 0 }])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.change_address_claims(&look_up_id,
                                               &vec!["country".to_string(),
                                                     "city".to_string(),
                                                     "street".to_string(),
                                                     "street_number".to_string()]).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_address_claim_city_country() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [
                    scope::Model {
                        id: 1,
                        name: sea_orm_active_enums::ScopeType::ProfileAddress,
                    }.into_mock_row()
                ],
                [shared_profile_claims::Model {
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    claim_id: 1,
                    status_id: 1,
                    value: "{\"country\":\"country\",\"city\":\"city\",\"street\":\"street\",\"street_number\":\"street_number\"}".to_string(),
                    original_value: "{\"country\":\"country\",\"city\":\"city\",\"street\":\"street\",\"street_number\":\"street_number\"}".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()],
            ])
            .append_exec_results([MockExecResult { last_insert_id: 0, rows_affected: 0 }])
            .append_query_results([
                [shared_profile_claims::Model {
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    claim_id: 1,
                    status_id: 1,
                    value: "{\"country\":\"country\",\"city\":\"city\",\"street\":\"street\",\"street_number\":\"street_number\"}".to_string(),
                    original_value: "{\"country\":\"country\",\"city\":\"city\",\"street\":\"street\",\"street_number\":\"street_number\"}".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.change_address_claims(&look_up_id,
                                               &vec!["country".to_string(), "city".to_string()]).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_some_address_claim() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [
                    scope::Model {
                        id: 1,
                        name: entity::sea_orm_active_enums::ScopeType::ProfileAddress,
                    }.into_mock_row()
                ],
                [shared_profile_claims::Model {
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    claim_id: 1,
                    status_id: 1,
                    value: "{\"country\":\"country\",\"city\":\"city\",\"street\":\"street\",\"street_number\":\"street_number\"}".to_string(),
                    original_value: "{\"country\":\"country\",\"city\":\"city\",\"street\":\"street\",\"street_number\":\"street_number\"}".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()],
                [shared_profile_claims::Model {
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    claim_id: 1,
                    status_id: 1,
                    value: "{\"country\":\"country\",\"city\":\"city\"}".to_string(),
                    original_value: "{\"country\":\"country\",\"city\":\"city\"}".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }.into_mock_row()],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.change_address_claims(&look_up_id,
                                               &vec!["street".to_string(),
                                                     "street_number".to_string()]).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_user_not_found() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<users::Model>])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.get_user(&look_up_id).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_user_fails() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.delete_user(&look_up_id).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_unknown_user_fails() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<users::Model>]).into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.delete_user(&look_up_id).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_introspect_token() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("token_id".to_string(), Value::Int(Some(1)),),
                    ("token_name".to_string(), Value::String(Some("access".to_string())),),
                    ("expire_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                    ("consent_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("consent_rp_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("consent_profile_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                ])],
            ]).into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.introspect_token(&look_up_id, &"token".to_string(), &None).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_introspect_token_with_token_type() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("token_id".to_string(), Value::Int(Some(1)),),
                    ("token_name".to_string(), Value::String(Some("access".to_string())),),
                    ("expire_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                    ("consent_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("consent_rp_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("consent_profile_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                ])],
            ]).into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.introspect_token(&look_up_id, &"token".to_string(), &Some(TokenType::Access)).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_assigned_scopes() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [issued_token::Model {
                    id: Uuid::default(),
                    consent_id: Uuid::default(),
                    token_type_id: 1,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("name".to_string(), Value::String(Some("openid".to_string())),),
                ])],
            ]).into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_assigned_scopes(&"token".to_string()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_oauth_tokens() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [issued_token::Model {
                    id: Uuid::default(),
                    consent_id: Uuid::default(),
                    token_type_id: 1,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .append_exec_results([MockExecResult { last_insert_id: 1, rows_affected: 1 }])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.delete_oauth_tokens(&look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_check_access_token() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [issued_token::Model {
                    id: Uuid::default(),
                    consent_id: Uuid::default(),
                    token_type_id: 1,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.check_access_token_exists(&"token".to_string()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_check_access_token_empty() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<issued_token::Model>, ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.check_access_token_exists(&"token".to_string()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_check_refresh_token_empty() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<issued_token::Model>])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.check_refresh_token_exists(&look_up_id, &"token".to_string()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_check_refresh_token() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [issued_token::Model {
                    id: Uuid::default(),
                    consent_id: Uuid::default(),
                    token_type_id: 1,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.check_refresh_token_exists(&look_up_id, &"token".to_string()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_revoke_tokens() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [issued_token::Model {
                    id: Uuid::default(),
                    consent_id: Uuid::default(),
                    token_type_id: 1,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .append_exec_results([MockExecResult { last_insert_id: 1, rows_affected: 1 }])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.revoke_tokens(&look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_consent_key() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("key".to_string(), Value::String(Some("access".to_string())),),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_consent_key(&look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_access_token() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [(issued_token::Model {
                    id: Default::default(),
                    consent_id: Default::default(),
                    token_type_id: 0,
                    associated_refresh_token_id: Some(look_up_id),
                    token: "".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                },
                  token_type::Model {
                      id: 0,
                      name: IssuedTokenType::Access,
                  })],
            ])
            .append_exec_results([MockExecResult { last_insert_id: 1, rows_affected: 1 }])
            .append_exec_results([MockExecResult { last_insert_id: 1, rows_affected: 1 }])
            .append_exec_results([MockExecResult { last_insert_id: 1, rows_affected: 1 }])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.delete_token(&look_up_id, &"token".to_string()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_refresh_token() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [(issued_token::Model {
                    id: Default::default(),
                    consent_id: Default::default(),
                    token_type_id: 0,
                    associated_refresh_token_id: None,
                    token: "".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                },
                  token_type::Model {
                      id: 0,
                      name: IssuedTokenType::Refresh,
                  })],
            ])
            .append_exec_results([MockExecResult { last_insert_id: 1, rows_affected: 1 }])
            .append_exec_results([MockExecResult { last_insert_id: 1, rows_affected: 1 }])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.delete_token(&look_up_id, &"token".to_string()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_update_shared_claims() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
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
            .append_exec_results([MockExecResult { last_insert_id: 1, rows_affected: 1 }])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let updated_claims = UpdatedClaims {
            ids: vec![0],
            address_claims: vec![],
        };
        let res = sql_db.update_shared_claims(&Uuid::default(), &look_up_id, updated_claims).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_update_expiration() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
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
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [consent_model.clone()],
                [consent_model.clone()]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.update_expiration(Uuid::default(), look_up_id, date!(2026-01-01)).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_revoke_consent() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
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
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [consent_model.clone().into_mock_row()],
                [consent_status::Model {
                    id: 0,
                    name: sea_orm_active_enums::ConsentStatus::Accepted,
                }.into_mock_row()],
                [consent_model.clone().into_mock_row()]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.revoke_consent(&Uuid::default(), look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_consents_for_user() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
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
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_consents_for(&Uuid::default()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_save_access_history() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [access_history::Model {
                    id: 0,
                    consent_id: Uuid::default(),
                    datetime: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.save_access(&Uuid::default()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_consent() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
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
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_consent(&Uuid::default(), &look_up_id).await;
        let expected_consent = ConsentFull {
            id: Uuid::default(),
            status: ConsentStatus::Accepted,
            relying_party: RelyingPartyUserBrief {
                id: Uuid::default(),
                name: "name".to_string(),
                logo: "logo".to_string(),
            },
            created_at: date!(2026-01-01),
            expires_at: date!(2026-01-01),
            original_profile: FlatSharedProfile {
                name: Some(
                    FlatSharedProfileDetail {
                        id: 1,
                        value: ClaimValue::String("original_value".to_string()),
                        optional: true,
                    }
                ),
                ..Default::default()
            },
            access_history: vec![AccessHistory {
                date: date!(2026-01-01),
                count: 1
            }],
        };
        assert!(res.is_ok());
        assert_eq!(expected_consent, res.unwrap());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_shared_claims() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [consent::Model {
                    id: look_up_id.clone(),
                    rp_id: look_up_id.clone(),
                    user_id: look_up_id.clone(),
                    status_id: 0,
                    profile_id: look_up_id.clone(),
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
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_shared_claims(&Uuid::default(), &look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_update_credentials() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let auth_model = auth::Model {
            id: look_up_id.clone(),
            email: "email".to_string(),
            password: "pass".to_string(),
            key: "k".to_string(),
            registered: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            last_authenticated: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [auth_model.clone()],
                [auth_model.clone()]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.update_credentials(&look_up_id,
                                            &"new_email".to_string(),
                                            "password".to_string(),
                                            &"key".to_string()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_create_profile() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [category::Model {
                    id: 1,
                    name: "General".to_string(),
                }],
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                ])],
            ])
            .append_exec_results([MockExecResult { last_insert_id: 1, rows_affected: 1 }])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let new_profile = UploadProfile {
            category: ProfileCategory::General,
            details: vec![ProfileClaim {
                id: 1,
                value: ClaimValue::String("some_value".to_string()),
            }],
        };
        let res = sql_db.create_profile(&look_up_id,
                                        new_profile).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_create_profile_unknown_category() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![] as Vec<category::Model>,
            ])
            .append_query_results([
                [category::Model {
                    id: 1,
                    name: "General".to_string(),
                }],
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                ])],
            ])
            .append_exec_results([MockExecResult { last_insert_id: 1, rows_affected: 1 }])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let new_profile = UploadProfile {
            category: ProfileCategory::General,
            details: vec![ProfileClaim {
                id: 1,
                value: ClaimValue::String("some_value".to_string()),
            }],
        };
        let res = sql_db.create_profile(&look_up_id,
                                        new_profile).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_update_profile() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let profile_model = profile::Model {
            id: look_up_id.clone(),
            user_id: look_up_id.clone(),
            category_id: 0,
            created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            modified_at: None,
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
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
                    id: look_up_id.clone(),
                    profile_id: look_up_id.clone(),
                    claim_id: 0,
                    value: "value".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let new_profile = UploadProfile {
            category: ProfileCategory::General,
            details: vec![ProfileClaim {
                id: 1,
                value: ClaimValue::String("some_value".to_string()),
            }],
        };
        let res = sql_db.update_profile(&look_up_id,
                                        look_up_id,
                                        new_profile).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_update_profile_and_claims() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let profile_model = profile::Model {
            id: look_up_id.clone(),
            user_id: look_up_id.clone(),
            category_id: 0,
            created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            modified_at: None,
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [profile_model.clone().into_mock_row()],
                [category::Model {
                    id: 1,
                    name: "General".to_string(),
                }.into_mock_row()],
                [profile_model.clone().into_mock_row()],
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("claim_id".to_string(), Value::Int(Some(1))),
                    ("claim_name".to_string(), Value::String(Some("profile_name".to_string()))),
                    ("value".to_string(), Value::String(Some("value".to_string()))),
                ]),
                    BTreeMap::from([
                        ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                        ("claim_id".to_string(), Value::Int(Some(2))),
                        ("claim_name".to_string(), Value::String(Some("profile_surname".to_string()))),
                        ("value".to_string(), Value::String(Some("value".to_string()))),
                    ])],
            ])
            .append_query_results([
                vec![profile_claim::Model {
                    id: look_up_id.clone(),
                    profile_id: look_up_id.clone(),
                    claim_id: 1,
                    value: "old-value".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }]
            ])
            .append_query_results([
                vec![profile_claim::Model {
                    id: look_up_id.clone(),
                    profile_id: look_up_id.clone(),
                    claim_id: 3,
                    value: "new_value".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }]
            ])
            .append_exec_results([MockExecResult::default()])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("claim_id".to_string(), Value::Int(Some(1))),
                    ("claim_name".to_string(), Value::String(Some("profile_name".to_string()))),
                    ("value".to_string(), Value::String(Some("value3".to_string()))),
                ]),
                    BTreeMap::from([
                        ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                        ("claim_id".to_string(), Value::Int(Some(2))),
                        ("claim_name".to_string(), Value::String(Some("profile_surname".to_string()))),
                        ("value".to_string(), Value::String(Some("value2".to_string()))),
                    ])],
            ])
            .append_query_results([
                vec![profile_claim::Model {
                    id: look_up_id.clone(),
                    profile_id: look_up_id.clone(),
                    claim_id: 1,
                    value: "value1".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                },
                     profile_claim::Model {
                         id: look_up_id.clone(),
                         profile_id: look_up_id.clone(),
                         claim_id: 1,
                         value: "value".to_string(),
                         created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                         modified_at: None,
                     }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let new_profile = UploadProfile {
            category: ProfileCategory::General,
            details: vec![ProfileClaim {
                id: 1,
                value: ClaimValue::String("some_value".to_string()),
            }],
        };
        let res = sql_db.update_profile(&look_up_id,
                                        look_up_id,
                                        new_profile).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_profiles_for() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("A_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("A_user_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("A_category_id".to_string(), Value::Int(Some(2))),
                    ("A_created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("rp_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("rp_name".to_string(), Value::String(Some("name".to_string()))),
                    ("rp_logo".to_string(), Value::String(Some("logo".to_string()))),
                ])],
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("profile_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("claim_id".to_string(), Value::Int(Some(1))),
                    ("value".to_string(), Value::String(Some("value".to_string()))),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                ])],
                [BTreeMap::from([
                    ("id".to_string(), Value::Int(Some(1))),
                    ("name".to_string(), Value::String(Some("profile_name".to_string()))),
                ])],
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("name".to_string(), Value::String(Some("name".to_string()))),
                    ("logo".to_string(), Value::String(Some("logo".to_string()))),
                ])],
                [BTreeMap::from([
                    ("id".to_string(), Value::Int(Some(1))),
                    ("name".to_string(), Value::String(Some("General".to_string()))),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_profiles_for(&look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_profile() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("A_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("A_user_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("A_category_id".to_string(), Value::Int(Some(2))),
                    ("A_created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("rp_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("rp_name".to_string(), Value::String(Some("name".to_string()))),
                    ("rp_logo".to_string(), Value::String(Some("logo".to_string()))),
                ])],
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("profile_id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("claim_id".to_string(), Value::Int(Some(1))),
                    ("value".to_string(), Value::String(Some("value".to_string()))),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                ])],
                [BTreeMap::from([
                    ("id".to_string(), Value::Int(Some(1))),
                    ("name".to_string(), Value::String(Some("profile_name".to_string()))),
                ])],
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("name".to_string(), Value::String(Some("name".to_string()))),
                    ("logo".to_string(), Value::String(Some("logo".to_string()))),
                ])],
                [BTreeMap::from([
                    ("id".to_string(), Value::Int(Some(1))),
                    ("name".to_string(), Value::String(Some("General".to_string()))),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_profile(&look_up_id, &look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_client_partial_info() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("name".to_string(), Value::String(Some("name".to_string()))),
                    ("logo".to_string(), Value::String(Some("logo".to_string()))),
                    ("public_key".to_string(), Value::String(Some("key".to_string()))),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_client_partial_info(&look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_enable_otp() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [user_setting::Model {
                    id: 0,
                    user_id: look_up_id,
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: None,
                    login_history: false,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
                [user_setting::Model {
                    id: 0,
                    user_id: look_up_id,
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: None,
                    login_history: false,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.setup_otp(&look_up_id, true).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_otp_secret_not_found() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![user_setting::Model {
                    id: 0,
                    user_id: look_up_id.clone(),
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: None,
                    login_history: false,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_otp_secret(&look_up_id).await;
        assert!(res.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_otp_secret() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![user_setting::Model {
                    id: 0,
                    user_id: look_up_id.clone(),
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: Some("secret".to_string()),
                    login_history: false,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_otp_secret(&look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_save_security_codes() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![user_setting::Model {
                    id: 0,
                    user_id: look_up_id.clone(),
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: Some("secret".to_string()),
                    login_history: false,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.save_security_codes(&look_up_id, &vec!["code".to_string()]).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_login_history() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![user_setting::Model {
                    id: 0,
                    user_id: look_up_id.clone(),
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: Some("secret".to_string()),
                    login_history: true,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .append_query_results([
                vec![login_history::Model {
                    id: 1,
                    user_id: look_up_id.clone(),
                    user_agent: "Mozilla".to_string(),
                    date: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_login_history(&look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_try_record_user_history() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![user_setting::Model {
                    id: 0,
                    user_id: look_up_id.clone(),
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: Some("secret".to_string()),
                    login_history: true,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .append_query_results([
                vec![login_history::Model {
                    id: 1,
                    user_id: look_up_id.clone(),
                    user_agent: "Mozilla".to_string(),
                    date: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.try_record_login_history(&look_up_id, PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)), "Mozilla".to_string()).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_client_keys() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(look_up_id.clone()))),
                    ("secret".to_string(), Value::String(Some("secret".to_string()))),
                    ("auth_method".to_string(), Value::String(Some("client_secret_basic".to_string()))),
                    ("public_key".to_string(), Value::String(Some("key".to_string()))),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_client_keys(&look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_validate_redirect_uri_not_found() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<redirect_uri::Model>])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let client = Client {
            id: look_up_id.clone(),
            secret: "secret".to_string(),
            redirect_uri: "uri".to_string(),
        };
        let res = sql_db.validate_redirect_url(&client).await;
        assert!(res.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_validate_redirect_uri() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [redirect_uri::Model {
                    id: 0,
                    rp_id: Default::default(),
                    uri: "uri".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let client = Client {
            id: look_up_id.clone(),
            secret: "secret".to_string(),
            redirect_uri: "uri".to_string(),
        };
        let res = sql_db.validate_redirect_url(&client).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_registered_scopes() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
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
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_registered_scopes(&look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_granted_scopes() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("value".to_string(), Value::String(Some("value".to_string()))),
                    ("original_value".to_string(), Value::String(Some("original_value".to_string()))),
                    ("claim_id".to_string(), Value::Int(Some(1))),
                    ("claim_name".to_string(), Value::String(Some("profile_name".to_string()))),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_granted_scopes(&look_up_id).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_save_oauth_tokens() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [token_type::Model {
                    id: 0,
                    name: IssuedTokenType::Access,
                }],
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("consent_id".to_string(), Value::Uuid(Some(Uuid::default()))),
                    ("token_type_id".to_string(), Value::Int(Some(1))),
                    ("token".to_string(), Value::String(Some("token".to_string()))),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                    ("expire_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                ])],
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Int(Some(1))),
                    ("name".to_string(), Value::String(Some("refresh".to_string()))),
                    ("token_type_id".to_string(), Value::Int(Some(1))),
                    ("token".to_string(), Value::String(Some("token".to_string()))),
                    ("created_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                    ("expire_at".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                ])],
            ])
            .append_query_results([
                [issued_token::Model {
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    token_type_id: 0,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .append_query_results([
                [shared_profile_claims::Model {
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    claim_id: 0,
                    status_id: 0,
                    value: "".to_string(),
                    original_value: "".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }],
            ])
            .append_query_results([
                [issued_token_claim::Model {
                    id: 0,
                    issued_token_id: look_up_id.clone(),
                    shared_profile_claim_id: look_up_id.clone(),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.save_oauth_tokens(&look_up_id, "access".to_string(),
                                           "refresh".to_string(), &(vec![ScopeType::AuthTime].into_iter().collect())).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_create_consent() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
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
        let sql_db = SQLDb::new(conn);
        let new_consent = Consent {
            rp_id: look_up_id.clone(),
            key: "key".to_string(),
            profile_id: look_up_id.clone(),
            scopes: vec![AcceptedScope {
                scope_type_id: 1,
                scope_type: ScopeType::Profile(ClaimName::Name),
                value: "value".to_string(),
                original_value: "original_value".to_string(),
            }]
        };
        let res = sql_db.create_consent(&look_up_id, &new_consent).await;
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_profile_id_from_consent() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_profile_id_from_consent(&look_up_id).await;
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), Uuid::default());
        Ok(())
    }

    #[actix_web::test]
    async fn test_check_consent_exists() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.check_consent_exists(&look_up_id, &look_up_id).await;
        assert!(res.is_ok());
        assert!(res.unwrap());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_tokens() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [issued_token::Model {
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    token_type_id: 0,
                    associated_refresh_token_id: Some(look_up_id.clone()),
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
                [issued_token::Model {
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    token_type_id: 0,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_tokens(&look_up_id).await;
        assert!(res.is_ok());
        assert!(res.unwrap().is_some());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_no_tokens() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [issued_token::Model {
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    token_type_id: 0,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_tokens(&look_up_id).await;
        assert!(res.is_ok());
        assert!(res.unwrap().is_none());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_scope_ids() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [
                    scope::Model {
                        id: 1,
                        name: ScopeTypeSeaOrm::OpenId
                    },
                    scope::Model {
                        id: 3,
                        name: ScopeTypeSeaOrm::ProfileName
                    },
                    scope::Model {
                        id: 4,
                        name: ScopeTypeSeaOrm::ProfileSurname
                    },
                    scope::Model {
                        id: 5,
                        name: ScopeTypeSeaOrm::ProfileTitle
                    },
                    scope::Model {
                        id: 6,
                        name: ScopeTypeSeaOrm::AuthTime
                    },
                    scope::Model {
                        id: 2,
                        name: ScopeTypeSeaOrm::ProfilePhoto
                    },
                    scope::Model {
                        id: 7,
                        name: ScopeTypeSeaOrm::ProfileOccupation
                    },
                    scope::Model {
                        id: 8,
                        name: ScopeTypeSeaOrm::ProfileDateOfBirth
                    },
                    scope::Model {
                        id: 9,
                        name: ScopeTypeSeaOrm::ProfileCompany
                    },
                    scope::Model {
                        id: 10,
                        name: ScopeTypeSeaOrm::ProfileEmail
                    },
                    scope::Model {
                        id: 11,
                        name: ScopeTypeSeaOrm::ProfilePhone
                    },
                    scope::Model {
                        id: 12,
                        name: ScopeTypeSeaOrm::ProfileUsername
                    },
                    scope::Model {
                        id: 13,
                        name: ScopeTypeSeaOrm::ProfileGender
                    },
                    scope::Model {
                        id: 14,
                        name: ScopeTypeSeaOrm::ProfileAddress
                    },
                ]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_scope_ids().await;
        let expected = ProfileScopeIds {
            name: 3,
            openid: 1,
            auth_time: 6,
            title: 5,
            surname: 4,
            photo: 2,
            occupation: 7,
            date_of_birth: 8,
            company: 9,
            email: 10,
            phone: 11,
            username: 12,
            gender: 13,
            address: 14,
        };
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), expected);
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_last_auth() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [
                    consent::Model {
                        id: look_up_id,
                        rp_id: look_up_id,
                        user_id: look_up_id,
                        status_id: 1,
                        profile_id: look_up_id,
                        key: "key".to_string(),
                        expire_at: date!(2026-01-01),
                        created_at: date!(2026-01-01),
                    }
                ]
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
                ])],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_last_auth(&look_up_id).await;
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)));
        Ok(())
    }
}