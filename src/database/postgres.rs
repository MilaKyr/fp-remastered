use std::collections::HashMap;
use std::str::FromStr;
use sea_orm::{ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, ActiveValue, IntoActiveModel, ActiveModelTrait, LoaderTrait, QuerySelect, EntityLoaderTrait, ModelTrait};
use time::ext::NumericalDuration;
use time::PrimitiveDateTime;
use uuid::Uuid;
use crate::data_models::{AcceptedScope, Client, Consent, NewProfile, Profile, ProfileCategory, ProfileDetail, ScopeName, User};
use crate::errors::DatabaseError;
use crate::entity::*;
use crate::entity::prelude::{RedirectUri, RelyingParty, RpClaims, SharedProfile, Users};
use crate::database::utils::get_time;

#[derive(Debug, Clone)]
pub struct SQLDb {
    conn: DatabaseConnection
}

impl SQLDb {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn get_user(&self, user_id: &Uuid) -> Result<User, DatabaseError> {
        let user_model_op = Users::find_by_id(user_id.clone()).one(&self.conn).await?;
        match user_model_op {
            Some(user_model) => Ok(user_model.into()),
            None => Err(DatabaseError::NotFound(format!("{}", user_id.to_string())))
        }
    }
    
    pub async fn delete_user(&self, user_id: Uuid) -> Result<(), DatabaseError> {
        let user_model_op = Users::find_by_id(user_id.clone()).one(&self.conn).await?;
        match user_model_op {
            Some(user_model) => {
                let _ = user_model.cascade_delete(&self.conn).await?;
                Ok(())
            },
            None => Err(DatabaseError::NotFound(format!("{}", user_id.to_string())))
        }
    }

    pub async fn update_user(&self, user: User) -> Result<User, DatabaseError> {
        if let Some(db_user) = Users::find_by_id(user.id).one(&self.conn).await? {
            let mut active_user: users::ActiveModel = db_user.into();
            active_user.name = ActiveValue::Set(user.name.clone());
            active_user.surname = ActiveValue::Set(user.surname.clone());
            let now_odt = time::OffsetDateTime::now_utc();
            let now_pdt = PrimitiveDateTime::new(now_odt.date(), now_odt.time());
            active_user.modified_at = ActiveValue::Set(Some(now_pdt));
            let updated_user_model: users::Model = active_user.update(&self.conn).await?;
            return Ok(updated_user_model.into())
        }
        Err(DatabaseError::NotFound(format!("{}", user.id.to_string())))
    }

    pub async fn validate_client(&self, client: &Client) -> Result<(), DatabaseError> {
        let client_id = client.id();
        let rp: Option<relying_party::Model> = RelyingParty::find_by_id(client_id.clone()).one(&self.conn).await?;
        if rp.is_some() {
            return Ok(())
        }
        Err(DatabaseError::NotFound(client.id().to_string()))
    }

    pub async fn validate_redirect_url(&self, client: &Client) -> Result<(), DatabaseError> {
        let client_id = client.id();
        let rp_uri: Option<redirect_uri::Model> = RedirectUri::find()
            .filter(
                Condition::all()
                    .add(redirect_uri::Column::RpId.eq(client_id.clone()))
                    .add(redirect_uri::Column::Uri.eq(client.redirect_uri.clone()))
            )
            .one(&self.conn)
            .await?;
        if rp_uri.is_some() {
            return Ok(());
        }
        Err(DatabaseError::NotFound("URL".to_string()))
    }

    pub async fn get_client_key(&self, client: &Client) -> Result<String, DatabaseError> {
        let client_id = client.id();
        let model_op: Option<relying_party::Model> = RelyingParty::find_by_id(client_id.clone())
            .one(&self.conn)
            .await?;
        let model = model_op.ok_or(DatabaseError::NotFound("Client".to_string()))?;
        Ok(model.public_key)
    }

    pub async fn get_scope(&self, client: &Client) -> Result<Vec<(i32, String, String, bool)>, DatabaseError> {
        let client_id = client.id();
        let mut results = vec![];
        let scopes = RpClaims::find()
            .filter(rp_claims::Column::RpId.eq(client_id.to_string()))
            .all(&self.conn)
            .await?;
        let claims = claims::Entity::find().all(&self.conn).await?;
        let mut claims_hm = HashMap::new();
        for claim in claims.iter() {
            claims_hm.insert(claim.id, claim.clone());
        }

        for rp_claims in scopes.iter() {
            let claim = claims_hm.get(&rp_claims.claim_id).ok_or(DatabaseError::NotFound("Scope".to_string()))?;
            results.push((claim.id, claim.name.clone(), rp_claims.purpose.clone(), rp_claims.optional));
        }
        Ok(results)
    }

