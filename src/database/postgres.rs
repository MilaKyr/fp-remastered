use std::collections::HashMap;
use sea_orm::{ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
              NotSet, ActiveValue, IntoActiveModel, ActiveModelTrait};
use time::ext::NumericalDuration;
use time::PrimitiveDateTime;
use uuid::Uuid;
use crate::data_models::{AcceptedScope, Client, Consent, ScopeName};
use crate::errors::DatabaseError;
use crate::entity::*;
use crate::entity::prelude::{RedirectUri, RelyingParty, RpClaims, SharedProfile};

#[derive(Debug, Clone)]
pub struct SQLDb {
    conn: DatabaseConnection
}

impl SQLDb {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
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
            let claim = claims_hm.get(&rp_claims.claim_id.unwrap()).ok_or(DatabaseError::NotFound("Scope".to_string()))?;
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
            results.push(AcceptedScope {
                id: shared_profile_scope.claim_id.clone(),
                name: ScopeName::decode(claims_hm.get(&shared_profile_scope.claim_id).unwrap()),
                value: shared_profile_scope.value.clone(),
            });
        }
        Ok(results)
    }

    pub async fn save_tokens(&self, consent_id: &Uuid, access_token: String, refresh_token: String) -> Result<(), DatabaseError> {
        let now_odt = time::OffsetDateTime::now_utc();
        let now_pdt = PrimitiveDateTime::new(now_odt.date(), now_odt.time());
        let expire_at = now_pdt.checked_add(30.days()).unwrap();
        let model = access_token::ActiveModel {
            id: NotSet,
            consent_id: ActiveValue::Set(Some(consent_id.clone())),
            token: ActiveValue::Set(access_token),
            created_at: ActiveValue::Set(now_pdt),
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
        let now_odt = time::OffsetDateTime::now_utc();
        let now_pdt = PrimitiveDateTime::new(now_odt.date(), now_odt.time());
        let expire_at = now_pdt.checked_add(30.days()).unwrap();
        let consent_active = consent::ActiveModel {
            id: NotSet,
            rp_id: ActiveValue::Set(Some(consent.rp_id)),
            profile_id: ActiveValue::Set(Some(consent.profile_id)),
            status_id: ActiveValue::Set(Some(1)),
            expired: ActiveValue::Set(false),
            expire_at: ActiveValue::Set(expire_at),
            created_at: ActiveValue::Set(now_pdt),
        };
        let model = consent::Entity::insert(consent_active).exec_with_returning(&self.conn).await?;
        for sc in consent.scopes.iter() {
            let scope_active = shared_profile::ActiveModel {
                id: NotSet,
                consent_id: ActiveValue::Set(Some(model.id.clone())),
                claim_id: ActiveValue::Set(sc.id.clone()),
                value: ActiveValue::Set(sc.value.clone()),
                created_at: ActiveValue::Set(now_pdt),
                modified_at: Default::default(),
            };
            scope_active.save(&self.conn).await?;
        }
        Ok(model.id)
    }

    pub async fn login_user(&self, email: &String) -> Result<(Uuid, String, String),DatabaseError> {
        let auth_model_op = auth::Entity::find().filter(auth::Column::Email.eq(email)).one(&self.conn).await?;
        let auth_model = auth_model_op.ok_or(DatabaseError::NotFound(email.to_string()))?;
        let user_op = users::Entity::find().filter(users::Column::AuthId.eq(auth_model.id)).one(&self.conn).await?;
        let user = user_op.ok_or(DatabaseError::NotFound(email.to_string()))?;
        Ok((user.id, auth_model.password, auth_model.key))
    }

    pub async fn register_user(&self, email: &String, name: &String, surname: &String, password: String, protected_symmetric_key: String) -> Result<Uuid, DatabaseError> {
        let now_odt = time::OffsetDateTime::now_utc();
        let now_pdt = PrimitiveDateTime::new(now_odt.date(), now_odt.time());
        let auth_active_model = auth::ActiveModel {
           id: NotSet,
           email: ActiveValue::Set(email.clone()),
           password: ActiveValue::Set(password.clone()),
           key: ActiveValue::Set(protected_symmetric_key.clone()),
        };
        let auth_model = auth::Entity::insert(auth_active_model).exec_with_returning(&self.conn).await?;
        let user_active_model = users::ActiveModel {
            id: NotSet,
            auth_id: ActiveValue::Set(Some(auth_model.id.clone())),
            name: ActiveValue::Set(name.clone()),
            surname: ActiveValue::Set(surname.clone()),
            created_at: ActiveValue::Set(now_pdt),
            ..Default::default()
        };
        let user_model = users::Entity::insert(user_active_model).exec_with_returning(&self.conn).await?;
        Ok(user_model.id)
    }

    pub async fn get_profile_id_from_consent(&self, consent_id: &Uuid) -> Result<Uuid, DatabaseError> {
        let consent_op: Option<consent::Model> =  consent::Entity::find_by_id(consent_id.clone()).one(&self.conn).await?;
        let consent = consent_op.ok_or(DatabaseError::NotFound(consent_id.to_string()))?;
        Ok(consent.profile_id.unwrap())
    }

    pub async fn check_consent_exists(&self, consent_id: &Uuid) -> Result<bool, DatabaseError> {
        consent::Entity::find_by_id(consent_id.clone()).exists(&self.conn).await.map_err(DatabaseError::from)
    }

    pub async fn user_exists(&self, user_id: Uuid) -> Result<bool, DatabaseError> {
        users::Entity::find_by_id(user_id).exists(&self.conn).await.map_err(DatabaseError::from)
    }
}