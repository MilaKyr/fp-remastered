pub mod partial_models;

use crate::data_models::claim::Address;
use crate::data_models::scope::ScopeType;
use crate::data_models::user::{LoggedUserModel, PartialUserUpload};
use crate::data_models::{AcceptedScope, AccessHistory, Client, Consent, ConsentFull, ConsentStatus, FlatSharedProfile, LoginAttempt, LoginHistory, Profile, ProfileCategory, ProfileScopeIds, RegisteredScope, RelyingPartyUserBrief, RequestedScope, UpdatedClaims, ScopeQueryResult, TokenType, UploadProfile, User};
use crate::database::postgres::partial_models::{ClientCredentials, ClientKeys, ConsentPartialModel, ProfileClaimsPartialModel, RelyingPartyPartialModel, SharedProfileClaimsPartialModel, TokenInfoModel, UserPartialModel};
use crate::database::utils::get_time;
use crate::errors::DatabaseError;
use entity::sea_orm_active_enums::{ConsentStatus as ConsentStatusSeaOrm, IssuedTokenType, OidcAuthMethod, ScopeType as ScopeTypeSeaOrm, VerificationStatus};
use entity::*;
use itertools::Itertools;
use sea_orm::{ActiveModelTrait, ActiveValue, ColumnTrait, Condition, DatabaseConnection, EntityTrait, ModelTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, TransactionTrait};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use time::ext::NumericalDuration;
use time::{Date, PrimitiveDateTime};
use uuid::Uuid;
use crate::data_models::business::NewClient;

#[derive(Debug, Clone)]
pub struct SQLDb {
    conn: DatabaseConnection,
}

impl SQLDb {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    pub async fn verify_user(&self, user_id: &Uuid) -> Result<bool, DatabaseError> {
        users::Entity::find_by_id(user_id.clone())
            .exists(&self.conn)
            .await.map_err(DatabaseError::from)
    }


    pub async fn get_user(&self, user_id: &Uuid) -> Result<User, DatabaseError> {
        let user_model = users::Entity::find_by_id(user_id.clone())
            .left_join(auth::Entity)
            .left_join(user_setting::Entity)
            .select_only()
            .columns([
                users::Column::Id,
                users::Column::Username,
                users::Column::Name,
                users::Column::Photo,
            ])
            .columns([auth::Column::Email, auth::Column::LastAuthenticated])
            .columns([user_setting::Column::OtpEnabled, user_setting::Column::OtpVerified])
            .into_partial_model::<UserPartialModel>()
            .one(&self.conn)
            .await.map_err(|err| {println!("error {err:?}"); err})?
            .ok_or(DatabaseError::NotFound(format!("{}", user_id.to_string())))?;
        Ok(user_model.into())
    }