    pub async fn get_available_scopes(&self, consent_id: &Uuid) -> Result<Vec<AcceptedScope>, DatabaseError> {
        let mut results = vec![];
        let result = SharedProfile::find()
            .filter(shared_profile::Column::ConsentId.eq(consent_id.clone()))
            .all(&self.conn)
            .await?;
        let claims = claims::Entity::find().all(&self.conn).await?;
        let mut claims_hm = HashMap::new();
        for claim in claims.iter() {
            claims_hm.insert(claim.id, claim.name.clone());
        }
        for shared_profile_scope in result.iter() {
            let scope_name_str = claims_hm.get(&shared_profile_scope.claim_id)
                .ok_or(DatabaseError::NotFound(shared_profile_scope.claim_id.to_string()))?;
            let scope_name = ScopeName::from_str(scope_name_str)
                .map_err(|_| DatabaseError::NotFound(shared_profile_scope.claim_id.to_string()))?;
            results.push(AcceptedScope {
                id: shared_profile_scope.claim_id.clone(),
                name: scope_name,
                value: shared_profile_scope.value.clone(),
            });
        }
        Ok(results)
    }

    pub async fn save_tokens(&self, consent_id: &Uuid, access_token: String, refresh_token: String) -> Result<(), DatabaseError> {
        let time = get_time();
        let expire_at = time.checked_add(30.days()).unwrap();
        let model = access_token::ActiveModel {
            id: ActiveValue::NotSet,
            consent_id: ActiveValue::Set(consent_id.clone()),
            token: ActiveValue::Set(access_token),
            created_at: ActiveValue::Set(time),
            expired: ActiveValue::Set(false),
            expire_at: ActiveValue::Set(expire_at),
            };
        let access_model_row = access_token::Entity::insert(model).exec_with_returning(&self.conn).await?;
        let refresh_model = refresh_token::ActiveModel::builder()
            .set_token(refresh_token)
            .set_access_token(access_model_row.into_active_model());
        refresh_model.save(&self.conn).await?;
        Ok(())
    }

    pub async fn create_consent(&self, consent: &Consent) -> Result<Uuid, DatabaseError> {
        let time = get_time();
        let expire_at = time.checked_add(30.days()).unwrap();
        let accepted = consent_status::Entity::find()
            .filter(consent_status::Column::Name.eq("accepted".to_string())).one(&self.conn).await?
            .ok_or(DatabaseError::NotFound("Accepted consent status".to_string()))?;
        let consent_active = consent::ActiveModel {
            id: ActiveValue::NotSet,
            rp_id: ActiveValue::Set(consent.rp_id),
            profile_id: ActiveValue::Set(consent.profile_id),
            status_id: ActiveValue::Set(accepted.id),
            expired: ActiveValue::Set(false),
            expire_at: ActiveValue::Set(expire_at),
            created_at: ActiveValue::Set(time),
        };
        let ids = consent::Entity::insert(consent_active).exec_with_returning_keys(&self.conn).await?;
        if ids.len() != 1 {
            return Err(DatabaseError::FailedQuery("create consent".to_string()));
        }
        let consent_id = ids[0];
        for sc in consent.scopes.iter() {
            let scope_active = shared_profile::ActiveModel {
                id: ActiveValue::NotSet,
                consent_id: ActiveValue::Set(consent_id.clone()),
                claim_id: ActiveValue::Set(sc.id.clone()),
                value: ActiveValue::Set(sc.value.clone()),
                created_at: ActiveValue::Set(time),
                modified_at: Default::default(),
            };
            scope_active.save(&self.conn).await?;
        }
        Ok(consent_id)
    }

    pub async fn login_user(&self, email: &String) -> Result<(Uuid, String, String),DatabaseError> {
        let auth_model = auth::Entity::find().filter(auth::Column::Email.eq(email)).one(&self.conn).await?
            .ok_or(DatabaseError::NotFound(email.to_string()))?;
        let user = users::Entity::find().filter(users::Column::AuthId.eq(auth_model.id)).one(&self.conn)
            .await?.ok_or(DatabaseError::NotFound(email.to_string()))?;
        Ok((user.id, auth_model.password, auth_model.key))
    }

