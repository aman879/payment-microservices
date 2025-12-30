use std::time::Duration;

use sea_orm::prelude::Uuid;
use tokio::time::timeout;

use crate::{db::{DbConnection, payments}, error::{PaymentError, PaymentResult}, events::publisher, model::events::PaymentCompletedEvent, payment::{PaymentStatus, ProcessPaymentRequest, ProcessPaymentResponse}};

pub struct PaymentService {
    pub db: DbConnection,
    pub nats: async_nats::Client
}
impl PaymentService {
    pub async fn process(
        &self,
        req: ProcessPaymentRequest
    ) -> PaymentResult<ProcessPaymentResponse> {
        let payment_id = Uuid::parse_str(&req.payment_id)
            .map_err(|_| PaymentError::InvalidUuid)?;

        let order_id = Uuid::parse_str(&req.order_id)
            .map_err(|_| PaymentError::InvalidUuid)?;

        let mut tx = payments::begin_tx(&self.db).await?;

        timeout(Duration::from_secs(2), async {
            payments::insert_payment(
                &mut tx, 
                payment_id, 
                order_id, 
                req.amount_cents, 
                &req.currency, 
                &req.idempotency_key
            )
            .await
        })
        .await
        .map_err(|_| PaymentError::Timeout)??;
        
        tx.commit().await?;

        let event = PaymentCompletedEvent {
            payment_id,
            order_id,
            amount_cents: req.amount_cents,
            currency: req.currency
        };

        publisher::publish_payment_completed(&self.nats, &event).await?;

        Ok(ProcessPaymentResponse { 
            payment_id: payment_id.to_string(), 
            status: PaymentStatus::Success as i32 
        })
    }
}