    async fn get_user_(&self, user_id: &Uuid) -> Result<users::Model, DatabaseError> {
        users::Entity::find_by_id(user_id.clone())
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!("{}", user_id.to_string())))
    }

    pub async fn delete_user(&self, user_id: &Uuid) -> Result<(), DatabaseError> {
        let user_model = self.get_user_(user_id).await?;
        let auth_id = user_model.auth_id.clone();
        user_model.cascade_delete(&self.conn).await?;
        if let Some(auth_model) = auth::Entity::find()
            .filter(auth::Column::Id.eq(auth_id))
            .one(&self.conn)
            .await?
        {
            auth_model.cascade_delete(&self.conn).await?;
        };
        Ok(())
    }

    async fn get_user_settings(
        &self,
        user_id: &Uuid,
    ) -> Result<user_setting::Model, DatabaseError> {
        user_setting::Entity::find()
            .filter(user_setting::Column::UserId.eq(user_id.clone()))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("User".to_string()))
    }

    pub async fn enable_otp(&self, user_id: &Uuid) -> Result<(), DatabaseError> {
        let settings_model = self.get_user_settings(user_id).await?;
        let mut active: user_setting::ActiveModel = settings_model.into();
        active.otp_enabled = ActiveValue::Set(true);
        active.otp_verified = ActiveValue::Set(true);
        active.modified_at = ActiveValue::Set(get_time());
        active.save(&self.conn).await?;
        Ok(())
    }

    pub async fn save_otp_secret(
        &self,
        user_id: &Uuid,
        secret: &String,
    ) -> Result<(), DatabaseError> {
        let settings_model = self.get_user_settings(user_id).await?;
        if !settings_model.otp_verified {
            let mut active: user_setting::ActiveModel = settings_model.into();
            active.otp_enabled = ActiveValue::Set(true);
            active.otp_secret = ActiveValue::Set(Some(secret.clone()));
            active.modified_at = ActiveValue::Set(get_time());
            active.save(&self.conn).await?;
        }
        Ok(())
    }

    pub async fn disable_otp(&self, user_id: &Uuid) -> Result<(), DatabaseError> {
        let settings_model = self.get_user_settings(user_id).await?;
        let mut active: user_setting::ActiveModel = settings_model.into();
        active.otp_enabled = ActiveValue::Set(false);
        active.otp_verified = ActiveValue::Set(false);
        active.otp_secret = ActiveValue::Set(None);
        active.modified_at = ActiveValue::Set(get_time());
        active.save(&self.conn).await?;
        Ok(())
    }

    pub async fn get_otp_secret(&self, user_id: &Uuid) -> Result<String, DatabaseError> {
        let settings_model = self.get_user_settings(user_id).await?;
        settings_model
            .otp_secret
            .ok_or(DatabaseError::NotFound(format!(
                "OTP secret for {}",
                user_id.to_string()
            )))
    }

    pub async fn enabled_otp(&self, user_id: &Uuid) -> Result<bool, DatabaseError> {
        let settings_model = self.get_user_settings(user_id).await?;
        Ok(settings_model.otp_enabled && settings_model.otp_verified)
    }

    pub async fn save_security_codes(
        &self,
        user_id: &Uuid,
        security_codes: &Vec<String>,
    ) -> Result<(), DatabaseError> {
        let mut active_models = vec![];
        for code in security_codes.iter() {
            let active = otp_security_codes::ActiveModel {
                id: ActiveValue::NotSet,
                user_id: ActiveValue::Set(user_id.clone()),
                code: ActiveValue::Set(code.to_string()),
            };
            active_models.push(active);
        }
        otp_security_codes::Entity::insert_many(active_models)
            .exec(&self.conn)
            .await?;
        Ok(())
    }

    pub async fn use_security_code(
        &self,
        user_id: &Uuid,
        security_code: &String,
    ) -> Result<(), DatabaseError> {
        let model = otp_security_codes::Entity::find()
            .filter(
                Condition::all()
                    .add(otp_security_codes::Column::UserId.eq(user_id.clone()))
                    .add(otp_security_codes::Column::Code.eq(security_code.clone())),
            )
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("OTP security code".to_string()))?;
        model.delete(&self.conn).await?;
        Ok(())
    }

    async fn get_settings_model_for(
        &self,
        user_id: &Uuid,
    ) -> Result<user_setting::Model, DatabaseError> {
        user_setting::Entity::find()
            .filter(user_setting::Column::UserId.eq(user_id.clone()))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!(
                "Settings for {}",
                user_id.to_string()
            )))
    }

    pub async fn set_login(&self, user_id: &Uuid, on: bool) -> Result<(), DatabaseError> {
        let model = self.get_settings_model_for(user_id).await?;
        let mut active: user_setting::ActiveModel = model.into();
        active.login_history = ActiveValue::Set(on);
        active.save(&self.conn).await?;
        Ok(())
    }

    pub async fn get_login_history(&self, user_id: &Uuid) -> Result<LoginHistory, DatabaseError> {
        let model = self.get_settings_model_for(user_id).await?;
        let mut history = vec![];
        if model.login_history {
            history = login_history::Entity::find()
                .filter(login_history::Column::UserId.eq(user_id.clone()))
                .order_by_desc(login_history::Column::Date)
                .select_only()
                .columns([
                    login_history::Column::Date,
                    login_history::Column::UserAgent,
                ])
                .into_partial_model::<LoginAttempt>()
                .all(&self.conn)
                .await?;
        }
        Ok(LoginHistory {
            on: model.login_history,
            history,
        })
    }

    pub async fn update_user_partially(
        &self,
        user_id: &Uuid,
        partial_update: PartialUserUpload,
    ) -> Result<(), DatabaseError> {
        let user_model = self.get_user_(user_id).await?;
        let mut active_user: users::ActiveModel = user_model.into();
        if let Some(new_name) = partial_update.name {
            active_user.name = ActiveValue::Set(Some(new_name));
        }
        if let Some(username) = partial_update.username {
            active_user.username = ActiveValue::Set(Some(username));
        }
        if let Some(photo) = partial_update.photo {
            active_user.photo = ActiveValue::Set(Some(photo));
        }
        active_user.modified_at = ActiveValue::Set(Some(get_time()));
        active_user.update(&self.conn).await?;
        Ok(())
    }

    pub async fn try_record_login_history(
        &self,
        user_id: &Uuid,
        time: PrimitiveDateTime,
        user_agent: String,
    ) -> Result<(), DatabaseError> {
        let record = user_setting::Entity::find()
            .filter(user_setting::Column::UserId.eq(user_id.clone()))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("User settings".to_string()))?;
        if record.login_history {
            let new_attempt = login_history::ActiveModel {
                user_id: ActiveValue::Set(user_id.clone()),
                user_agent: ActiveValue::Set(user_agent),
                date: ActiveValue::Set(time),
                ..Default::default()
            };
            new_attempt.save(&self.conn).await?;
        }
        Ok(())
    }

    pub async fn get_client_keys(&self, client_id: &Uuid) -> Result<ClientKeys, DatabaseError> {
        relying_party::Entity::find_by_id(client_id.clone())
            .select_only()
            .columns([
                relying_party::Column::Id,
                relying_party::Column::PublicKey,
                relying_party::Column::Secret,
                relying_party::Column::AuthMethod,
            ])
            .into_partial_model()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!(
                "Client keys for {}",
                client_id.to_string()
            )))
    }

    pub async fn authorise_client(
        &self,
        client_id: &Uuid,
        redirect_uri: &String,
    ) -> Result<bool, DatabaseError> {
        relying_party::Entity::find()
            .left_join(verification_status::Entity)
            .filter(
                Condition::all()
                    .add(relying_party::Column::Id.eq(client_id.clone()))
                    .add(verification_status::Column::Name.eq(VerificationStatus::Accepted)),
            )
            .left_join(redirect_uri::Entity)
            .filter(redirect_uri::Column::Uri.eq(redirect_uri.clone()))
            .exists(&self.conn)
            .await
            .map_err(DatabaseError::from)
    }

    pub async fn get_client(
        &self,
        client_id: &Uuid,
    ) -> Result<relying_party::Model, DatabaseError> {
        relying_party::Entity::find_by_id(client_id.clone())
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Client".to_string()))
    }

    pub async fn get_client_partial_info(
        &self,
        client_id: &Uuid,
    ) -> Result<RelyingPartyPartialModel, DatabaseError> {
        relying_party::Entity::find_by_id(client_id.clone())
            .select_only()
            .columns([
                relying_party::Column::Id,
                relying_party::Column::Name,
                relying_party::Column::Logo,
                relying_party::Column::PublicKey])
            .into_partial_model::<RelyingPartyPartialModel>()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Client".to_string()))
    }

    pub async fn validate_redirect_url(&self, client: &Client) -> Result<(), DatabaseError> {
        let rp_uri_exists = redirect_uri::Entity::find()
            .filter(
                Condition::all()
                    .add(redirect_uri::Column::RpId.eq(client.id().clone()))
                    .add(redirect_uri::Column::Uri.eq(client.redirect_uri.clone())),
            )
            .exists(&self.conn)
            .await?;
        if !rp_uri_exists {
            return Err(DatabaseError::NotFound("URL".to_string()));
        }
        Ok(())
    }

    pub async fn get_registered_scopes(
        &self,
        client_id: &Uuid,
    ) -> Result<Vec<RegisteredScope>, DatabaseError> {
        let scopes_res: Vec<_> = rp_claims::Entity::find()
            .filter(rp_claims::Column::RpId.eq(client_id.clone()))
            .left_join(scope::Entity)
            .select_only()
            .columns([rp_claims::Column::Purpose, rp_claims::Column::Optional])
            .columns([scope::Column::Id, scope::Column::Name])
            .into_model::<ScopeQueryResult>()
            .all(&self.conn)
            .await?;
        let mut registered_scopes = vec![];
        for res in scopes_res.into_iter() {
            registered_scopes.push(RegisteredScope::from(res))
        }
        Ok(registered_scopes)
    }

    pub async fn get_granted_scopes(
        &self,
        consent_id: &Uuid,
    ) -> Result<Vec<AcceptedScope>, DatabaseError> {
        let shared_profile_claims = shared_profile_claims::Entity::find()
            .left_join(scope::Entity)
            .left_join(consent_status::Entity)
            .filter(
                Condition::all()
                    .add(shared_profile_claims::Column::ConsentId.eq(consent_id.clone()))
                    .add(consent_status::Column::Name.eq(ConsentStatusSeaOrm::Accepted)),
            )
            .select_only()
            .columns([scope::Column::Id, scope::Column::Name])
            .column(shared_profile_claims::Column::Value)
            .into_partial_model::<SharedProfileClaimsPartialModel>()
            .all(&self.conn)
            .await?;
        Ok(shared_profile_claims
            .into_iter()
            .map(|m| AcceptedScope::from(&m))
            .collect())
    }

    async fn save_scope_types(
        &self,
        issued_token_id: &Uuid,
        granted_scope_type: &HashSet<ScopeType>,
    ) -> Result<(), DatabaseError> {
        let granted_scope_types: Vec<String> = granted_scope_type
            .into_iter()
            .map(|sc| ScopeTypeSeaOrm::from(*sc).to_string())
            .collect();
        let scope_models = shared_profile_claims::Entity::find()
            .left_join(scope::Entity)
            .filter(scope::Column::Name.is_in(&granted_scope_types))
            .all(&self.conn)
            .await?;
        let mut issued_token_claims_models = vec![];
        for scope_model in scope_models.into_iter() {
            issued_token_claims_models.push(issued_token_claim::ActiveModel {
                id: ActiveValue::NotSet,
                issued_token_id: ActiveValue::Set(issued_token_id.clone()),
                shared_profile_claim_id: ActiveValue::Set(scope_model.id.clone()),
            })
        }
        issued_token_claim::Entity::insert_many(issued_token_claims_models)
            .exec(&self.conn)
            .await?;
        Ok(())
    }

    pub async fn save_oauth_tokens(
        &self,
        consent_id: &Uuid,
        access_token: String,
        refresh_token: String,
        granted_scope_types: &HashSet<ScopeType>,
    ) -> Result<(), DatabaseError> {
        let time = get_time();
        let refresh_expire_at = time.checked_add(30.days()).unwrap();
        let refresh_token_type = token_type::Entity::find()
            .filter(token_type::Column::Name.eq(IssuedTokenType::Refresh))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Token type: refresh".to_string()))?;
        let model = issued_token::ActiveModel {
            id: ActiveValue::Set(Uuid::new_v4()),
            consent_id: ActiveValue::Set(consent_id.clone()),
            token_type_id: ActiveValue::Set(refresh_token_type.id.clone()),
            associated_refresh_token_id: Default::default(),
            token: ActiveValue::Set(refresh_token),
            created_at: ActiveValue::Set(time),
            expire_at: ActiveValue::Set(refresh_expire_at),
        };
        let refresh_model_row = issued_token::Entity::insert(model)
            .exec_with_returning(&self.conn)
            .await?;
        let access_expire_at = time.checked_add(5.minutes()).unwrap();
        let access_token_type = token_type::Entity::find()
            .filter(token_type::Column::Name.eq(IssuedTokenType::Access))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Token type: access".to_string()))?;
        let access_model = issued_token::ActiveModel {
            id: ActiveValue::Set(Uuid::new_v4()),
            consent_id: ActiveValue::Set(consent_id.clone()),
            token_type_id: ActiveValue::Set(access_token_type.id.clone()),
            associated_refresh_token_id: ActiveValue::Set(Some(refresh_model_row.id.clone())),
            token: ActiveValue::Set(access_token),
            created_at: ActiveValue::Set(time),
            expire_at: ActiveValue::Set(access_expire_at),
        };
        access_model.insert(&self.conn).await?;
        self.save_scope_types(&refresh_model_row.id, granted_scope_types)
            .await
    }

    fn create_shared_profile_claim(
        consent_id: &Uuid,
        scope: &AcceptedScope,
        status_id: i32,
        time: PrimitiveDateTime,
    ) -> shared_profile_claims::ActiveModel {
        shared_profile_claims::ActiveModel {
            id: ActiveValue::Set(Uuid::new_v4()),
            consent_id: ActiveValue::Set(consent_id.clone()),
            claim_id: ActiveValue::Set(scope.scope_type_id.clone()),
            status_id: ActiveValue::Set(status_id.clone()),
            value: ActiveValue::Set(scope.value.clone()),
            original_value: ActiveValue::Set(scope.original_value.clone()),
            created_at: ActiveValue::Set(time),
            modified_at: Default::default(),
        }
    }

    pub async fn create_consent(
        &self,
        user_id: &Uuid,
        consent: &Consent,
    ) -> Result<Uuid, DatabaseError> {
        let time = get_time();
        let expire_at = time
            .checked_add(90.days())
            .ok_or(DatabaseError::TimeError)?;
        let accepted = consent_status::Entity::find()
            .filter(consent_status::Column::Name.eq(ConsentStatusSeaOrm::Accepted))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(
                "Accepted consent status".to_string(),
            ))?;
        //if consent already exists, delete it
        if let Some(preexisting_consent) = consent::Entity::find()
            .filter(
                Condition::all()
                    .add(consent::Column::UserId.eq(user_id.clone()))
                    .add(consent::Column::RpId.eq(consent.rp_id.clone())),
            )
            .one(&self.conn)
            .await?
        {
            preexisting_consent.cascade_delete(&self.conn).await?;
        }
        let consent_id = Uuid::new_v4();
        let consent_active = consent::ActiveModel {
            id: ActiveValue::Set(consent_id.clone()),
            key: ActiveValue::Set(consent.key.clone()),
            rp_id: ActiveValue::Set(consent.rp_id.clone()),
            profile_id: ActiveValue::Set(consent.profile_id.clone()),
            user_id: ActiveValue::Set(user_id.clone()),
            status_id: ActiveValue::Set(accepted.id.clone()),
            expire_at: ActiveValue::Set(expire_at.date()),
            created_at: ActiveValue::Set(time.date()),
        };
        consent_active.insert(&self.conn).await?;
        let mut scopes = vec![];
        for sc in consent.scopes.iter() {
            let scope_active =
                SQLDb::create_shared_profile_claim(&consent_id,  sc, accepted.id, time);
            scopes.push(scope_active);
        }
        shared_profile_claims::Entity::insert_many(scopes)
            .exec(&self.conn)
            .await?;
        Ok(consent_id)
    }

    pub async fn get_consent_if_exists(&self, user_id: &Uuid, client_id: &Uuid) -> Option<Uuid> {
        consent::Entity::find()
            .left_join(consent_status::Entity)
            .filter(
                Condition::all()
                    .add(consent::Column::UserId.eq(user_id.clone()))
                    .add(consent::Column::RpId.eq(client_id.clone()))
                    .add(consent::Column::ExpireAt.gt(get_time()))
                    .add(consent_status::Column::Name.eq(ConsentStatusSeaOrm::Accepted)),
            )
            .select_only()
            .column(consent::Column::Id)
            .into_tuple::<Uuid>()
            .one(&self.conn)
            .await
            .ok()
            .flatten()
    }

    pub async fn login_user(&self, email: &String) -> Result<LoggedUserModel, DatabaseError> {
        users::Entity::find()
            .left_join(auth::Entity)
            .filter(auth::Column::Email.eq(email.clone()))
            .select_only()
            .column(users::Column::Id)
            .columns([auth::Column::Password, auth::Column::Key])
            .into_model()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("User".to_string()))
    }

    pub async fn set_last_auth(
        &self,
        auth_id: &Uuid,
        time: PrimitiveDateTime,
    ) -> Result<(), DatabaseError> {
        let user = users::Entity::find_by_id(auth_id.clone()).one(&self.conn).await?
            .ok_or(DatabaseError::NotFound("User".to_string()))?;
        let auth_row = auth::Entity::find_by_id(user.auth_id.clone())
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("User".to_string()))?;
        let mut auth_active: auth::ActiveModel = auth_row.into();
        auth_active.last_authenticated = ActiveValue::Set(time);
        auth_active.save(&self.conn).await?;
        Ok(())
    }

    pub async fn get_last_auth(
        &self,
        consent_id: &Uuid,
    ) -> Result<PrimitiveDateTime, DatabaseError> {
        let consent = consent::Entity::find_by_id(consent_id.clone())
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("User".to_string()))?;
        auth::Entity::find()
            .left_join(users::Entity)
            .filter(users::Column::Id.eq(consent.user_id.clone()))
            .select_only()
            .column(auth::Column::LastAuthenticated)
            .into_tuple::<PrimitiveDateTime>()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Last auth for user".to_string()))
    }

    pub async fn check_email_exists(&self, email: &String) -> Result<bool, DatabaseError> {
        auth::Entity::find()
            .filter(auth::Column::Email.eq(email.clone()))
            .exists(&self.conn)
            .await
            .map_err(DatabaseError::from)
    }

    pub async fn register_user(
        &self,
        email: &String,
        password: &String,
        protected_symmetric_key: &String,
    ) -> Result<Uuid, DatabaseError> {
        let now = get_time();
        let auth_id = Uuid::new_v4();
        let auth_active_model = auth::ActiveModel {
            id: ActiveValue::Set(auth_id.clone()),
            email: ActiveValue::Set(email.clone()),
            password: ActiveValue::Set(password.clone()),
            key: ActiveValue::Set(protected_symmetric_key.clone()),
            registered: ActiveValue::Set(now.clone()),
            last_authenticated: ActiveValue::Set(now.clone()),
        };
        auth_active_model.insert(&self.conn).await?;
        let user_id = Uuid::new_v4();
        let user_active_model = users::ActiveModel {
            id: ActiveValue::Set(user_id.clone()),
            auth_id: ActiveValue::Set(auth_id.clone()),
            created_at: ActiveValue::Set(now),
            ..Default::default()
        };
        user_active_model.insert(&self.conn).await?;
        Ok(user_id)
    }

    pub async fn get_profile_id_from_consent(
        &self,
        consent_id: &Uuid,
    ) -> Result<Uuid, DatabaseError> {
        consent::Entity::find_by_id(consent_id.clone())
            .select_only()
            .column(consent::Column::ProfileId)
            .into_tuple()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Profile for consent".to_string()))
    }

    pub async fn check_consent_exists(
        &self,
        client_id: &Uuid,
        consent_id: &Uuid,
    ) -> Result<bool, DatabaseError> {
        consent::Entity::find()
            .filter(
                Condition::all()
                    .add(consent::Column::Id.eq(consent_id.clone()))
                    .add(consent::Column::RpId.eq(client_id.clone())),
            )
            .exists(&self.conn)
            .await
            .map_err(DatabaseError::from)
    }

    pub async fn get_tokens(&self, consent_id: &Uuid) -> Result<Option<(String, String)>, DatabaseError> {
        let access_token = issued_token::Entity::find()
            .left_join(token_type::Entity)
            .filter(Condition::all()
                .add(issued_token::Column::ConsentId.eq(consent_id.clone()))
                .add(token_type::Column::Name.eq(IssuedTokenType::Access))
                .add(issued_token::Column::ExpireAt.gt(get_time()))
            ).one(&self.conn)
            .await?;
        if let Some(access_token) = access_token {
            if let Some(refresh_token_id) = access_token.associated_refresh_token_id {
                let refresh_token = issued_token::Entity::find_by_id(refresh_token_id.clone())
                    .one(&self.conn).await?.ok_or(DatabaseError::NotFound("Refresh token".to_string()))?;
                return Ok(Some((access_token.token.clone(), refresh_token.token.clone())));
            }
        }
        Ok(None)
    }

    pub async fn delete_profile(
        &self,
        user_id: &Uuid,
        profile_id: Uuid,
    ) -> Result<(), DatabaseError> {
        let profile_model = self
            .find_profile(user_id, &profile_id)
            .await?
            .ok_or(DatabaseError::NotFound("Profile".to_string()))?;
        profile_model.cascade_delete(&self.conn).await?;
        Ok(())
    }

    pub async fn delete_all_profiles_for(&self, user_id: &Uuid) -> Result<(), DatabaseError> {
        let profiles = profile::Entity::find()
            .filter(profile::Column::UserId.eq(user_id.clone()))
            .all(&self.conn)
            .await?;
        for profile in profiles {
            profile.cascade_delete(&self.conn).await?;
        }
        Ok(())
    }

    pub async fn get_profiles_for(&self, user_id: &Uuid) -> Result<Vec<Profile>, DatabaseError> {
        let profiles = profile::Entity::load()
            .filter(profile::Column::UserId.eq(user_id.clone()))
            .with((profile_claim::Entity, scope::Entity))
            .with(category::Entity)
            .order_by_desc(profile::Column::CreatedAt)
            .all(&self.conn)
            .await?;
        let mut user_profiles = vec![];
        for model in profiles.into_iter() {
            let shared_with = consent::Entity::find()
                .filter(consent::Column::UserId.eq(user_id.clone()))
                .left_join(consent_status::Entity)
                .filter(
                    Condition::all()
                        .add(consent_status::Column::Name.eq(sea_orm_active_enums::ConsentStatus::Accepted))
                        .add(consent::Column::ProfileId.eq(model.id.clone()))
                )
                .left_join(relying_party::Entity)
                .select_only()
                .columns([
                    relying_party::Column::Id,
                    relying_party::Column::Name,
                    relying_party::Column::Logo,
                ])
                .into_partial_model::<RelyingPartyUserBrief>()
                .all(&self.conn)
                .await?;
            let mut profile = Profile::try_from(model)?;
            profile.shared_with = Some(shared_with);
            user_profiles.push(profile);
        }
        Ok(user_profiles)
    }

    pub async fn get_profile_categories_for(
        &self,
        user_id: &Uuid,
    ) -> Result<Vec<ProfileCategory>, DatabaseError> {
        let profiles = profile::Entity::find()
            .filter(profile::Column::UserId.eq(user_id.clone()))
            .left_join(category::Entity)
            .select_only()
            .column(category::Column::Name)
            .into_tuple::<String>()
            .all(&self.conn)
            .await?;
        Ok(profiles
            .into_iter()
            .map(|p|
            // can be safely unwrapped
            ProfileCategory::from_str(&p).unwrap())
            .collect())
    }

    pub async fn get_profile(
        &self,
        user_id: &Uuid,
        profile_id: &Uuid,
    ) -> Result<Profile, DatabaseError> {
        let profile_model = profile::Entity::load()
            .filter(
                Condition::all()
                    .add(profile::Column::Id.eq(profile_id.clone()))
                    .add(profile::Column::UserId.eq(user_id.clone())),
            )
            .with(category::Entity)
            .with((profile_claim::Entity, scope::Entity))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!(
                "Profile {}",
                profile_id.to_string()
            )))?;
        Profile::try_from(profile_model)
    }

    async fn find_profile(
        &self,
        user_id: &Uuid,
        profile_id: &Uuid,
    ) -> Result<Option<profile::Model>, DatabaseError> {
        profile::Entity::find()
            .filter(
                Condition::all()
                    .add(profile::Column::Id.eq(profile_id.clone()))
                    .add(profile::Column::UserId.eq(user_id.clone())),
            )
            .one(&self.conn)
            .await
            .map_err(DatabaseError::from)
    }
    pub async fn update_profile(
        &self,
        user_id: &Uuid,
        profile_id: Uuid,
        profile: UploadProfile,
    ) -> Result<(), DatabaseError> {
        let now = get_time();
        // update profile
        let profile_model =
            self.find_profile(user_id, &profile_id)
                .await?
                .ok_or(DatabaseError::NotFound(format!(
                    "Profile {}",
                    profile_id.to_string()
                )))?;
        let mut active_profile: profile::ActiveModel = profile_model.into();
        let new_category = category::Entity::find()
            .filter(category::Column::Name.eq(profile.category.to_string()))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!(
                "Unknown category {}",
                profile.category.to_string()
            )))?;
        active_profile.category_id = ActiveValue::Set(new_category.id);
        active_profile.modified_at = ActiveValue::Set(Some(now));
        active_profile.update(&self.conn).await?;
        // update profile claims
        let profile_claims = profile_claim::Entity::find()
            .filter(profile_claim::Column::ProfileId.eq(profile_id.clone()))
            .left_join(scope::Entity)
            .into_partial_model::<ProfileClaimsPartialModel>()
            .all(&self.conn)
            .await?;
        let profile_claims_d: HashMap<_, _> = profile_claims
            .into_iter()
            .map(|pr| (pr.claim.id.clone(), pr))
            .collect();
        let new_profile_claims = profile.get_details_dict();
        let mut to_add: Vec<profile_claim::ActiveModel> = vec![];
        let mut to_delete: HashSet<_> = HashSet::new();
        for (claim_id, profile_claim) in profile_claims_d.iter() {
            match new_profile_claims.get(claim_id) {
                Some(new_val) => {
                    if new_val != &profile_claim.value {
                        if let Some(model) = profile_claim::Entity::find_by_id(profile_claim.id)
                            .one(&self.conn)
                            .await?
                        {
                            let mut active: profile_claim::ActiveModel = model.into();
                            active.value = ActiveValue::Set(new_val.clone());
                            active.modified_at = ActiveValue::Set(Some(now));
                            active.save(&self.conn).await?;
                        }
                    }
                }
                None => {
                    to_delete.insert(profile_claim.id.clone());
                }
            }
        }
        for (new_claim_id, profile_claim_value) in new_profile_claims.iter() {
            to_add.push(profile_claim::ActiveModel {
                id: ActiveValue::Set(Uuid::new_v4()),
                profile_id: ActiveValue::Set(profile_id.clone()),
                claim_id: ActiveValue::Set(new_claim_id.clone()),
                value: ActiveValue::Set(profile_claim_value.clone()),
                created_at: ActiveValue::Set(now),
                modified_at: Default::default(),
            });
        }
        profile_claim::Entity::insert_many(to_add)
            .exec(&self.conn)
            .await?;
        profile_claim::Entity::delete_many()
            .filter(profile_claim::Column::Id.is_in(to_delete))
            .exec(&self.conn)
            .await?;
        Ok(())
    }

    pub async fn create_profile(
        &self,
        user_id: &Uuid,
        new_profile: UploadProfile,
    ) -> Result<Uuid, DatabaseError> {
        // insert category if it does not exist, or get ID otherwise
        let now = get_time();
        let category_op = category::Entity::find()
            .filter(category::Column::Name.eq(new_profile.category.to_string()))
            .one(&self.conn)
            .await?;
        let category_id = match category_op {
            Some(category) => category.id,
            None => {
                let new_category = category::ActiveModel {
                    id: ActiveValue::NotSet,
                    name: ActiveValue::Set(new_profile.category.to_string()),
                };
                let category_model = category::Entity::insert(new_category)
                    .exec_with_returning(&self.conn)
                    .await?;
                category_model.id
            }
        };
        // create new profile
        let profile_id = Uuid::new_v4();
        let profile = profile::ActiveModel {
            id: ActiveValue::Set(profile_id),
            user_id: ActiveValue::Set(user_id.clone()),
            category_id: ActiveValue::Set(category_id),
            created_at: ActiveValue::Set(now),
            modified_at: ActiveValue::Set(None),
        };
        profile::Entity::insert(profile).exec(&self.conn).await?;
        // insert profile details
        let mut claims = vec![];
        for det in new_profile.details.iter() {
            claims.push(profile_claim::ActiveModel {
                id: ActiveValue::Set(Uuid::new_v4()),
                profile_id: ActiveValue::Set(profile_id.clone()),
                claim_id: ActiveValue::Set(det.id.clone()),
                value: ActiveValue::Set(det.value.to_string()),
                created_at: ActiveValue::Set(now),
                modified_at: Default::default(),
            });
        }
        profile_claim::Entity::insert_many(claims)
            .exec(&self.conn)
            .await?;
        Ok(profile_id)
    }

    pub async fn delete_consents_for(&self, user_id: &Uuid) -> Result<(), DatabaseError> {
        let consent_models = consent::Entity::find()
            .filter(consent::Column::UserId.eq(user_id.clone()))
            .all(&self.conn)
            .await?;
        for model in consent_models.into_iter() {
            model.cascade_delete(&self.conn).await?;
        }
        Ok(())
    }

    pub async fn update_credentials(
        &self,
        user_id: &Uuid,
        email: &String,
        password: String,
        key: &String,
    ) -> Result<String, DatabaseError> {
        let model = auth::Entity::find()
            .left_join(users::Entity)
            .filter(users::Column::Id.eq(user_id.clone()))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Unknown user".to_string()))?;
        let old_email = model.email.clone();
        let mut active: auth::ActiveModel = model.into();
        active.email = ActiveValue::Set(email.to_string());
        active.password = ActiveValue::Set(password);
        active.key = ActiveValue::Set(key.clone());
        active.save(&self.conn).await?;
        Ok(old_email)
    }

    pub async fn get_shared_claims(&self, user_id: &Uuid, consent_id: &Uuid) -> Result<FlatSharedProfile, DatabaseError> {
        let consent = consent::Entity::find()
            .filter(Condition::all()
                .add(consent::Column::Id.eq(consent_id.clone()))
                .add(consent::Column::UserId.eq(user_id.clone()))
            ).one(&self.conn)
        .await?.ok_or(DatabaseError::NotFound("consent".to_string()))?;
        let shared_profile_claims = shared_profile_claims::Entity::find()
            .filter(
                shared_profile_claims::Column::ConsentId.eq(consent_id.clone())
            )
            .left_join(scope::Entity)
            .select_only()
            .columns([scope::Column::Id, scope::Column::Name])
            .columns([
                shared_profile_claims::Column::OriginalValue,
            ])
            .into_partial_model::<SharedProfileClaimsPartialModel>()
            .all(&self.conn)
            .await?;
        let optional = rp_claims::Entity::find()
            .filter(rp_claims::Column::RpId.eq(consent.rp_id.clone()))
            .left_join(scope::Entity)
            .select_only()
            .column(scope::Column::Id)
            .column(rp_claims::Column::Optional)
            .into_tuple::<(i32, bool)>()
            .all(&self.conn)
            .await?;
        FlatSharedProfile::new_from_claims(
            shared_profile_claims,
            optional.into_iter().collect())
    }

    pub async fn get_full_consents_for(&self, user_id: &Uuid) -> Result<Vec<ConsentFull>, DatabaseError> {
        let mut full_consents = vec![];
        for consent in consent::Entity::find().filter(consent::Column::UserId.eq(user_id.clone())).all(&self.conn).await? {
            full_consents.push(
                self.get_consent(user_id, &consent.id).await?
            )
        }
        Ok(full_consents)
    }

    pub async fn get_consent(
        &self,
        user_id: &Uuid,
        consent_id: &Uuid,
    ) -> Result<ConsentFull, DatabaseError> {
        let consent = consent::Entity::find()
            .filter(consent::Column::Id.eq(consent_id.clone()))
            .filter(consent::Column::UserId.eq(user_id.clone()))
            .left_join(relying_party::Entity)
            .left_join(consent_status::Entity)
            .select_only()
            .columns([
                consent::Column::Id,
                consent::Column::CreatedAt,
                consent::Column::ExpireAt,
                consent::Column::ProfileId,
            ])
            .column(consent_status::Column::Name)
            .columns([
                relying_party::Column::Id,
                relying_party::Column::Name,
                relying_party::Column::Logo,
            ])
            .into_partial_model::<ConsentPartialModel>()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!(
                "Consent id {}",
                consent_id.to_string()
            )))?;
        let shared_profile_claims = shared_profile_claims::Entity::find()
            .filter(
                shared_profile_claims::Column::ConsentId.eq(consent_id.clone())
            )
            .left_join(scope::Entity)
            .select_only()
            .columns([scope::Column::Id, scope::Column::Name])
            .columns([
                shared_profile_claims::Column::Value,
                shared_profile_claims::Column::OriginalValue,
            ])
            .into_partial_model::<SharedProfileClaimsPartialModel>()
            .all(&self.conn)
            .await?;
        let consent_status = ConsentStatus::from(&consent.status.name);
        let relying_party = RelyingPartyUserBrief::from(&consent.relying_party);
        let access_history_ = access_history::Entity::find()
            .filter(access_history::Column::ConsentId.eq(consent_id.clone()))
            .order_by_asc(access_history::Column::Datetime)
            .select_only()
            .column(access_history::Column::Datetime)
            .into_tuple::<PrimitiveDateTime>()
            .all(&self.conn)
            .await?;
        let access_history: Vec<_> = access_history_
            .into_iter()
            .chunk_by(|val| val.date())
            .into_iter()
            .map(|val| AccessHistory {
                date: val.0,
                count: val.1.count(),
            })
            .collect();
        let optional = rp_claims::Entity::find()
            .filter(rp_claims::Column::RpId.eq(consent.relying_party.id.clone()))
            .left_join(scope::Entity)
            .select_only()
            .column(scope::Column::Id)
            .column(rp_claims::Column::Optional)
            .into_tuple::<(i32, bool)>()
            .all(&self.conn)
            .await?;
        let profile = FlatSharedProfile::new_from_claims(
            shared_profile_claims,
            optional.into_iter().collect())?;
        Ok(ConsentFull {
            id: consent.id.clone(),
            status: consent_status,
            relying_party,
            created_at: consent.created_at.clone(),
            expires_at: consent.expire_at.clone(),
            original_profile: profile,
            access_history,
        })
    }

    pub async fn save_access(&self, consent_id: &Uuid) -> Result<(), DatabaseError> {
        let new_access = access_history::ActiveModel {
            id: ActiveValue::NotSet,
            consent_id: ActiveValue::Set(consent_id.clone()),
            datetime: ActiveValue::Set(get_time()),
        };
        new_access
            .save(&self.conn)
            .await
            .map_err(DatabaseError::from)?;
        Ok(())
    }

    pub async fn get_consents_for(
        &self,
        user_id: &Uuid,
    ) -> Result<Vec<ConsentPartialModel>, DatabaseError> {
        consent::Entity::find()
            .filter(consent::Column::UserId.eq(user_id.clone()))
            .left_join(relying_party::Entity)
            .left_join(consent_status::Entity)
            .order_by_asc(consent_status::Column::Id)
            .select_only()
            .columns([
                consent::Column::Id,
                consent::Column::ProfileId,
                consent::Column::CreatedAt,
                consent::Column::ExpireAt,
            ])
            .column(consent_status::Column::Name)
            .columns([
                relying_party::Column::Id,
                relying_party::Column::Name,
                relying_party::Column::Logo,
                relying_party::Column::PublicKey,
            ])
            .into_partial_model::<ConsentPartialModel>()
            .all(&self.conn)
            .await
            .map_err(DatabaseError::from)
    }

    async fn _get_consent(
        &self,
        user_id: &Uuid,
        consent_id: Uuid,
    ) -> Result<consent::Model, DatabaseError> {
        consent::Entity::find()
            .filter(consent::Column::Id.eq(consent_id.clone()))
            .filter(consent::Column::UserId.eq(user_id.clone()))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!(
                "Consent id {}",
                consent_id.to_string()
            )))
    }

    pub async fn revoke_consent(
        &self,
        user_id: &Uuid,
        consent_id: Uuid,
    ) -> Result<(), DatabaseError> {
        let consent = self._get_consent(user_id, consent_id).await?;
        let mut consent_active: consent::ActiveModel = consent.into();
        let consent_status = consent_status::Entity::find()
            .filter(consent_status::Column::Name.eq(sea_orm_active_enums::ConsentStatus::Revoked))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(
                "Consent status revoked".to_string(),
            ))?;
        consent_active.status_id = ActiveValue::Set(consent_status.id);
        consent_active.save(&self.conn).await?;
        Ok(())
    }

    pub async fn update_expiration(
        &self,
        user_id: Uuid,
        consent_id: Uuid,
        new_date: Date,
    ) -> Result<(), DatabaseError> {
        let consent = self._get_consent(&user_id, consent_id).await?;
        let mut consent_active: consent::ActiveModel = consent.into();
        consent_active.expire_at = ActiveValue::Set(new_date);
        consent_active.save(&self.conn).await?;
        Ok(())
    }

    pub async fn update_shared_claims(&self,
                                      user_id: &Uuid,
                                      consent_id: &Uuid,
                                      claims: UpdatedClaims) -> Result<(), DatabaseError> {
        let consent_exists = consent::Entity::find()
            .filter(Condition::all()
                .add(consent::Column::Id.eq(consent_id.clone()))
                .add(consent::Column::UserId.eq(user_id.clone()))).exists(&self.conn).await?;
        if !consent_exists {
            return Err(DatabaseError::NotFound("Consent".to_string()));
        }
        self.change_address_claims(&consent_id, &claims.address_claims)
            .await?;
        shared_profile_claims::Entity::delete_many()
            .filter(
                Condition::all()
                    .add(shared_profile_claims::Column::ClaimId.is_in(claims.ids.clone()))
                    .add(shared_profile_claims::Column::ConsentId.eq(consent_id.clone())),
            )
            .exec(&self.conn)
            .await?;
        Ok(())
    }

    pub async fn delete_token(&self, client_id: &Uuid, token: &String) -> Result<(), DatabaseError> {
        let model = issued_token::Entity::find()
            .filter(issued_token::Column::Token.eq(token.clone()))
            .left_join(consent::Entity)
            .filter(consent::Column::RpId.eq(client_id.clone()))
            .find_also_related(token_type::Entity)
            .one(&self.conn)
            .await?;
        if let Some((token_model, Some(token_type_m))) = model {
            match token_type_m.name {
                IssuedTokenType::Access | IssuedTokenType::ID => {
                    if let Some(refresh_token_id) = token_model.associated_refresh_token_id {
                        issued_token::Entity::delete_by_id(refresh_token_id)
                            .exec(&self.conn)
                            .await?;
                    }
                    token_model.delete(&self.conn).await?;
                }
                IssuedTokenType::Refresh => {
                    let id = token_model.id.clone();
                    let _ = token_model.delete(&self.conn).await?;
                    issued_token::Entity::delete_many()
                        .filter(issued_token::Column::AssociatedRefreshTokenId.eq(Some(id)))
                        .exec(&self.conn)
                        .await?;
                }
            }
        }
        Ok(())
    }

    pub async fn introspect_token(
        &self,
        client_id: &Uuid,
        token: &String,
        token_type: &Option<TokenType>,
    ) -> Result<Option<TokenInfoModel>, DatabaseError> {
        let mut statement = issued_token::Entity::find()
            .filter(issued_token::Column::Token.eq(token.clone()))
            .filter(issued_token::Column::ExpireAt.gt(get_time()))
            .left_join(token_type::Entity);
        if let Some(token_type) = token_type {
            statement = statement
                .filter(token_type::Column::Name.eq(token_type.to_string()))
        }
        statement
            .left_join(consent::Entity)
            .filter(consent::Column::RpId.eq(client_id.clone()))
            .into_partial_model()
            .one(&self.conn)
            .await
            .map_err(DatabaseError::from)
    }

    pub async fn get_consent_key(&self, consent_id: &Uuid) -> Result<String, DatabaseError> {
        consent::Entity::find_by_id(consent_id.clone())
            .select_only()
            .column(consent::Column::Key)
            .into_tuple::<String>()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!(
                "key for {} consent",
                consent_id.to_string()
            )))
    }

    pub async fn revoke_tokens(&self, consent_id: &Uuid) -> Result<(), DatabaseError> {
        issued_token::Entity::delete_many()
            .filter(issued_token::Column::ConsentId.eq(consent_id.clone()))
            .exec(&self.conn)
            .await?;
        Ok(())
    }

    pub async fn check_refresh_token_exists(
        &self,
        client_id: &Uuid,
        token: &String,
    ) -> Result<Option<Uuid>, DatabaseError> {
        let model = issued_token::Entity::find()
            .filter(Condition::all()
                .add(issued_token::Column::Token.eq(token.clone()))
                .add(issued_token::Column::ExpireAt.gt(get_time())))
            .left_join(consent::Entity)
            .filter(consent::Column::RpId.eq(client_id.clone()))
            .left_join(token_type::Entity)
            .filter(token_type::Column::Name.eq(IssuedTokenType::Refresh))
            .one(&self.conn)
            .await?;
        if let Some(token_model) = model {
            return Ok(Some(token_model.consent_id.clone()));
        }
        Ok(None)
    }

    pub async fn check_access_token_exists(
        &self,
        token: &String,
    ) -> Result<Option<Uuid>, DatabaseError> {
        let model = issued_token::Entity::find()
            .filter(Condition::all()
                .add(issued_token::Column::Token.eq(token.clone()))
                .add(issued_token::Column::ExpireAt.gt(get_time())))
            .left_join(token_type::Entity)
            .filter(token_type::Column::Name.eq(IssuedTokenType::Access))
            .one(&self.conn)
            .await
            .map_err(DatabaseError::from)?;
        if let Some(token_model) = model {
            return Ok(Some(token_model.consent_id.clone()));
        }
        Ok(None)
    }

    pub async fn delete_oauth_tokens(&self, consent_id: &Uuid) -> Result<(), DatabaseError> {
        let tokens = issued_token::Entity::find()
            .filter(issued_token::Column::ConsentId.eq(consent_id.clone()))
            .left_join(token_type::Entity)
            .filter(
                Condition::any()
                    .add(token_type::Column::Name.eq(IssuedTokenType::Refresh))
                    .add(token_type::Column::Name.eq(IssuedTokenType::Access)),
            )
            .all(&self.conn)
            .await?;
        let txn = self.conn.begin().await?;
        for token in tokens.into_iter() {
            token.delete(&txn).await?;
        }
        txn.commit().await?;
        Ok(())
    }

    pub async fn get_assigned_scopes(
        &self,
        token: &String,
    ) -> Result<Vec<sea_orm_active_enums::ScopeType>, DatabaseError> {
        let issued_token_model = issued_token::Entity::find()
            .filter(issued_token::Column::Token.eq(token.clone()))
            .one(&self.conn)
            .await?.ok_or(DatabaseError::NotFound("Issued token".to_string()))?;
        shared_profile_claims::Entity::find()
            .left_join(scope::Entity)
            .left_join(consent_status::Entity)
            .filter(Condition::all()
                .add(shared_profile_claims::Column::ConsentId.eq(issued_token_model.consent_id.clone()))
                .add(consent_status::Column::Name.eq(sea_orm_active_enums::ConsentStatus::Accepted)))
            .select_only()
            .column(scope::Column::Name)
            .into_tuple::<sea_orm_active_enums::ScopeType>()
            .all(&self.conn)
            .await
            .map_err(DatabaseError::from)
    }

    pub async fn get_scope_ids(&self) -> Result<ProfileScopeIds, DatabaseError> {
        let ids = scope::Entity::find().all(&self.conn).await?;
        Ok(ProfileScopeIds::from(ids))
    }

    pub async fn change_address_claims(
        &self,
        consent_id: &Uuid,
        claims_to_delete: &Vec<String>,
    ) -> Result<(), DatabaseError> {
        if !claims_to_delete.is_empty() {
            let mut claims_to_delete = claims_to_delete.clone();
            claims_to_delete.sort();
            let address_claim = scope::Entity::find()
                .filter(scope::Column::Name.eq(ScopeTypeSeaOrm::ProfileAddress))
                .one(&self.conn)
                .await?
                .ok_or(DatabaseError::NotFound("Scope address".to_string()))?;
            let all_claims = claims_to_delete == vec!["city", "country", "street", "street_number"];
            if let Some(shared_claim) = shared_profile_claims::Entity::find()
                .filter(
                    Condition::all()
                        .add(shared_profile_claims::Column::ClaimId.eq(address_claim.id.clone()))
                        .add(
                            shared_profile_claims::Column::ConsentId
                                .eq(consent_id.clone()),
                        ),
                )
                .one(&self.conn)
                .await?
            {
                if all_claims {
                    shared_claim.delete(&self.conn).await?;
                } else {
                    let mut address: Address = serde_json::from_str(&shared_claim.value)?;
                    let mut original_address: Address = serde_json::from_str(&shared_claim.original_value)?;
                    if claims_to_delete.contains(&"country".to_string()) {
                        address.country = None;
                        original_address.country = None;
                    }
                    if claims_to_delete.contains(&"city".to_string()) {
                        address.city = None;
                        original_address.city = None;
                    }
                    if claims_to_delete.contains(&"street".to_string()) {
                        address.street = None;
                        original_address.street = None;
                    }
                    if claims_to_delete.contains(&"street_number".to_string()) {
                        address.street_number = None;
                        original_address.street_number = None;
                    }
                    let value = serde_json::to_string(&address)?;
                    let original_value = serde_json::to_string(&original_address)?;
                    let mut active: shared_profile_claims::ActiveModel = shared_claim.into();
                    active.value = ActiveValue::Set(value);
                    active.original_value = ActiveValue::Set(original_value);
                    active.modified_at = ActiveValue::Set(Some(get_time()));
                    active.save(&self.conn).await?;
                }
            }
        }
        Ok(())
    }

    pub async fn get_client_by_email(&self, email: &String) -> Result<relying_party::Model, DatabaseError> {
        relying_party::Entity::find()
            .filter(relying_party::Column::ContactEmail.eq(email.clone()))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Email".to_string()))
    }

    pub async fn get_client_credentials(&self, client_id: &Uuid) -> Result<ClientCredentials, DatabaseError> {
        relying_party::Entity::find_by_id(client_id.clone())
            .left_join(verification_status::Entity)
            .select_only()
            .columns([relying_party::Column::Secret, relying_party::Column::AuthMethod,
                relying_party::Column::PublicKey])
            .column(verification_status::Column::Name)
            .into_partial_model::<ClientCredentials>()
            .one(&self.conn).await?
            .ok_or(DatabaseError::NotFound("Client".to_string()))
    }

    pub async fn registered_urls(&self, client_id: &Uuid) -> Result<Vec<String>, DatabaseError> {
        redirect_uri::Entity::find()
            .filter(redirect_uri::Column::RpId.eq(client_id.clone()))
            .select_only()
            .column(redirect_uri::Column::Uri)
            .into_tuple::<String>()
            .all(&self.conn)
        .await.map_err(DatabaseError::from)
    }

    pub async fn delete_client(&self, client_id: &Uuid) -> Result<(), DatabaseError> {
        let client = self.get_client(client_id).await?;
        client.cascade_delete(&self.conn).await?;
        Ok(())
    }

    pub async fn delete_client_scopes(&self, client_id: &Uuid, scope_ids: Vec<i32>) -> Result<(), DatabaseError> {
        let _ = rp_claims::Entity::delete_many()
            .filter(Condition::all()
                .add(rp_claims::Column::RpId.eq(client_id.clone()))
                .add(rp_claims::Column::ClaimId.is_in(scope_ids.clone()))
            )
            .exec(&self.conn)
            .await?;
        Ok(())
    }

    pub async fn update_client_scopes(&self, client_id: &Uuid, new: Vec<RequestedScope>, modified: Vec<RequestedScope>) -> Result<(), DatabaseError> {
        let mut to_insert = vec![];
        for scope in new.iter() {
            to_insert.push(rp_claims::ActiveModel {
                id: ActiveValue::NotSet,
                rp_id: ActiveValue::Set(client_id.clone()),
                claim_id: ActiveValue::Set(scope.id.clone()),
                optional: ActiveValue::Set(scope.optional),
                purpose: ActiveValue::Set(scope.purpose.clone()),
                created_at: ActiveValue::Set(get_time()),
                modified_at: Default::default(),
            });
        }
        rp_claims::Entity::insert_many(to_insert).exec(&self.conn).await?;

        for scope in modified.iter() {
            println!("{scope:?}");
            let model = rp_claims::Entity::find()
                .filter(Condition::all()
                    .add(rp_claims::Column::ClaimId.eq(scope.id.clone()))
                    .add(rp_claims::Column::RpId.eq(client_id.clone()))
                ).one(&self.conn).await?.ok_or(DatabaseError::NotFound("Updated scopes".to_string()))?;
            println!("{model:?}");
            let mut active: rp_claims::ActiveModel = model.into();
            active.purpose = ActiveValue::Set(scope.purpose.clone());
            active.optional = ActiveValue::Set(scope.optional);
            active.modified_at = ActiveValue::Set(Some(get_time()));
            active.save(&self.conn).await?;
        }
        println!("inserted");
        let client = relying_party::Entity::find_by_id(client_id.clone())
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Client".to_string()))?;
        let mut active: relying_party::ActiveModel  = client.into();
        let in_review = verification_status::Entity::find()
            .filter(verification_status::Column::Name.eq(VerificationStatus::InReview))
            .one(&self.conn).await?.ok_or(DatabaseError::FailedQuery("Verification status not found".to_string()))?;
        active.status_id = ActiveValue::Set(in_review.id.clone());
        active.modified_at = ActiveValue::Set(Some(get_time()));
        active.save(&self.conn).await?;
        Ok(())
    }

    pub async fn get_client_redirects(&self, client_id: &Uuid) -> Result<Vec<String>, DatabaseError> {
        redirect_uri::Entity::find()
            .filter(redirect_uri::Column::RpId.eq(client_id.clone()))
            .select_only()
            .column(redirect_uri::Column::Uri)
            .into_tuple::<String>()
            .all(&self.conn)
            .await.map_err(DatabaseError::from)
    }

    pub async fn update_redirects(&self, client_id: &Uuid, new_redirects: Vec<String>,
                                  to_delete: Vec<String>) -> Result<(), DatabaseError> {
        redirect_uri::Entity::delete_many()
            .filter(Condition::all()
                .add(redirect_uri::Column::RpId.eq(client_id.clone()))
                .add(redirect_uri::Column::Uri.is_in(to_delete))
            ).exec(&self.conn)
            .await?;
        let mut to_insert = vec![];
        for new_redirect in new_redirects.iter() {
            to_insert.push(
                redirect_uri::ActiveModel {
                    id: ActiveValue::NotSet,
                    rp_id: ActiveValue::Set(client_id.clone()),
                    uri: ActiveValue::Set(new_redirect.clone()),
                    created_at: ActiveValue::Set(get_time()),
                    modified_at: Default::default(),
                }
            )
        }
        redirect_uri::Entity::insert_many(to_insert).exec(&self.conn).await?;
        Ok(())
    }

    pub async fn update_client_auth(&self, client_id: &Uuid, key: String, auth_method: OidcAuthMethod) -> Result<(), DatabaseError> {
        let model = relying_party::Entity::find_by_id(client_id.clone())
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Client".to_string()))?;
        let mut active: relying_party::ActiveModel = model.into();
        active.public_key = ActiveValue::Set(Some(key));
        active.auth_method = ActiveValue::Set(auth_method);
        active.modified_at = ActiveValue::Set(Some(get_time()));
        active.save(&self.conn).await?;
        Ok(())
    }

    pub async fn update_contact_email(&self, client_id: &Uuid, email: &String) -> Result<String, DatabaseError> {
        let model = relying_party::Entity::find_by_id(client_id.clone())
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Client".to_string()))?;
        let old_email = model.contact_email.clone();
        let mut active: relying_party::ActiveModel = model.into();
        active.contact_email = ActiveValue::Set(email.clone());
        active.modified_at = ActiveValue::Set(Some(get_time()));
        active.save(&self.conn).await?;
        Ok(old_email)
    }

    pub async fn register_client(&self, client: NewClient) -> Result<Uuid, DatabaseError> {
        let client_id = Uuid::new_v4();
        let status = verification_status::Entity::find()
            .filter(verification_status::Column::Name.eq(VerificationStatus::VerificationNeeded))
            .one(&self.conn).await?.ok_or(DatabaseError::FailedQuery("Verification status not found".to_string()))?;
        let new_client = relying_party::ActiveModel {
            id: ActiveValue::Set(client_id.clone()),
            status_id: ActiveValue::Set(status.id.clone()),
            name: ActiveValue::Set(client.name.clone()),
            logo: ActiveValue::Set(client.logo.clone()),
            auth_method: ActiveValue::Set(OidcAuthMethod::ClientSecretBasic),
            contact_email: ActiveValue::Set(client.contact_email.clone()),
            created_at: ActiveValue::Set(get_time()),
            ..Default::default()
        };
        new_client.save(&self.conn).await?;
        Ok(client_id)
    }

}