    pub async fn register_user(&self, email: &String, name: &String, surname: &String, password: String, protected_symmetric_key: String) -> Result<Uuid, DatabaseError> {
        let auth_active_model = auth::ActiveModel {
           id: ActiveValue::NotSet,
           email: ActiveValue::Set(email.clone()),
           password: ActiveValue::Set(password.clone()),
           key: ActiveValue::Set(protected_symmetric_key.clone()),
        };
        let auth_model = auth::Entity::insert(auth_active_model).exec_with_returning(&self.conn).await?;
        let user_active_model = users::ActiveModel {
            id: ActiveValue::NotSet,
            auth_id: ActiveValue::Set(auth_model.id.clone()),
            name: ActiveValue::Set(name.clone()),
            surname: ActiveValue::Set(surname.clone()),
            created_at: ActiveValue::Set(get_time()),
            ..Default::default()
        };
        let user_model = users::Entity::insert(user_active_model).exec_with_returning(&self.conn).await?;
        Ok(user_model.id)
    }

    pub async fn get_profile_id_from_consent(&self, consent_id: &Uuid) -> Result<Uuid, DatabaseError> {
        let consent: consent::Model =  consent::Entity::find_by_id(consent_id.clone())
            .one(&self.conn).await?.ok_or(DatabaseError::NotFound(consent_id.to_string()))?;
        Ok(consent.profile_id)
    }

    pub async fn check_consent_exists(&self, consent_id: &Uuid) -> Result<bool, DatabaseError> {
        consent::Entity::find_by_id(consent_id.clone()).exists(&self.conn).await.map_err(DatabaseError::from)
    }

    pub async fn user_exists(&self, user_id: &Uuid) -> Result<bool, DatabaseError> {
        users::Entity::find_by_id(user_id.clone()).exists(&self.conn).await.map_err(DatabaseError::from)
    }

    pub async fn delete_profile(&self, profile_id: Uuid) -> Result<(), DatabaseError> {
        let profile_model_op = profile::Entity::find_by_id(profile_id).one(&self.conn).await?;
        match profile_model_op {
            Some(profile_model) => {
                let _ = profile_model.cascade_delete(&self.conn).await?;
                Ok(())
            },
            None => Err(DatabaseError::NotFound("Profile".to_string()))
        }
    }

    pub async fn get_profiles_for(&self, user_id: &Uuid) -> Result<Vec<Profile>, DatabaseError> {
        let claim_models: Vec<(i32, String)> = claims::Entity::find().select_only().column(claims::Column::Id).column(claims::Column::Name).into_tuple().all(&self.conn).await?;
        let claim_names: HashMap<i32, String> = claim_models.into_iter().collect();
        let profile_models = profile::Entity::load().filter(profile::Column::UserId.eq(user_id.clone()))
            .all(&self.conn).await?;
        let profiles_claims = profile_models.load_many(profile_claim::Entity, &self.conn).await?;
        let profile_categories= profile_models.load_one(category::Entity, &self.conn).await?;
        let mut profiles = vec![];
        let n = profile_models.len();
        let mut details = vec![vec![]; n];
        for i in 0..n {
            let profile_claims = &profiles_claims[i];
            let mut profile_details = vec![];
            for profile_claim in profile_claims.iter() {
                if let Some(claim_name) = claim_names.get(&profile_claim.claim_id) {
                    profile_details.push(
                        ProfileDetail::try_from((profile_claim, claim_name))
                            .map_err(|_| DatabaseError::FailedQuery("profile claim matching".to_string()))?
                    )
                }
            }
            details.push(profile_details);
        }
        for i in 0..n {
            let profile_category_model = profile_categories[i].clone().ok_or(DatabaseError::NotFound("profile category".to_string()))?;
            let profile_category = ProfileCategory::from_str(&profile_category_model.name)
                .map_err(|_| DatabaseError::FailedQuery("profile category matching".to_string()))?;
            let profile = Profile {
                id: profile_models[i].id.clone(),
                user_id: profile_models[i].user_id.clone(),
                category: profile_category,
                details: details[i].clone()
            };
            profiles.push(profile);
        }
        Ok(profiles)
    }

