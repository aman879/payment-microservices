pub use sea_orm_migration::prelude::*;

mod m20251229_100045_create_payments;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20251229_100045_create_payments::Migration),
        ]
    }
}