#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use super::*;
    use sea_orm::{DatabaseBackend, IntoMockRow, MockDatabase, MockExecResult};
    use time::macros::{date, time};
    use entity::sea_orm_active_enums::ThemeType;
    use migration::Value;
    use crate::data_models::{ClaimName, ClaimValue, FlatSharedProfileDetail, ProfileClaim};
    use crate::database::SQLDb;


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
        let expected =  User {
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
                    created_at:  PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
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
                    created_at:  PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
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
                    created_at:  PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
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
                    created_at:  PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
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
                    created_at:  PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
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
    async fn test_get_redirects() -> Result<(), DatabaseError> {
        let rp_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [BTreeMap::from([
                    ("uri".to_string(), Value::String(Some("some_uri".to_string())),),
                ])]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_client_redirects(&rp_id).await;
        assert!(res.is_ok());
        assert!(res.unwrap().len() > 0);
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
                [  relying_party::Model {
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
            created_at:  PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            modified_at: None,
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([[rp_model]])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.get_client_by_email(&"new_email".to_string()).await;
        println!("{res:?}");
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
            created_at:  PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
            modified_at: None,
        };
        let rp_claim_model = rp_claims::Model {
            id: 1,
            rp_id,
            claim_id: 1,
            optional: false,
            purpose: "".to_string(),
            created_at:  PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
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
                                                     "city".to_string()]).await;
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
    //
    // #[actix_web::test]
    // async fn test_delete_user_works() -> Result<(), DatabaseError> {
    //     let look_up_id = Uuid::new_v4();
    //     let user_model = users::Model{
    //         id: look_up_id.clone(),
    //         auth_id: Uuid::default(),
    //         photo: None,
    //         username: None,
    //         name: None,
    //         created_at: get_time(),
    //         modified_at: None,
    //     };
    //     let conn = MockDatabase::new(DatabaseBackend::Postgres)
    //         .append_query_results([vec![user_model.clone()]])
    //         .append_query_results([vec![] as Vec<profile::Model>])
    //         .append_query_results([vec![] as Vec<user_setting::Model>])
    //         .append_exec_results([MockExecResult{ last_insert_id: 0, rows_affected: 2 }])
    //         .into_connection();
    //     let sql_db = SQLDb::new(conn);
    //     let res = sql_db.delete_user(&look_up_id).await;
    //     println!("{res:?}");
    //     assert!(res.is_ok());
    //     Ok(())
    // }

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
                [issued_token::Model{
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
        println!("{res:?}");
        assert!(res.is_ok());
        Ok(())
    }

    #[actix_web::test]
    async fn test_delete_oauth_tokens() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                [issued_token::Model{
                    id: Uuid::default(),
                    consent_id: Uuid::default(),
                    token_type_id: 1,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],

            ])
            .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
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
                [issued_token::Model{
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
                [issued_token::Model{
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
                [issued_token::Model{
                    id: Uuid::default(),
                    consent_id: Uuid::default(),
                    token_type_id: 1,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
            ])
            .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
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
                  token_type::Model{
                      id: 0,
                      name: IssuedTokenType::Access,
                  })],
            ])
            .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
            .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
            .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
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
                  token_type::Model{
                      id: 0,
                      name: IssuedTokenType::Refresh,
                  })],
            ])
            .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
            .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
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
            .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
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
                [access_history::Model{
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
            .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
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
            .append_exec_results([MockExecResult{ last_insert_id: 1, rows_affected: 1 }])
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
                    theme: ThemeType::Dark,
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: None,
                    login_history: false,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
                [user_setting::Model {
                    id: 0,
                    user_id: look_up_id,
                    theme: ThemeType::Dark,
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: None,
                    login_history: false,
                    modified_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.enable_otp(&look_up_id).await;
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
                    theme: ThemeType::Dark,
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
                    theme: ThemeType::Dark,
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
                    theme: ThemeType::Dark,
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
                    theme: ThemeType::Dark,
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
                    theme: ThemeType::Dark,
                    otp_enabled: false,
                    otp_verified: false,
                    otp_secret: Some("secret".to_string()),
                    login_history: false,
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
        let res = sql_db.try_record_login_history(&look_up_id,  PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)), "Mozilla".to_string()).await;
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
                [rp_claims::Model {
                    id: 1,
                    rp_id: look_up_id.clone(),
                    claim_id: 1,
                    optional: false,
                    purpose: "purpose".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    modified_at: None,
                }],
            ])
            .append_query_results([
                [BTreeMap::from([
                    ("optional".to_string(), Value::Bool(Some(true))),
                    ("purpose".to_string(), Value::String(Some("purpose".to_string()))),
                    ("claim_id".to_string(), Value::Int(Some(1))),
                    ("claim_name".to_string(), Value::String(Some("profile_name".to_string()))),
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
                    consent_id:  look_up_id.clone(),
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
            }] };
        let res = sql_db.create_consent(&look_up_id, &new_consent).await;
        assert!(res.is_ok());
        Ok(())
    }
    //
    // #[actix_web::test]
    // async fn test_get_last_auth() -> Result<(), DatabaseError> {
    //     let look_up_id = Uuid::new_v4();
    //     let conn = MockDatabase::new(DatabaseBackend::Postgres)
    //         .append_query_results([
    //             [consent::Model {
    //                 id: look_up_id.clone(),
    //                 rp_id: look_up_id.clone(),
    //                 user_id: look_up_id.clone(),
    //                 status_id: 1,
    //                 profile_id: look_up_id.clone(),
    //                 key: "key".to_string(),
    //                 expire_at: date!(2026-01-01),
    //                 created_at: date!(2026-01-01)
    //             }],
    //         ])
    //         .append_query_results([
    //             [BTreeMap::from([
    //                 ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
    //                 ("user_id".to_string(), Value::Uuid(Some(Uuid::default()))),
    //                 ("last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
    //             ]),
    //                 BTreeMap::from([
    //                     ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
    //                     ("user_id".to_string(), Value::Uuid(Some(Uuid::default()))),
    //                     ("last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
    //                 ])],
    //         ])
    //         .append_query_results([
    //             [BTreeMap::from([
    //                 ("id".to_string(), Value::Uuid(Some(Uuid::default()))),
    //                 ("user_id".to_string(), Value::Uuid(Some(Uuid::default()))),
    //                 ("last_authenticated".to_string(), Value::TimeDateTime(Some(PrimitiveDateTime::new(date!(2026-01-01), time!(0:00))))),
    //             ])],
    //         ])
    //         .into_connection();
    //     let sql_db = SQLDb::new(conn);
    //     let res = sql_db.get_last_auth(&look_up_id).await;
    //     println!("{res:?}");
    //     assert!(res.is_ok());
    //     Ok(())
    // }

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
                [issued_token::Model{
                    id: look_up_id.clone(),
                    consent_id: look_up_id.clone(),
                    token_type_id: 0,
                    associated_refresh_token_id: Some(look_up_id.clone()),
                    token: "token".to_string(),
                    created_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                    expire_at: PrimitiveDateTime::new(date!(2026-01-01), time!(0:00)),
                }],
                [issued_token::Model{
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
                [issued_token::Model{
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

}
