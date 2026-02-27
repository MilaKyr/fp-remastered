use sea_orm_migration::sea_orm::{ColumnTrait, QueryFilter};
use std::collections::HashMap;
use std::env::current_dir;
use std::path::Path;
use entity::{auth, users};
use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{EntityTrait, Set};
use jwk_kit::generator::{rsa::generate_rsa_keypair_pem};
use uuid::Uuid;
use image_base64::to_base64;
use time::{Date, PrimitiveDateTime, Time};
use time::macros::format_description;
use crate::read::{backend_hash_password, documents_directory, read_file};
use crate::sea_orm::ActiveValue;


#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {

    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        let data = read_file().expect("Failed to read data");
        let date_format = format_description!("[year]-[month]-[day]");
        let time_format = format_description!("[hour]:[minute]:[second]");
        let datetime_format = format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");
        // insert RPs
        let current_dir = current_dir().expect("Failed to read current dir");
        let mut rp_ids = HashMap::new();
        let mut rps = vec![];
        let mut rp_docs = vec![];
        let mut rp_redirects = vec![];
        let mut rp_claims = vec![];
        let accepted = entity::verification_status::Entity::find()
            .filter(
                entity::verification_status::Column::Name.eq(
                    entity::sea_orm_active_enums::VerificationStatus::Accepted))
            .one(db).await?.unwrap();

        let in_review = entity::verification_status::Entity::find()
            .filter(
                entity::verification_status::Column::Name.eq(
                    entity::sea_orm_active_enums::VerificationStatus::InReview))
            .one(db).await?.unwrap();
        for rp in data.rps.iter() {
            let id = Uuid::new_v4();
            rp_ids.insert(rp.name.clone(), id.clone());
            let (_, public_key_pem) = generate_rsa_keypair_pem(2048).expect("Failed to generate rsa keypair");
            let status_id = if rp.status == entity::sea_orm_active_enums::VerificationStatus::Accepted { accepted.id } else {in_review.id};

            let logo = to_base64(Path::new(
                &current_dir.join("migration/data").join(&format!("rp_logos/{}", rp.logo_name))).to_str().unwrap());

            let active = entity::relying_party::ActiveModel {
                id: Set(id),
                status_id: Set(status_id),
                name: Set(rp.name.clone()),
                logo: Set(logo),
                secret: Set(Some(rp.secret.to_string())),
                public_key: Set(Some(public_key_pem)),
                auth_method: Set(rp.auth_method.clone()),
                contact_email: Set(rp.contact_email.clone()),
                created_at: Set(PrimitiveDateTime::new(Date::parse("2025-01-02", &date_format).unwrap(), Time::parse("12:00:00", &time_format).unwrap())),
                ..Default::default()
            };
            let path = documents_directory(id.clone()).expect("Failed to create directory for rp documents");
            for doc in rp.documents.iter() {
                rp_docs.push(entity::rp_documents::ActiveModel {
                    id: ActiveValue::NotSet,
                    rp_id: Set(id.clone()),
                    file_name: Set(doc.to_string()),
                    file_location: Set(path.display().to_string()),
                    created_at:  Set(PrimitiveDateTime::new(Date::parse("2025-01-02", &date_format).unwrap(), Time::parse("13:00:00", &time_format).unwrap())),
                    modified_at: Default::default(),
                });
            }

            for uri in rp.redirect_uri.iter() {
                rp_redirects.push(entity::redirect_uri::ActiveModel {
                    id: ActiveValue::NotSet,
                    rp_id: Set(id.clone()),
                    uri: Set(uri.to_string()),
                    created_at:  Set(PrimitiveDateTime::new(Date::parse("2025-01-02", &date_format).unwrap(), Time::parse("12:30:00", &time_format).unwrap())),
                    modified_at: Default::default(),
                });
            }


            for claim in rp.claims.iter() {
                let scope = entity::scope::Entity::find()
                    .filter(entity::scope::Column::Name.eq(claim.name.clone()))
                    .one(db).await?.unwrap();
                rp_claims.push(entity::rp_claims::ActiveModel {
                    id: ActiveValue::NotSet,
                    rp_id: Set(id.clone()),
                    claim_id: Set(scope.id.clone()),
                    optional: Set(claim.optional),
                    purpose: Set(claim.purpose.clone()),
                    created_at:  Set(PrimitiveDateTime::new(Date::parse("2025-01-02", &date_format).unwrap(), Time::parse("14:00:00", &time_format).unwrap())),
                    modified_at: Default::default(),
                });
            }

            rps.push(active);
        }
        entity::relying_party::Entity::insert_many(rps).exec(db).await?;
        entity::rp_documents::Entity::insert_many(rp_docs).exec(db).await?;
        entity::redirect_uri::Entity::insert_many(rp_redirects).exec(db).await?;
        entity::rp_claims::Entity::insert_many(rp_claims).exec(db).await?;

        // Insert users
        let mut auths = vec![];
        let mut users = vec![];
        let mut users_settings = vec![];
        let mut profiles = vec![];
        let mut profile_claims = vec![];
        let mut consents = vec![];
        let mut shared_profiles= vec![];
        let mut shared_profile_clains = vec![];
        let mut access_histories = vec![];
        for user in data.users.iter() {
            let auth_id = Uuid::new_v4();
            let user_id = Uuid::new_v4();
            let password = backend_hash_password(&user.auth.hashed_password_key);
            auths.push(
                auth::ActiveModel {
                    id: Set(auth_id.clone()),
                    email: Set(user.auth.email.clone()),
                    password: Set(password),
                    key: Set(user.auth.protected_symmetric_key.clone()),
                    registered:  Set(PrimitiveDateTime::new(Date::parse("2025-01-02", &date_format).unwrap(), Time::parse("12:00:00", &time_format).unwrap())),
                    last_authenticated: Set(PrimitiveDateTime::new(Date::parse("2026-03-02", &date_format).unwrap(), Time::parse("12:00:00", &time_format).unwrap())),
                }
            );
            users.push(users::ActiveModel {
                id: Set(user_id.clone()),
                auth_id: Set(auth_id.clone()),
                photo: Set(user.avatar.clone()),
                username: Set(user.username.clone()),
                name: Set(user.name.clone()),
                created_at: Set(PrimitiveDateTime::new(Date::parse("2025-01-02", &date_format).unwrap(), Time::parse("12:00:00", &time_format).unwrap())),
                modified_at: Default::default(),
            });
            users_settings.push(entity::user_setting::ActiveModel {
                id: ActiveValue::NotSet,
                user_id: Set(user_id.clone()),
                session_duration_sec: Default::default(),
                modified_at: Set(PrimitiveDateTime::new(Date::parse("2025-01-02", &date_format).unwrap(), Time::parse("12:00:00", &time_format).unwrap())),
                ..Default::default()
            });
            for profile in user.profiles.iter() {
                let category_model_id = match entity::category::Entity::find()
                    .filter(entity::category::Column::Name.eq(profile.category.clone()))
                    .one(db).await? {
                    Some(m) => m.id.clone(),
                    None => {
                        let active = entity::category::ActiveModel {
                            id: ActiveValue::NotSet,
                            name: Set(profile.category.clone())
                        };
                        let returned_model = entity::category::Entity::insert(active).exec_with_returning(db).await?;
                        returned_model.id.clone()
                    }
                };
                let profile_id = Uuid::new_v4();
                profiles.push(
                    entity::profile::ActiveModel {
                        id: Set(profile_id.clone()),
                        user_id: Set(user_id.clone()),
                        category_id: Set(category_model_id),
                        created_at: Set(PrimitiveDateTime::new(Date::parse("2025-01-02", &date_format).unwrap(), Time::parse("12:00:00", &time_format).unwrap())),
                        modified_at: Default::default(),
                    }
                );
                for profile_claim in profile.claims.iter() {
                    let claim_id = entity::scope::Entity::find()
                        .filter(entity::scope::Column::Name.eq(profile_claim.name.clone()))
                        .one(db).await?.unwrap();
                    profile_claims.push(
                        entity::profile_claim::ActiveModel {
                            id: Set(Uuid::new_v4()),
                            profile_id: Set(profile_id.clone()),
                            claim_id: Set(claim_id.id.clone()),
                            value: Set(profile_claim.value.clone()),
                            created_at: Set(PrimitiveDateTime::new(Date::parse("2025-01-02", &date_format).unwrap(), Time::parse("12:00:00", &time_format).unwrap())),
                            modified_at: Default::default(),
                        }
                    )
                }

                for consent in profile.shared_company.iter() {
                    let created_date = Date::parse(&consent.expires, date_format).unwrap();
                    let consent_id = Uuid::new_v4();
                    let rp_id = rp_ids.get(&consent.company).unwrap();
                    let status = entity::consent_status::Entity::find()
                        .filter(entity::consent_status::Column::Name.eq(consent.status.clone()))
                        .one(db).await?.unwrap();
                    consents.push(entity::consent::ActiveModel {
                        id: Set(consent_id),
                        rp_id: Set(rp_id.clone()),
                        user_id: Set(user_id.clone()),
                        status_id: Set(status.id.clone()),
                        key: Set(consent.key.clone()),
                        expire_at: Set(created_date.clone()),
                        created_at: Set(Date::parse(&consent.created, date_format).unwrap()),
                    });
                    let shared_profile_id = Uuid::new_v4();
                    shared_profiles.push(
                        entity::shared_profile::ActiveModel {
                            id: Set(shared_profile_id.clone()),
                            consent_id: Set(consent_id.clone()),
                            profile_id: Set(profile_id.clone())
                        }
                    );
                    for shared_claim in consent.shared_claims.iter() {
                        let claim = entity::scope::Entity::find()
                            .filter(entity::scope::Column::Name.eq(shared_claim.name.clone()))
                            .one(db).await?.unwrap();
                        shared_profile_clains.push(
                            entity::shared_profile_claims::ActiveModel {
                                id: Set(Uuid::new_v4()),
                                shared_profile_id: Set(shared_profile_id.clone()),
                                claim_id: Set(claim.id.clone()),
                                status_id: Set(status.id.clone()),
                                value: Set(shared_claim.value.clone()),
                                original_value: Set(shared_claim.original_value.clone()),
                                created_at: Set(PrimitiveDateTime::new(created_date.clone(), Time::MIDNIGHT)),
                                modified_at: Default::default(),
                            }
                        )
                    }
                    for access in consent.access_history.iter() {
                        access_histories.push(
                            entity::access_history::ActiveModel {
                                id: ActiveValue::NotSet,
                                consent_id: Set(consent_id.clone()),
                                datetime: Set(PrimitiveDateTime::parse(access, datetime_format).unwrap()),
                            }
                        );
                    }
                }
            }
        }

        auth::Entity::insert_many(auths).exec(db).await?;
        users::Entity::insert_many(users).exec(db).await?;
        entity::user_setting::Entity::insert_many(users_settings).exec(db).await?;
        entity::profile::Entity::insert_many(profiles).exec(db).await?;
        entity::profile_claim::Entity::insert_many(profile_claims).exec(db).await?;
        entity::consent::Entity::insert_many(consents).exec(db).await?;
        entity::shared_profile::Entity::insert_many(shared_profiles).exec(db).await?;
        entity::shared_profile_claims::Entity::insert_many(shared_profile_clains).exec(db).await?;
        entity::access_history::Entity::insert_many(access_histories).exec(db).await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        entity::relying_party::Entity::delete_many().exec(db).await?;
        entity::rp_documents::Entity::delete_many().exec(db).await?;
        entity::redirect_uri::Entity::delete_many().exec(db).await?;
        entity::rp_claims::Entity::delete_many().exec(db).await?;


        auth::Entity::delete_many().exec(db).await?;
        users::Entity::delete_many().exec(db).await?;
        entity::user_setting::Entity::delete_many().exec(db).await?;
        entity::profile::Entity::delete_many().exec(db).await?;
        entity::profile_claim::Entity::delete_many().exec(db).await?;
        entity::consent::Entity::delete_many().exec(db).await?;
        entity::shared_profile::Entity::delete_many().exec(db).await?;
        entity::shared_profile_claims::Entity::delete_many().exec(db).await?;
        entity::access_history::Entity::delete_many().exec(db).await?;
        Ok(())
    }
}
