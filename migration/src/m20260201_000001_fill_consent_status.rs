use entity::consent_status;
use entity::sea_orm_active_enums::ConsentStatus;
use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ActiveModelTrait, EntityTrait, Set};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        consent_status::ActiveModel {
            name: Set(ConsentStatus::Accepted),
            ..Default::default()
        }
        .insert(db)
        .await?;

        consent_status::ActiveModel {
            name: Set(ConsentStatus::Denied),
            ..Default::default()
        }
        .insert(db)
        .await?;

        consent_status::ActiveModel {
            name: Set(ConsentStatus::Revoked),
            ..Default::default()
        }
        .insert(db)
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        consent_status::Entity::delete_many().exec(db).await?;
        Ok(())
    }
}