    pub async fn get_profile(&self, profile_id: &Uuid) -> Result<Profile, DatabaseError> {
        let profile_model = profile::Entity::load()
            .filter_by_id(profile_id.clone())
            .with(category::Entity)
            .with((profile_claim::Entity, claims::Entity))
            .one(&self.conn).await?
            .ok_or(DatabaseError::NotFound(format!("Profile {}", profile_id.to_string())))?;
        println!("{profile_model:?}");
        Profile::try_from(profile_model)
    }

    pub async fn update_profile(&self, profile: Profile) -> Result<Profile, DatabaseError> {
        let time = get_time();
        let profile_model = profile::Entity::find_by_id(profile.id.clone()).one(&self.conn).await?
            .ok_or(DatabaseError::NotFound(format!("Profile {}", profile.id.to_string())))?;
        let category_id = profile_model.category_id;
        let profile_claims = profile_claim::Entity::find()
            .filter(profile_claim::Column::ProfileId.eq(profile_model.id.clone())).all(&self.conn).await?;
        let mut active_profile: profile::ActiveModel = profile_model.into();
        let new_category = category::Entity::find().filter(category::Column::Name.eq(profile.category.to_string())).one(&self.conn).await?
            .ok_or(DatabaseError::NotFound(format!("Unknown category {}", profile.category.to_string())))?;
        if category_id != new_category.id {
            active_profile.category_id = ActiveValue::Set(new_category.id);
        }
        // delete and update profile claims
        let new_profile_claims = profile.get_details_dict();
        for profile_claim in profile_claims.into_iter() {
            match new_profile_claims.get(&profile_claim.claim_id) {
                Some(new_profile_claim_value) =>
                    {
                        let mut profile_claim_active: profile_claim::ActiveModel = profile_claim.into();
                        profile_claim_active.value = ActiveValue::Set(new_profile_claim_value.clone());
                        profile_claim_active.modified_at = ActiveValue::Set(Some(time.clone()));
                        profile_claim_active.update(&self.conn).await?;

                    },
                None => { profile_claim.delete(&self.conn).await?; }
            }
        }

        active_profile.modified_at = ActiveValue::Set(Some(time));
        active_profile.update(&self.conn).await?;
        Ok(profile)
    }

    pub async fn create_profile(&self, new_profile: NewProfile) -> Result<Profile, DatabaseError> {
        let category_op = category::Entity::find()
            .filter(category::Column::Name.eq(new_profile.category.to_string())).one(&self.conn).await?;
        let category_id = match category_op {
            Some(category) => category.id,
            None => {
                let new_category = category::ActiveModel {
                    id: ActiveValue::NotSet,
                    name: ActiveValue::Set(new_profile.category.to_string()),
                };
                let category_model = category::Entity::insert(new_category).exec_with_returning(&self.conn).await?;
                category_model.id
            }
        };

        let profile = profile::ActiveModel {
            id: ActiveValue::NotSet,
            user_id: ActiveValue::Set(new_profile.user_id.clone()),
            category_id: ActiveValue::Set(category_id),
            created_at: ActiveValue::Set(get_time()),
            modified_at: ActiveValue::Set(None),
        };

        let res = profile.save(&self.conn).await?;
        let profile_id = res.id.unwrap();
        let profile = Profile::from_new_profile(new_profile, profile_id);
        Ok(profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_orm::{DatabaseBackend, MockDatabase};
    use crate::database::SQLDb;
    use crate::entity::sea_orm_active_enums::{OidcAuthMethod, TokenType};
    use crate::entity::users;

    #[actix_web::test]
    async fn test_find_user() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let time = get_time();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![users::Model {
                    id: look_up_id.clone(),
                    auth_id: Uuid::default(),
                    photo: None,
                    name: "".to_string(),
                    surname: "".to_string(),
                    created_at: time.clone(),
                    modified_at: None,
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let result = sql_db.get_user(&look_up_id).await?;
        let expected = users::Model {
            id: look_up_id,
            auth_id: Uuid::default(),
            photo: None,
            name: "".to_string(),
            surname: "".to_string(),
            created_at: time.clone(),
            modified_at: None,
        };
        assert_eq!(result, expected.into());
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
    async fn test_user_not_found() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<users::Model>])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.get_user(&look_up_id).await.is_err());
        Ok(())
    }

