pub mod partial_models;

use std::collections::{HashMap, HashSet};
use sea_orm::{ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, ActiveValue, ActiveModelTrait, QuerySelect, EntityLoaderTrait, ModelTrait, QueryOrder, JoinType, RelationTrait};
use time::ext::NumericalDuration;
use time::{OffsetDateTime, PrimitiveDateTime};
use uuid::Uuid;
use crate::data_models::{AcceptedScope, Client, Consent, NewProfile, Profile, User, LoggedUserModel, RegisteredScope, ScopeQueryResult, AccessHistoryBrief, RelyingPartyUserBrief, ConsentStatus, SharedProfileBrief, AccessHistory, SharedProfileWithOriginal, ConsentFull, TokenType, IdToken};
use crate::data_models::scope::ScopeType;
use crate::database::postgres::partial_models::{ConsentPartialModel, SharedProfileClaimsPartialModel, TokenClientInfo, TokenInfoModel};
use crate::errors::DatabaseError;
use crate::entity::*;
use crate::database::utils::{get_time, get_time_from};
use crate::entity::sea_orm_active_enums::IssuedTokenType;

#[derive(Debug, Clone)]
pub struct SQLDb {
    conn: DatabaseConnection
}

impl SQLDb {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }

    async fn _get_user(&self, user_id: &Uuid) -> Result<users::Model, DatabaseError> {
        users::Entity::find_by_id(user_id.clone()).one(&self.conn).await?
            .ok_or(DatabaseError::NotFound(format!("{}", user_id.to_string())))
    }


    pub async fn get_user(&self, user_id: &Uuid) -> Result<User, DatabaseError> {
        let user_model = self._get_user(user_id).await?;
        Ok(user_model.into())
    }

    pub async fn delete_user(&self, user_id: Uuid) -> Result<(), DatabaseError> {
        let user_model = self._get_user(&user_id).await?;
        user_model.cascade_delete(&self.conn).await?;
        Ok(())
    }

    pub async fn update_user(&self, user: User) -> Result<User, DatabaseError> {
        let user_model = self._get_user(&user.id).await?;
        let mut active_user: users::ActiveModel = user_model.into();
        active_user.name = ActiveValue::Set(user.name.clone());
        active_user.surname = ActiveValue::Set(user.surname.clone());
        active_user.modified_at = ActiveValue::Set(Some(get_time()));
        let updated_user_model: users::Model = active_user.update(&self.conn).await?;
        Ok(updated_user_model.into())
    }

    pub async fn validate_client(&self, client: &Client) -> Result<(), DatabaseError> {
        let exists = relying_party::Entity::find().filter(Condition::all()
            .add(relying_party::Column::Id.eq(client.id().clone()))
            .add(relying_party::Column::Secret.eq(client.secret.clone()))
        ).exists(&self.conn).await?;
        if !exists {
            return Err(DatabaseError::NotFound(format!("{}", client.id())))
        }
        Ok(())
    }

    pub async fn validate_redirect_url(&self, client: &Client) -> Result<(), DatabaseError> {
        let rp_uri_exists = redirect_uri::Entity::find()
            .filter(
                Condition::all()
                    .add(redirect_uri::Column::RpId.eq(client.id().clone()))
                    .add(redirect_uri::Column::Uri.eq(client.redirect_uri.clone()))
            )
            .exists(&self.conn)
            .await?;
        if !rp_uri_exists {
            return  Err(DatabaseError::NotFound("URL".to_string()));
        }
        Ok(())
    }

    pub async fn get_client_key(&self, client: &Client) -> Result<String, DatabaseError> {
        let model: relying_party::Model = relying_party::Entity::find_by_id(client.id().clone())
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Client".to_string()))?;
        Ok(model.public_key)
    }

    pub async fn get_registered_scopes(&self, client: &Client) -> Result<Vec<RegisteredScope>, DatabaseError> {
        let scopes_res: Vec<_> = rp_claims::Entity::find()
            .filter(rp_claims::Column::RpId.eq(client.id().clone()))
            .left_join(scope::Entity)
            .select_only()
            .columns([rp_claims::Column::Purpose, rp_claims::Column::Optional])
            .columns([scope::Column::Id, scope::Column::Name])
            .into_model::<ScopeQueryResult>()
            .all(&self.conn)
            .await?;
        let mut scopes = vec![];
        for res in scopes_res.into_iter() {
            scopes.push(
                RegisteredScope::try_from(res)?
            )
        }
        Ok(scopes)
    }

    pub async fn get_available_scopes(&self, consent_id: &Uuid) -> Result<Vec<AcceptedScope>, DatabaseError> {
        let mut accepted_scopes = vec![];
        let shared_profile_claims = shared_profile_claims::Entity::load()
            .with(shared_profile::Entity)
            .filter(shared_profile::Column::ConsentId.eq(consent_id.clone()))
            .with(scope::Entity)
            .all(&self.conn)
            .await?;
        for shared_profile_claims_model in shared_profile_claims.iter() {
            accepted_scopes.push(
                AcceptedScope::try_from(shared_profile_claims_model)?
            )
        }
        Ok(accepted_scopes)
    }

    pub async fn save_tokens(&self, consent_id: &Uuid, access_token: String, refresh_token: String,
                             requested_scope: &HashSet<ScopeType>) -> Result<(), DatabaseError> {
        let requested_scope: Vec<String> =
            requested_scope.into_iter().map(|sc| sc.to_string()).collect();
        let time = get_time();
        let refresh_expire_at = time.checked_add(30.days()).unwrap();
        let refresh_token_type = token_type::Entity::find().filter(
            token_type::Column::Name.eq(IssuedTokenType::Refresh)
        )
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Token type: refresh".to_string()))?;
        let model = issued_token::ActiveModel {
            id: ActiveValue::NotSet,
            consent_id: ActiveValue::Set(consent_id.clone()),
            token_type_id: ActiveValue::Set(refresh_token_type.id.clone()),
            associated_refresh_token_id: Default::default(),
            token: ActiveValue::Set(refresh_token),
            created_at: ActiveValue::Set(time),
            expire_at: ActiveValue::Set(refresh_expire_at),
        };
        let refresh_model_row = issued_token::Entity::insert(model).exec_with_returning(&self.conn).await?;
        let access_expire_at = time.checked_add(5.minutes()).unwrap();
        let access_token_type = token_type::Entity::find().filter(
            token_type::Column::Name.eq(IssuedTokenType::Access)
        )
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Token type: access".to_string()))?;
        let access_model = issued_token::ActiveModel {
            id: ActiveValue::NotSet,
            consent_id: ActiveValue::Set(consent_id.clone()),
            token_type_id: ActiveValue::Set(access_token_type.id.clone()),
            associated_refresh_token_id: ActiveValue::Set(Some(refresh_model_row.id.clone())),
            token: ActiveValue::Set(access_token),
            created_at: ActiveValue::Set(time),
            expire_at: ActiveValue::Set(access_expire_at),
        };
        access_model.save(&self.conn).await?;
        // save scopes associated with refresh_token
        let scope_models = shared_profile_claims::Entity::find()
            .left_join(scope::Entity)
            .filter(scope::Column::Name.is_in(&requested_scope))
            .all(&self.conn)
            .await?;
        let mut issued_token_claims_models = vec![];
        for scope_model in scope_models.into_iter() {
            issued_token_claims_models.push(
                issued_token_claim::ActiveModel {
                    id: ActiveValue::NotSet,
                    issued_token_id: ActiveValue::Set(refresh_model_row.id.clone()),
                    shared_profile_claim_id: ActiveValue::Set(scope_model.id.clone()),
                }
            )
        }
        issued_token_claim::Entity::insert_many(issued_token_claims_models).exec(&self.conn).await?;
        Ok(())
    }

    pub async fn create_consent(&self, user_id: &Uuid, consent: &Consent) -> Result<Uuid, DatabaseError> {
        let time = get_time();
        let expire_at = time.checked_add(30.days()).unwrap();
        let accepted = consent_status::Entity::find()
            .filter(consent_status::Column::Name.eq("accepted".to_string())).one(&self.conn).await?
            .ok_or(DatabaseError::NotFound("Accepted consent status".to_string()))?;
        let consent_active = consent::ActiveModel {
            id: ActiveValue::NotSet,
            rp_id: ActiveValue::Set(consent.rp_id),
            user_id: ActiveValue::Set(user_id.clone()),
            status_id: ActiveValue::Set(accepted.id.clone()),
            expired: ActiveValue::Set(false),
            expire_at: ActiveValue::Set(expire_at),
            created_at: ActiveValue::Set(time),
        };
        let consent_model = consent::Entity::insert(consent_active).exec_with_returning(&self.conn).await?;
        let consent_id = consent_model.id.clone();
        let shared_profile_active = shared_profile::ActiveModel {
            id: ActiveValue::NotSet,
            consent_id: ActiveValue::Set(consent_id.clone()),
            profile_id: ActiveValue::Set(consent.profile_id.clone()),
        };
        let shared_profile_model = shared_profile::Entity::insert(shared_profile_active).exec_with_returning(&self.conn).await?;
        for sc in consent.scopes.iter() {
            let scope_active = shared_profile_claims::ActiveModel {
                id: ActiveValue::NotSet,
                shared_profile_id: ActiveValue::Set(shared_profile_model.id.clone()),
                claim_id: ActiveValue::Set(sc.scope_type_id.clone()),
                status_id: ActiveValue::Set(accepted.id.clone()),
                value: ActiveValue::Set(sc.value.clone()),
                created_at: ActiveValue::Set(time),
                modified_at: Default::default(),
            };
            scope_active.save(&self.conn).await?;
        }
        Ok(consent_id)
    }

    pub async fn login_user(&self, email: &String) -> Result<LoggedUserModel,DatabaseError> {
        users::Entity::find()
            .left_join(auth::Entity)
            .filter(auth::Column::Email.eq(email.clone()))
            .select_only()
            .column(users::Column::Id)
            .columns([auth::Column::Password, auth::Column::Key])
            .into_model()
            .one(&self.conn)
            .await?.ok_or(DatabaseError::NotFound("User".to_string()))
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
        shared_profile::Entity::find()
            .filter(shared_profile::Column::ConsentId.eq(consent_id.clone()))
            .select_only()
            .column(shared_profile::Column::ConsentId)
            .into_tuple()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(consent_id.to_string()))
    }

    pub async fn check_consent_exists(&self, consent_id: &Uuid) -> Result<bool, DatabaseError> {
        consent::Entity::find_by_id(consent_id.clone()).exists(&self.conn).await.map_err(DatabaseError::from)
    }

    pub async fn user_exists(&self, user_id: &Uuid) -> Result<bool, DatabaseError> {
        users::Entity::find_by_id(user_id.clone()).exists(&self.conn).await.map_err(DatabaseError::from)
    }

    pub async fn delete_profile(&self, profile_id: Uuid) -> Result<(), DatabaseError> {
        let profile_model = profile::Entity::find_by_id(profile_id).one(&self.conn).await?
            .ok_or(DatabaseError::NotFound("Profile".to_string()))?;
        profile_model.cascade_delete(&self.conn).await?;
        Ok(())
    }

    pub async fn get_profiles_for(&self, user_id: &Uuid) -> Result<Vec<Profile>, DatabaseError> {
        let profiles = profile::Entity::load()
            .filter(profile::Column::UserId.eq(user_id.clone()))
            .with((profile_claim::Entity, scope::Entity))
            .with(category::Entity)
            .all(&self.conn)
            .await?;
        let mut user_profiles = vec![];
        for model in profiles.into_iter() {
            let profile = Profile::try_from(model)?;
            user_profiles.push(profile);
        }
        Ok(user_profiles)
    }

    pub async fn get_profile(&self, profile_id: &Uuid) -> Result<Profile, DatabaseError> {
        let profile_model = profile::Entity::load()
            .filter_by_id(profile_id.clone())
            .with(category::Entity)
            .with((profile_claim::Entity, scope::Entity))
            .one(&self.conn).await?
            .ok_or(DatabaseError::NotFound(format!("Profile {}", profile_id.to_string())))?;
        Profile::try_from(profile_model)
    }

    pub async fn update_profile(&self, profile: Profile) -> Result<Profile, DatabaseError> {
        let time = get_time();
        // update profile
        let profile_model = profile::Entity::find_by_id(profile.id.clone())
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!("Profile {}", profile.id.to_string())))?;
        let mut active_profile: profile::ActiveModel = profile_model.into();
        let new_category = category::Entity::find().filter(category::Column::Name.eq(profile.category.to_string())).one(&self.conn).await?
            .ok_or(DatabaseError::NotFound(format!("Unknown category {}", profile.category.to_string())))?;
        active_profile.category_id = ActiveValue::Set(new_category.id);
        active_profile.modified_at = ActiveValue::Set(Some(time));
        active_profile.update(&self.conn).await?;
        // update profile claims
        let profile_claims = profile_claim::Entity::find()
            .filter(profile_claim::Column::ProfileId.eq(profile.id.clone()))
            .all(&self.conn)
            .await?;
        let new_profile_claims = profile.get_details_dict();
        for profile_claim in profile_claims.into_iter() {
            match new_profile_claims.get(&profile_claim.claim_id) {
                // delete or update profile claims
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

        Ok(profile)
    }

    pub async fn create_profile(&self, new_profile: NewProfile) -> Result<Profile, DatabaseError> {
        // insert category if it does not exist, or get ID otherwise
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
                let category_model = category::Entity::insert(new_category).exec_with_returning(&self.conn).await?;
                category_model.id
            }
        };
        // create new profile
        let profile = profile::ActiveModel {
            id: ActiveValue::NotSet,
            user_id: ActiveValue::Set(new_profile.user_id.clone()),
            category_id: ActiveValue::Set(category_id),
            created_at: ActiveValue::Set(get_time()),
            modified_at: ActiveValue::Set(None),
        };
        let inserted_profile = profile::Entity::insert(profile).exec_with_returning(&self.conn).await?;
        Ok(Profile::from_new_profile(new_profile, inserted_profile.id.clone()))
    }



    pub async fn get_access_history_for_user(&self, user_id: Uuid) -> Result<Vec<AccessHistoryBrief>, DatabaseError> {
        let consents: Vec<_> = consent::Entity::load()
            .filter(consent::Column::UserId.eq(user_id.to_string()))
            .with(consent_status::Entity)
            .with(relying_party::Entity)
            .all(&self.conn)
            .await?;
        let mut access_histories = vec![];
        for consent in consents.into_iter() {
            let last_access_model = access_history::Entity::find()
                .filter(access_history::Column::ConsentId.eq(consent.id.clone()))
                .group_by(access_history::Column::ConsentId)
                .order_by_desc(access_history::Column::Datetime)
                .one(&self.conn)
                .await?;
            let last_access_date = last_access_model.and_then(|m| Some(m.datetime));
            let relying_party = consent.relying_party.clone().into_option()
                .ok_or(DatabaseError::NotFound(format!("Relying party for consent {}", consent.id.to_string())))?;
            let consent_status = consent.consent_status.clone().into_option()
                .ok_or(DatabaseError::NotFound(format!("Consent status for consent {}", consent.id.to_string())))?;
            let mut shared_profile = SharedProfileBrief::default();
            let username_claim = shared_profile_claims::Entity::find()
                .left_join(scope::Entity)
                .left_join(shared_profile::Entity)
                .filter(shared_profile::Column::ConsentId.eq(consent.id.clone()))
                .filter(scope::Column::Name.like("%name%".to_string()))
                .one(&self.conn)
                .await?;
            shared_profile.username = username_claim.and_then(|name| Some(name.value.to_string()));
            let email_claim = shared_profile_claims::Entity::find()
                .left_join(scope::Entity)
                .left_join(shared_profile::Entity)
                .filter(shared_profile::Column::ConsentId.eq(consent.id.clone()))
                .filter(scope::Column::Name.eq("email".to_string()))
                .one(&self.conn)
                .await?;
            shared_profile.email = email_claim.and_then(|email| Some(email.value.to_string()));
            let photo_claim = shared_profile_claims::Entity::find()
                .left_join(scope::Entity)
                .left_join(shared_profile::Entity)
                .filter(shared_profile::Column::ConsentId.eq(consent.id.clone()))
                .filter(scope::Column::Name.eq("photo".to_string()))
                .one(&self.conn)
                .await?;
            shared_profile.photo = photo_claim.and_then(|photo| Some(photo.value.to_string()));

            access_histories.push(
                AccessHistoryBrief {
                    profile: shared_profile,
                    relying_party: RelyingPartyUserBrief::from(&relying_party),
                    consent_status: ConsentStatus::from(consent_status.name),
                    created_at: consent.created_at.clone(),
                    expires_at: consent.expire_at.clone(),
                    last_access_date,
                }
            );
        }
        Ok(access_histories)
    }

    pub async fn get_access_history_for_consent(&self, consent_id: Uuid) -> Result<AccessHistory, DatabaseError> {
        let shared_profile = shared_profile::Entity::load()
            .filter(shared_profile::Column::ConsentId.eq(consent_id.to_string()))
            .with(profile::Entity)
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!("Shared profile for consent {}", consent_id.to_string())))?;
        let original_profile_id = shared_profile.profile.clone().into_option().and_then(|m| Some(m.id));
        let shared_claims = self.get_shared_profile_claims_with_original(&consent_id, original_profile_id).await?;
        let access_history = access_history::Entity::find()
            .filter(access_history::Column::ConsentId.eq(consent_id.to_string()))
            .select_only()
            .column(access_history::Column::Datetime)
            .into_tuple::<PrimitiveDateTime>()
            .all(&self.conn)
            .await?;
        Ok(
            AccessHistory {
                profile: shared_claims,
                access_dates: access_history,
            }
        )
    }

    async fn get_shared_profile_claims_with_original(&self, shared_profile_id: &Uuid,
                                                     original_profile_id: Option<Uuid>
    ) -> Result<Vec<SharedProfileWithOriginal>, DatabaseError> {
        let shared_profile_claim_models = shared_profile_claims::Entity::find()
            .filter(shared_profile_claims::Column::SharedProfileId.eq(shared_profile_id.clone()))
            .left_join(scope::Entity)
            .select_only()
            .column(shared_profile_claims::Column::Value)
            .columns([scope::Column::Id, scope::Column::Name])
            .into_partial_model::<SharedProfileClaimsPartialModel>()
            .all(&self.conn)
            .await?;
        let mut shared_claims = vec![];
        for shared_profile_claim_model in shared_profile_claim_models.into_iter() {
            let scope_name: ScopeType = shared_profile_claim_model.claim.name.clone().into();
            let mut original_value = None;
            if let Some(original_profile) = &original_profile_id {
                original_value = profile_claim::Entity::find()
                    .filter(profile_claim::Column::ProfileId.eq(original_profile.clone()))
                    .filter(profile_claim::Column::ClaimId.eq(shared_profile_claim_model.claim.id.clone()))
                    .one(&self.conn)
                    .await?;
            }
            shared_claims.push(
                SharedProfileWithOriginal {
                    claim_id: shared_profile_claim_model.claim.id.clone(),
                    name: scope_name,
                    shared_value: shared_profile_claim_model.value.clone(),
                    original_value: original_value.and_then(|model| Some(model.value.clone())),
                }
            );
        }
        Ok(shared_claims)
    }

    pub async fn get_consent(&self, user_id: &Uuid, consent_id: &Uuid) -> Result<ConsentFull, DatabaseError> {
        let consent = consent::Entity::find()
            .filter(consent::Column::Id.eq(consent_id.clone()))
            .filter(consent::Column::UserId.eq(user_id.clone()))
            .left_join(relying_party::Entity)
            .left_join(consent_status::Entity)
            .left_join(shared_profile::Entity)
            .select_only()
            .columns([consent::Column::Id, consent::Column::CreatedAt, consent::Column::ExpireAt])
            .column(consent_status::Column::Name)
            .columns([relying_party::Column::Id, relying_party::Column::Name, relying_party::Column::LogoBinary])
            .columns([shared_profile::Column::Id, shared_profile::Column::ProfileId])
            .into_partial_model::<ConsentPartialModel>()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!("Consent id {}", consent_id.to_string())))?;
        let shared_claims = self.get_shared_profile_claims_with_original(consent_id, consent.shared_profile.profile_id).await?;
        let consent_status = ConsentStatus::from(&consent.status.name);
        let relying_party = RelyingPartyUserBrief::from(&consent.relying_party);
        Ok(ConsentFull {
            id: consent.id.clone(),
            status: consent_status,
            relying_party,
            created_at: consent.created_at.clone(),
            expires_at: consent.expire_at.clone(),
            shared_profile: shared_claims,
        })
    }

    async fn _get_consent(&self, user_id: Uuid, consent_id: Uuid) -> Result<consent::Model, DatabaseError> {
        consent::Entity::find()
            .filter(consent::Column::Id.eq(consent_id.clone()))
            .filter(consent::Column::UserId.eq(user_id))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!("Consent id {}", consent_id.to_string())))
    }

    pub async fn revoke_consent(&self, user_id: Uuid, consent_id: Uuid) -> Result<(), DatabaseError> {
        let consent = self._get_consent(user_id, consent_id).await?;
        let mut consent_active: consent::ActiveModel = consent.into();
        let consent_status = consent_status::Entity::find()
            .filter(consent_status::Column::Name.eq(sea_orm_active_enums::ConsentStatus::Revoked))
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Consent status revoked".to_string()))?;
        consent_active.status_id = ActiveValue::Set(consent_status.id);
        consent_active.save(&self.conn).await?;
        Ok(())
    }

    pub async fn change_expiration(&self, user_id: Uuid, consent_id: Uuid, days: u32) -> Result<(), DatabaseError> {
        let consent = self._get_consent(user_id, consent_id).await?;
        let new_expiration_date = consent.created_at.checked_add((days as i64).days())
            .ok_or(DatabaseError::FailedQuery("Change expiration date".to_string()))?;
        let mut consent_active: consent::ActiveModel = consent.into();
        consent_active.expire_at = ActiveValue::Set(new_expiration_date);
        consent_active.save(&self.conn).await?;
        Ok(())
    }

    pub async fn edit_shared_claims(&self, user_id: Uuid, consent_id: Uuid, scopes: Vec<AcceptedScope>) -> Result<(), DatabaseError> {
        let consent_exists = consent::Entity::find()
            .filter(consent::Column::Id.eq(consent_id.clone()))
            .filter(consent::Column::UserId.eq(user_id))
            .exists(&self.conn)
            .await?;
        if !consent_exists {
            return Err(DatabaseError::NotFound(format!("Consent id {}", consent_id.to_string())));
        }
        let shared_profile_claims = shared_profile_claims::Entity::find()
            .right_join(shared_profile::Entity)
            .filter(shared_profile::Column::ConsentId.eq(consent_id.clone()))
            .all(&self.conn)
            .await?;
        let scopes_hm: HashMap<i32, AcceptedScope> = scopes.into_iter().map(|sc| (sc.scope_type_id.clone(), sc)).collect();
        for shared_profile_claim in shared_profile_claims.into_iter() {
            match scopes_hm.get(&shared_profile_claim.claim_id) {
                Some(accepted_scope) => {
                    let mut active: shared_profile_claims::ActiveModel = shared_profile_claim.into();
                    active.value = ActiveValue::Set(accepted_scope.value.clone());
                    active.save(&self.conn).await?;
                },
                None => { shared_profile_claim.delete(&self.conn).await?; }
            }
        }
        Ok(())
    }

    pub async fn get_consent_from_access_token(&self, access_token: &String) -> Result<Uuid, DatabaseError> {
        issued_token::Entity::find()
            .left_join(token_type::Entity)
            .filter(Condition::all()
                .add(issued_token::Column::Token.eq(access_token.clone()))
                .add(token_type::Column::Name.eq(IssuedTokenType::Access))
            )
            .select_only()
            .column(issued_token::Column::ConsentId)
            .into_tuple()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!("Access token {}", access_token.to_string())))
    }


    pub async fn delete_token(&self, client: &Client, token: &String) -> Result<(), DatabaseError> {
        let model = issued_token::Entity::find()
            .filter(issued_token::Column::Token.eq(token.clone()))
            .left_join(consent::Entity)
            .filter(consent::Column::RpId.eq(client.id.clone()))
            .find_also_related(token_type::Entity)
            .one(&self.conn)
            .await?;
        if let Some((token_model, Some(token_type_m))) = model {
            match token_type_m.name {
                IssuedTokenType::Access => { let _ = token_model.delete(&self.conn).await?; },
                IssuedTokenType::Refresh => {
                    let id = token_model.id.clone();
                    let _ = token_model.delete(&self.conn).await?;
                    issued_token::Entity::delete_many()
                        .filter(issued_token::Column::AssociatedRefreshTokenId.eq(Some(id)))
                        .exec(&self.conn)
                        .await?;
                }
                IssuedTokenType::ID => {}
            }
        }
        Ok(())
    }


    pub async fn introspect_token(&self, client: &Client, token: &String,
                                  token_type: &Option<TokenType>
    ) -> Result<Option<TokenInfoModel>, DatabaseError> {

        let mut statement = issued_token::Entity::find()
            .filter(issued_token::Column::Token.eq(token.clone()))
            .filter(issued_token::Column::ExpireAt.gt(get_time()));
        if let Some(token_type) = token_type {
            statement = statement.left_join(token_type::Entity)
                .filter(token_type::Column::Name.eq(token_type.to_string()))
        }
        statement
            .left_join(consent::Entity)
            .filter(consent::Column::RpId.eq(client.id.clone()))
            .join(JoinType::LeftJoin, consent::Relation::RelyingParty.def())
            .join(JoinType::LeftJoin, consent::Relation::SharedProfile.def())
            .into_partial_model()
            .one(&self.conn)
            .await.map_err(DatabaseError::from)
    }

    pub async fn get_token_client_info(&self, client_id: &Uuid) -> Result<TokenClientInfo, DatabaseError> {
        relying_party::Entity::find_by_id(client_id.clone())
            .into_partial_model()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound(format!("Relying party {}", &client_id)))
    }

    pub async fn save_id_token(&self, consent_id: &Uuid, token: &String, id_token: &IdToken
    ) -> Result<(), DatabaseError> {
        let created_at = OffsetDateTime::from_unix_timestamp(id_token.iat)?;
        let expire_at = OffsetDateTime::from_unix_timestamp(id_token.iat)?;
        let token_type_id = token_type::Entity::find()
            .filter(token_type::Column::Name.eq("id".to_string()))
            .select_only()
            .column(token_type::Column::Id)
            .into_tuple::<i32>()
            .one(&self.conn)
            .await?
            .ok_or(DatabaseError::NotFound("Token type: ID".to_string()))?;
        let token = issued_token::ActiveModel {
            id: ActiveValue::NotSet,
            consent_id: ActiveValue::Set(consent_id.clone()),
            token_type_id: ActiveValue::Set(token_type_id),
            associated_refresh_token_id: Default::default(),
            token: ActiveValue::Set(token.clone()),
            created_at: ActiveValue::Set(get_time_from(created_at)),
            expire_at: ActiveValue::Set(get_time_from(expire_at)),
        };
        token.save(&self.conn).await?;
        Ok(())
    }

    pub async fn check_refresh_token_exists(&self, client: &Client, token: &String) -> Result<Option<Uuid>, DatabaseError> {
        let model = issued_token::Entity::find()
            .filter(issued_token::Column::Token.eq(token.clone()))
            .left_join(consent::Entity)
            .filter(consent::Column::RpId.eq(client.id.clone()))
            .left_join(token_type::Entity)
            .filter(token_type::Column::Name.eq(IssuedTokenType::Refresh))
            .one(&self.conn)
            .await?;
        if let Some(token_model) = model {
            return Ok(Some(token_model.consent_id.clone()))
        }
        Ok(None)
    }

    pub async fn check_access_token_exists(&self, token: &String) -> Result<Option<Uuid>, DatabaseError> {
        let model = issued_token::Entity::find()
            .filter(issued_token::Column::Token.eq(token.clone()))
            .left_join(token_type::Entity)
            .filter(token_type::Column::Name.eq(IssuedTokenType::Access))
            .one(&self.conn)
            .await
            .map_err(DatabaseError::from)?;
        if let Some(token_model) = model {
            return Ok(Some(token_model.consent_id.clone()))
        }
        Ok(None)

    }

    pub async fn delete_consent_tokens(&self, consent_id: &Uuid) -> Result<(), DatabaseError> {
        let _ = issued_token::Entity::delete_many()
            .filter(issued_token::Column::ConsentId.eq(consent_id.clone()))
            .exec(&self.conn)
            .await?;
        Ok(())
    }

    pub async fn get_assigned_scope_for_token(&self, token: &String) -> Result<Vec<crate::entity::sea_orm_active_enums::ScopeType>, DatabaseError> {
        issued_token_claim::Entity::find()
            .left_join(issued_token::Entity)
            .left_join(shared_profile_claims::Entity)
            .join(JoinType::LeftJoin, shared_profile_claims::Relation::Scope.def())
            .filter(issued_token::Column::Token.eq(token.clone()))
            .select_only()
            .column(scope::Column::Name)
            .into_tuple::<crate::entity::sea_orm_active_enums::ScopeType>()
            .all(&self.conn)
            .await
            .map_err(DatabaseError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_orm::{DatabaseBackend, MockDatabase, MockExecResult};
    use crate::data_models::ClaimName;
    use crate::database::SQLDb;
    use crate::entity;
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

    #[actix_web::test]
    async fn test_delete_user_works() -> Result<(), DatabaseError> {
        let look_up_id = Uuid::new_v4();
        let user_model = users::Model{
            id: look_up_id.clone(),
            auth_id: Uuid::default(),
            photo: None,
            name: "".to_string(),
            surname: "".to_string(),
            created_at: get_time(),
            modified_at: None,
        };
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![user_model.clone()]])
            .append_query_results([vec![] as Vec<profile::Model>])
            .append_query_results([vec![] as Vec<user_setting::Model>])
            .append_exec_results([MockExecResult{ last_insert_id: 0, rows_affected: 2 }])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        let res = sql_db.delete_user(look_up_id).await;
        println!("{res:?}");
        assert!(res.is_ok());
        Ok(())
    }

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
                    audience_name: "example.com".to_string()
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
                    audience_name: "example.com".to_string()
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

    // #[actix_web::test]
    // async fn test_get_scope_works() -> Result<(), DatabaseError> {
    //     let client = Client::default();
    //     let conn = MockDatabase::new(DatabaseBackend::Postgres)
    //         .append_query_results([
    //             vec![(rp_claims::Model {
    //                     id: 1,
    //                     rp_id: client.id.clone(),
    //                     claim_id: 2,
    //                     optional: false,
    //                     purpose: "purpose 1".to_string(),
    //                     created_at: get_time(),
    //                     modified_at: None,
    //                 },
    //                   claims::Model {
    //                       id: 2,
    //                       name: "some_name".to_string(),
    //                   }),
    //                  //  rp_claims::Model {
    //                  //     id: 3,
    //                  //     rp_id: client.id.clone(),
    //                  //     claim_id: 4,
    //                  //     optional: true,
    //                  //     purpose: "purpose 2".to_string(),
    //                  //     created_at: get_time(),
    //                  //     modified_at: None,
    //                  // }
    //             ]])
    //         // .append_query_results([
    //         //     vec![,
    //         //     ]])
    //         .into_connection();
    //
    //     let sql_db = SQLDb::new(conn.clone());
    //     let expected = vec![
    //         Scope { id: 2, name: ScopeName::Email, purpose: "purpose 1".to_string(), optional: false },
    //         Scope { id: 4, name: ScopeName::Name, purpose: "purpose 2".to_string(), optional: true }
    //     ];
    //     let res = sql_db.get_scope(&client).await;
    //     println!("{:?}", conn.into_transaction_log());
    //
    //     assert!(res.is_ok());
    //     assert_eq!(res.unwrap(), expected);
    //     Ok(())
    // }

    #[actix_web::test]
    async fn test_get_scope_fails() -> Result<(), DatabaseError> {
        let client = Client::default();
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.get_registered_scopes(&client).await.is_err());
        Ok(())
    }

    #[actix_web::test]
    async fn test_get_available_scopes_works() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![shared_profile_claims::Model {
                    id: Uuid::default(),
                    shared_profile_id: Uuid::default(),
                    status_id: 1,
                    claim_id: 2,
                    value: "12345678".to_string(),
                    created_at: get_time(),
                    modified_at: Some(get_time()),
                }]])
            .append_query_results([
                vec![scope::Model {
                    id: 2,
                    name: entity::sea_orm_active_enums::ScopeType::OpenId
                },
                     scope::Model {
                         id: 4,
                         name: entity::sea_orm_active_enums::ScopeType::ProfileEmail
                     }],
            ]).into_connection();
        let sql_db = SQLDb::new(conn);
        let expected = vec![AcceptedScope{
            scope_type_id: 2,
            scope_type: ScopeType::Profile(ClaimName::Phone),
            value: "12345678".to_string(),
        }];
        let res = sql_db.get_available_scopes(&Uuid::default()).await;
        println!("{res:?}");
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
                vec![issued_token::Model{
                    id: Uuid::default(),
                    consent_id: Uuid::default(),
                    token_type_id: 0,
                    associated_refresh_token_id: None,
                    token: "token".to_string(),
                    created_at: get_time(),
                    expire_at: get_time(),
                },
                     issued_token::Model{
                         id: Uuid::default(),
                         token_type_id: 1,
                         associated_refresh_token_id: Some(Uuid::default()),
                         consent_id: Uuid::default(),
                         token: "token".to_string(),
                         created_at: get_time(),
                         expire_at: get_time(),
                     }]
            ])
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.save_tokens(&Uuid::default(), access_token, refresh_token, &HashSet::new()).await.is_ok());
        Ok(())
    }

    // #[actix_web::test]
    // async fn test_save_tokens_fails() -> Result<(), DatabaseError> {
    //     let access_token = "access".to_string();
    //     let refresh_token = "access".to_string();
    //     let conn = MockDatabase::new(DatabaseBackend::Postgres)
    //         .into_connection();
    //     let sql_db = SQLDb::new(conn);
    //     assert!(sql_db.save_tokens(&Uuid::default(), access_token, refresh_token).await.is_err());
    //     Ok(())
    // }
    //
    // #[actix_web::test]
    // async fn test_create_consent() -> Result<(), DatabaseError> {
    //     let consent_id = Uuid::new_v4();
    //     let consent = Consent {
    //         rp_id: Uuid::default(),
    //         profile_id: Uuid::default(),
    //         scopes: vec![AcceptedScope::default()],
    //     };
    //     let conn = MockDatabase::new(DatabaseBackend::Postgres)
    //         .append_query_results([
    //             vec![consent_status::Model {
    //                 id: 1,
    //                 name: "accepted".to_string()
    //             }]
    //         ])
    //         .append_query_results([vec![
    //             consent::Model {
    //                 id: consent_id.clone(),
    //                 rp_id: Uuid::default(),
    //                 profile_id: Uuid::default(),
    //                 status_id: 1,
    //                 expired: false,
    //                 expire_at: get_time(),
    //                 created_at: get_time(),
    //             }
    //         ]])
    //         .append_query_results([vec![
    //             shared_profile_claims::Model {
    //                 id: Default::default(),
    //                 consent_id: Uuid::default(),
    //                 claim_id: 0,
    //                 value: "value".to_string(),
    //                 created_at: get_time(),
    //                 modified_at: None,
    //             }
    //         ]])
    //         .into_connection();
    //     let sql_db = SQLDb::new(conn);
    //     let res = sql_db.create_consent(&consent).await;
    //     assert!(res.is_ok());
    //     assert_eq!(res.unwrap(), consent_id);
    //     Ok(())
    // }
    //
    // #[actix_web::test]
    // async fn test_create_consent_fails() -> Result<(), DatabaseError> {
    //     let conn = MockDatabase::new(DatabaseBackend::Postgres)
    //         .append_query_results([
    //             vec![consent_status::Model {
    //                 id: 1,
    //                 name: "accepted".to_string()
    //             }]
    //         ])
    //         .append_query_results([vec![] as Vec<consent::Model>])
    //         .into_connection();
    //     let sql_db = SQLDb::new(conn);
    //     let consent = Consent { rp_id: Uuid::default(), profile_id: Uuid::default(), scopes: vec![], };
    //     assert!(sql_db.create_consent(&consent).await.is_err());
    //     Ok(())
    // }

    // #[actix_web::test]
    // async fn test_login_user() -> Result<(), DatabaseError> {
    //     let user_id = Uuid::new_v4();
    //     let email = "user@example.com".to_string();
    //     let conn = MockDatabase::new(DatabaseBackend::Postgres)
    //         .append_query_results([
    //             vec![auth::Model {
    //                 id: Uuid::default(),
    //                 email: email.clone(),
    //                 password: "password".to_string(),
    //                 key: "secret_key".to_string(),
    //             }]
    //         ])
    //         .append_query_results([
    //             vec![users::Model {
    //                 id: user_id.clone(),
    //                 auth_id: Uuid::default(),
    //                 photo: None,
    //                 name: "John".to_string(),
    //                 surname: "Doe".to_string(),
    //                 created_at: get_time(),
    //                 modified_at: None,
    //             }]
    //         ])
    //         .into_connection();
    //     let sql_db = SQLDb::new(conn);
    //     let expected = (user_id, "password".to_string(), "secret_key".to_string());
    //     let logged_user = sql_db.login_user(&email).await;
    //     assert!(logged_user.is_ok());
    //     assert_eq!(logged_user.unwrap(), expected);
    //     Ok(())
    // }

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

    // #[actix_web::test]
    // async fn test_get_profile_id_from_consent() -> Result<(), DatabaseError> {
    //     let profile_id = Uuid::new_v4();
    //     let conn = MockDatabase::new(DatabaseBackend::Postgres)
    //         .append_query_results([
    //             vec![consent::Model {
    //                 id: Uuid::default(),
    //                 rp_id: Uuid::default(),
    //                 profile_id: profile_id.clone(),
    //                 status_id: 1,
    //                 expired: false,
    //                 expire_at: get_time(),
    //                 created_at: get_time(),
    //             }]
    //         ])
    //         .into_connection();
    //     let sql_db = SQLDb::new(conn);
    //     let res = sql_db.get_profile_id_from_consent(&Uuid::default()).await;
    //     assert!(res.is_ok());
    //     assert_eq!(res.unwrap(), profile_id);
    //     Ok(())
    // }

    #[actix_web::test]
    async fn test_get_profile_id_from_consent_fails() -> Result<(), DatabaseError> {
        let conn = MockDatabase::new(DatabaseBackend::Postgres)
            .into_connection();
        let sql_db = SQLDb::new(conn);
        assert!(sql_db.get_profile_id_from_consent(&Uuid::default()).await.is_err());
        Ok(())
    }


    // #[actix_web::test]
    // async fn test_check_consent_exists() -> Result<(), DatabaseError> {
    //     let profile_id = Uuid::new_v4();
    //     let conn = MockDatabase::new(DatabaseBackend::Postgres)
    //         .append_query_results([
    //             vec![consent::Model {
    //                 id: Uuid::default(),
    //                 rp_id: Uuid::default(),
    //                 profile_id: profile_id.clone(),
    //                 status_id: 1,
    //                 expired: false,
    //                 expire_at: get_time(),
    //                 created_at: get_time(),
    //             }]
    //         ])
    //         .into_connection();
    //     let sql_db = SQLDb::new(conn);
    //     let res = sql_db.check_consent_exists(&Uuid::default()).await;
    //     assert!(res.is_ok());
    //     assert!(res.unwrap());
    //     Ok(())
    // }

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

