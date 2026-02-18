use entity::sea_orm_active_enums::IssuedTokenType;
use entity::token_type;
use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ActiveModelTrait, EntityTrait, Set};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        token_type::ActiveModel {
            name: Set(IssuedTokenType::Access),
            ..Default::default()
        }
        .insert(db)
        .await?;

        token_type::ActiveModel {
            name: Set(IssuedTokenType::Refresh),
            ..Default::default()
        }
        .insert(db)
        .await?;

        token_type::ActiveModel {
            name: Set(IssuedTokenType::ID),
            ..Default::default()
        }
        .insert(db)
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        token_type::Entity::delete_many().exec(db).await?;
        Ok(())
    }
}