    // #[actix_web::test]
    // async fn test_delete_user() -> Result<(), DatabaseError> {
    //     let look_up_id = Uuid::new_v4();
    //     let conn = MockDatabase::new(DatabaseBackend::Postgres)
    //         .append_query_results([
    //            vec![users::Model{
    //                id: Default::default(),
    //                auth_id: None,
    //                photo: None,
    //                name: "".to_string(),
    //                surname: "".to_string(),
    //                created_at: get_time(),
    //                modified_at: None,
    //            }]
    //         ])
    //         .append_query_results([vec![users::Model{
    //             id: Default::default(),
    //             auth_id: None,
    //             photo: None,
    //             name: "".to_string(),
    //             surname: "".to_string(),
    //             created_at: get_time(),
    //             modified_at: None,
    //         }]])
    //         .append_exec_results([MockExecResult{ last_insert_id: 0, rows_affected: 2 }])
    //
    //         .into_connection();
    //     let sql_db = SQLDb::new(conn);
    //     let res = sql_db.delete_user(look_up_id).await;
    //     println!("{res:?}");
    //     assert!(res.is_ok());
    //     Ok(())
    // }

    #[actix_web::test]
    async fn test_delete_user_fails() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.delete_user(look_up_id).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_unknown_user_fails() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<users::Model>]).into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.delete_user(look_up_id).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_update_user() -> Result<(), DatabaseError> {
        let user = User {
            id: Default::default(),
            name: "New Name".to_string(),
            surname: "New Surname".to_string(),
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![users::Model {
                    id: Default::default(),
                    auth_id: Uuid::default(),
                    photo: None,
                    name: "Old Name".to_string(),
                    surname: "Old surname".to_string(),
                    created_at: get_time(),
                    modified_at: None,
                }]
            ])
            .append_query_results([
                vec![users::Model {
                    id: Default::default(),
                    auth_id: Uuid::default(),
                    photo: None,
                    name: "New Name".to_string(),
                    surname: "New Surname".to_string(),
                    created_at: get_time(),
                    modified_at: None,
                }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.update_user(user.clone()).await;
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), user);
        Ok(())
    }

    #[actix_web::test]
    async fn test_update_unknown_user() -> Result<(), DatabaseError> {
        let user = User::default();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<users::Model>]).into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.update_user(user).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_update_user_fails() -> Result<(), DatabaseError> {
        let user = User::default();
        let conn = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.update_user(user).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_validate_client() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let client = Client {
            id: look_up_id,
            secret: "secret".to_string(),
            redirect_uri: "redirect".to_string(),
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![relying_party::Model {
                    id: look_up_id.clone(),
                    status_id: 1,
                    name: "".to_string(),
                    logo_binary: vec![],
                    secret: "".to_string(),
                    public_key: "".to_string(),
                    auth_method: OidcAuthMethod::ClientSecretBasic,
                    token_type: TokenType::Bearer,
                    contact_email: "".to_string(),
                    created_at: get_time(),
                    modified_at: None,
                }],
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.validate_client(&client).await.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_validate_client_fails() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let client = Client {
            id: look_up_id,
            secret: "secret".to_string(),
            redirect_uri: "redirect".to_string(),
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.validate_client(&client).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_validate_unknown_client() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let client = Client {
            id: look_up_id,
            secret: "secret".to_string(),
            redirect_uri: "redirect".to_string(),
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<relying_party::Model>])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.validate_client(&client).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_validate_redirect_url_fails()-> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let client = Client {
            id: look_up_id,
            secret: "secret".to_string(),
            redirect_uri: "redirect".to_string(),
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.validate_redirect_url(&client).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_validate_redirect_not_found()-> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let client = Client {
            id: look_up_id,
            secret: "secret".to_string(),
            redirect_uri: "redirect".to_string(),
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<redirect_uri::Model>])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.validate_redirect_url(&client).await;
        assert!(res.is_err());
        let error = res.unwrap_err();
        assert_eq!(error.to_string(), "URL not found".to_string());
        Ok(())
    }
    #[actix_web::test]
    async fn test_validate_redirect_url()-> Result<(), DatabaseError> {
        let client = Client::default();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![redirect_uri::Model {
                    id: 1,
                    rp_id: Uuid::default(),
                    uri: "some_uri".to_string(),
                    created_at: get_time(),
                    modified_at: None,
                }],
            ]).into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.validate_redirect_url(&client).await.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_client_key()-> Result<(), DatabaseError> {
        let client = Client::default();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![relying_party::Model {
                    id: Uuid::default(),
                    status_id: 1,
                    name: "".to_string(),
                    logo_binary: vec![],
                    secret: "".to_string(),
                    public_key: "".to_string(),
                    auth_method: OidcAuthMethod::ClientSecretBasic,
                    token_type: TokenType::Bearer,
                    created_at: get_time(),
                    modified_at: None,
                    contact_email: "".to_string(),
                }],
            ]).into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.get_client_key(&client).await.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_client_key_fails()-> Result<(), DatabaseError> {
        let client = Client::default();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.get_client_key(&client).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_scope() -> Result<(), DatabaseError> {
        let client = Client::default();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![rp_claims::Model {
                        id: 1,
                        rp_id: client.id.clone(),
                        claim_id: 2,
                        optional: false,
                        purpose: "purpose 1".to_string(),
                        created_at: get_time(),
                        modified_at: None,
                    },
                     rp_claims::Model {
                         id: 3,
                         rp_id: client.id.clone(),
                         claim_id: 4,
                         optional: true,
                         purpose: "purpose 2".to_string(),
                         created_at: get_time(),
                         modified_at: None,
                     }]])
            .append_query_results([
                vec![claims::Model {
                        id: 2,
                        name: "claim_2".to_string()
                     },
                     claims::Model {
                         id: 4,
                         name: "claim_4".to_string()
                     }],
            ]).into_connection();
        let sql_db = SQLDb::new(conn);
        let expected = vec![
            (2, "claim_2".to_string(), "purpose 1".to_string(), false),
            (4, "claim_4".to_string(), "purpose 2".to_string(), true),
        ];
        let res = sql_db.get_scope(&client).await;
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), expected);

        Ok(())
    }

    #[actix_web::test]
    async fn test_get_scope_fails() -> Result<(), DatabaseError> {
        let client = Client::default();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.get_scope(&client).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_available_scopes() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![shared_profile::Model {
                    id: Uuid::default(),
                    consent_id: Uuid::default(),
                    claim_id: 2,
                    value: "12345678".to_string(),
                    created_at: get_time(),
                    modified_at: Some(get_time()),
                }]])
            .append_query_results([
                vec![claims::Model {
                    id: 2,
                    name: "phone".to_string()
                },
                     claims::Model {
                         id: 4,
                         name: "email".to_string()
                     }],
            ]).into_connection();
        let sql_db = SQLDb::new(conn);
        let expected = vec![AcceptedScope{
            id: 2,
            name: ScopeName::Phone,
            value: "12345678".to_string(),
        }];
        let res = sql_db.get_available_scopes(&Uuid::default()).await;
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), expected);
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_available_scopes_fails() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.get_available_scopes(&Uuid::default()).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_save_tokens() -> Result<(), DatabaseError> {
        let access_token = "access".to_string();
        let refresh_token = "access".to_string();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![access_token::Model{
                    id: 0,
                    consent_id: Uuid::default(),
                    token: "token".to_string(),
                    created_at: get_time(),
                    expired: false,
                    expire_at: get_time(),
                }]
            ])
            .append_query_results([
                vec![refresh_token::Model{
                    id: 0,
                    access_token_id: 0,
                    token: "token".to_string(),
                    used: false,
                }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.save_tokens(&Uuid::default(), access_token, refresh_token).await.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_save_tokens_fails() -> Result<(), DatabaseError> {
        let access_token = "access".to_string();
        let refresh_token = "access".to_string();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.save_tokens(&Uuid::default(), access_token, refresh_token).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_create_consent() -> Result<(), DatabaseError> {
        let consent_id = Uuid::new_v4();
        let consent = Consent {
            rp_id: Uuid::default(),
            profile_id: Uuid::default(),
            scopes: vec![AcceptedScope::default()],
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![consent_status::Model {
                    id: 1,
                    name: "accepted".to_string()
                }]
            ])
            .append_query_results([vec![
                consent::Model {
                    id: consent_id.clone(),
                    rp_id: Uuid::default(),
                    profile_id: Uuid::default(),
                    status_id: 1,
                    expired: false,
                    expire_at: get_time(),
                    created_at: get_time(),
                }
            ]])
            .append_query_results([vec![
                shared_profile::Model {
                    id: Default::default(),
                    consent_id: Uuid::default(),
                    claim_id: 0,
                    value: "value".to_string(),
                    created_at: get_time(),
                    modified_at: None,
                }
            ]])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.create_consent(&consent).await;
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), consent_id);
        Ok(())
    }

    #[actix_web::test]
    async fn test_create_consent_fails() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![consent_status::Model {
                    id: 1,
                    name: "accepted".to_string()
                }]
            ])
            .append_query_results([vec![] as Vec<consent::Model>])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let consent = Consent { rp_id: Uuid::default(), profile_id: Uuid::default(), scopes: vec![], };
        assert!(sql_db.create_consent(&consent).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_login_user() -> Result<(), DatabaseError> {
        let user_id = Uuid::new_v4();
        let email = "user@example.com".to_string();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![auth::Model {
                    id: Uuid::default(),
                    email: email.clone(),
                    password: "password".to_string(),
                    key: "secret_key".to_string(),
                }]
            ])
            .append_query_results([
                vec![users::Model {
                    id: user_id.clone(),
                    auth_id: Uuid::default(),
                    photo: None,
                    name: "John".to_string(),
                    surname: "Doe".to_string(),
                    created_at: get_time(),
                    modified_at: None,
                }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let expected = (user_id, "password".to_string(), "secret_key".to_string());
        let logged_user = sql_db.login_user(&email).await;
        assert!(logged_user.is_ok());
        assert_eq!(logged_user.unwrap(), expected);
        Ok(())
    }

    #[actix_web::test]
    async fn test_login_user_fails() -> Result<(), DatabaseError> {
        let email = "user@example.com".to_string();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.login_user(&email).await.is_err());
        Ok(())
    }


    #[actix_web::test]
    async fn test_register_user() -> Result<(), DatabaseError> {
        let user_name = "John".to_string();
        let user_surname = "Doe".to_string();
        let user_password = "password".to_string();
        let user_key = "secret_key".to_string();
        let email = "user@example.com".to_string();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![auth::Model {
                    id: Uuid::default(),
                    email: email.clone(),
                    password: user_password.clone(),
                    key: user_key.clone(),
                }]
            ])
            .append_query_results([
                vec![users::Model {
                    id: Uuid::default(),
                    auth_id: Uuid::default(),
                    photo: None,
                    name: user_name.clone(),
                    surname: user_surname.clone(),
                    created_at: get_time(),
                    modified_at: None,
                }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.register_user(&email, &user_name, &user_surname, user_password, user_key).await.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_register_user_fails() -> Result<(), DatabaseError> {
        let user_name = "John".to_string();
        let user_surname = "Doe".to_string();
        let user_password = "password".to_string();
        let user_key = "secret_key".to_string();
        let email = "user@example.com".to_string();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.register_user(&email, &user_name, &user_surname, user_password, user_key).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_profile_id_from_consent() -> Result<(), DatabaseError> {
        let profile_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![consent::Model {
                    id: Uuid::default(),
                    rp_id: Uuid::default(),
                    profile_id: profile_id.clone(),
                    status_id: 1,
                    expired: false,
                    expire_at: get_time(),
                    created_at: get_time(),
                }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_profile_id_from_consent(&Uuid::default()).await;
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), profile_id);
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_profile_id_from_consent_fails() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.get_profile_id_from_consent(&Uuid::default()).await.is_err());
        Ok(())
    }


    #[actix_web::test]
    async fn test_check_consent_exists() -> Result<(), DatabaseError> {
        let profile_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![consent::Model {
                    id: Uuid::default(),
                    rp_id: Uuid::default(),
                    profile_id: profile_id.clone(),
                    status_id: 1,
                    expired: false,
                    expire_at: get_time(),
                    created_at: get_time(),
                }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.check_consent_exists(&Uuid::default()).await;
        assert!(res.is_ok());
        assert!(res.unwrap());
        Ok(())
    }

    #[actix_web::test]
    async fn test_check_consent_not_exists() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<consent::Model>])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.check_consent_exists(&Uuid::default()).await;
        assert!(res.is_ok());
        assert!(!res.unwrap());
        Ok(())
    }


    #[actix_web::test]
    async fn test_user_exists() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![users::Model {
                    id: Uuid::default(),
                    auth_id: Uuid::default(),
                    photo: None,
                    name: "".to_string(),
                    surname: "".to_string(),
                    created_at: get_time(),
                    modified_at: None,
                }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.user_exists(&Uuid::default()).await;
        assert!(res.is_ok());
        assert!(res.unwrap());
        Ok(())
    }

    #[actix_web::test]
    async fn test_user_not_exists() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![] as Vec<users::Model>])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.user_exists(&Uuid::default()).await;
        assert!(res.is_ok());
        assert!(!res.unwrap());
        Ok(())
    }
}

