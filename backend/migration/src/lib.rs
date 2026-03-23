pub use sea_orm_migration::prelude::*;

mod m20220101_000001_fill_scope;
mod m20260101_000001_fill_verification_status_table;
mod m20260201_000001_fill_consent_status;
mod m20260201_000002_fill_token_type;
mod m20260201_000003_seeding;
mod read;
mod errors;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    /// list of migration to apply
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_fill_scope::Migration),
            Box::new(m20260101_000001_fill_verification_status_table::Migration),
            Box::new(m20260201_000001_fill_consent_status::Migration),
            Box::new(m20260201_000002_fill_token_type::Migration),
            Box::new(m20260201_000003_seeding::Migration),
        ]
    }
}
