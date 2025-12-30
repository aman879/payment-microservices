

use std::time::Duration;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use crate::error::PaymentResult;

pub mod payments;

pub struct DbConnection(pub DatabaseConnection);

pub async fn connect_db(url: &str) -> PaymentResult<DbConnection> {
    let mut opt = ConnectOptions::new(url);

    opt.max_connections(5)
        .max_lifetime(Duration::from_secs(3))
        .sqlx_logging(true);

    let db_connect = Database::connect(opt).await?;

    Ok(DbConnection(db_connect))    
}