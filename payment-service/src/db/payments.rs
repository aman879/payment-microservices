use sea_orm::{ActiveModelTrait, ActiveValue::Set, DatabaseTransaction, TransactionTrait, prelude::Uuid};

use crate::{db::DbConnection, entities::payment, error::PaymentResult};

pub async fn insert_payment(
    tx: &DatabaseTransaction,
    payment_id: Uuid,
    order_id: Uuid,
    amount: i64,
    currency: &str,
    idempotency_key: &str
) -> PaymentResult<()> {
    let model = payment::ActiveModel {
        payment_id: Set(payment_id),
        order_id: Set(order_id),
        amount_cents: Set(amount),
        currency: Set(currency.to_string()),
        status: Set("SUCCESS".to_string()),
        idempotency_key: Set(idempotency_key.to_string()),
        ..Default::default()
    };

    model.insert(tx).await?;

    Ok(())
}

pub async fn begin_tx(db: &DbConnection) -> PaymentResult<DatabaseTransaction> {
    Ok(db.0.begin().await?)
}