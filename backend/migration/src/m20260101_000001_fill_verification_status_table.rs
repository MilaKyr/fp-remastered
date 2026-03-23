use entity::sea_orm_active_enums::VerificationStatus;
use entity::verification_status;
use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ActiveModelTrait, EntityTrait, Set};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        verification_status::ActiveModel {
            name: Set(VerificationStatus::Accepted),
            ..Default::default()
        }
        .insert(db)
        .await?;

        verification_status::ActiveModel {
            name: Set(VerificationStatus::Denied),
            ..Default::default()
        }
        .insert(db)
        .await?;

        verification_status::ActiveModel {
            name: Set(VerificationStatus::InReview),
            ..Default::default()
        }
        .insert(db)
        .await?;

        verification_status::ActiveModel {
            name: Set(VerificationStatus::VerificationNeeded),
            ..Default::default()
        }
            .insert(db)
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        verification_status::Entity::delete_many().exec(db).await?;
        Ok(())
    }
}
