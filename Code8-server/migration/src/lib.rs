pub use sea_orm_migration::prelude::*;

mod m20220101_000001_create_tenants_table;
mod m20251218_040404_create_principals;
mod m20251218_040945_create_identities;
mod m20251218_041206_create_sessions;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_create_tenants_table::Migration),
            Box::new(m20251218_040404_create_principals::Migration),
            Box::new(m20251218_040945_create_identities::Migration),
            Box::new(m20251218_041206_create_sessions::Migration),
        ]
    }
}
