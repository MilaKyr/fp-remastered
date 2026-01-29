use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ActiveModelTrait, EntityTrait, Set};
use entity::scope;
use entity::sea_orm_active_enums::ScopeType;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        scope::ActiveModel {
            name: Set(ScopeType::OpenId),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::OfflineAccess),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfileName),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfileTitle),
            ..Default::default()
        }
            .insert(db)
            .await?;
        scope::ActiveModel {
            name: Set(ScopeType::ProfilePhoto),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfileSurname),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfileOccupation),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfileDateOfBirth),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfileCompany),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfileEmail),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfileAddress),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfilePhone),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfileUsername),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::ProfileGender),
            ..Default::default()
        }
            .insert(db)
            .await?;

        scope::ActiveModel {
            name: Set(ScopeType::AuthTime),
            ..Default::default()
        }
            .insert(db)
            .await?;
        Ok(())

    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        scope::Entity::delete_many().exec(db).await?;
        Ok(())
    }
}
