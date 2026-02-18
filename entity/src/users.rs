use sea_orm::ActiveValue;
use sea_orm::entity::prelude::*;
use sea_orm::prelude::async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    #[serde(skip_deserializing)]
    pub id: Uuid,
    pub auth_id: Uuid,
    #[sea_orm(column_type = "Text", nullable)]
    pub photo: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub username: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub name: Option<String>,
    pub created_at: TimeDateTime,
    #[sea_orm(nullable)]
    pub modified_at: Option<TimeDateTime>,
    #[sea_orm(
        belongs_to,
        from = "auth_id",
        to = "id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    pub auth: HasOne<crate::auth::Entity>,
    #[sea_orm(has_many)]
    pub profiles: HasMany<crate::profile::Entity>,
    #[sea_orm(has_many)]
    pub user_settings: HasMany<crate::user_setting::Entity>,
}

#[async_trait]
impl ActiveModelBehavior for ActiveModel {
    fn new() -> Self {
        Self {
            id: ActiveValue::Set(Uuid::new_v4()),
            ..ActiveModelTrait::default()
        }
    }

    // Inserts default settings when new user is created
    async fn after_save<C>(model: Model, db: &C, insert: bool) -> Result<Model, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert {
            let user_settings = crate::user_setting::ActiveModel {
                id: ActiveValue::NotSet,
                user_id: ActiveValue::Set(model.id.clone()),
                modified_at: ActiveValue::Set(model.created_at),
                ..Default::default()
            };
            user_settings.save(db).await?;
        }
        Ok(model)
    }
}
