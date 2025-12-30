use async_nats::Client;
use crate::{error::{PaymentError, PaymentResult}, model::events::PaymentCompletedEvent};

pub async fn publish_payment_completed(
    nats: &Client,
    event: &PaymentCompletedEvent
) -> PaymentResult<()> {
    let payload = serde_json::to_vec(event).map_err(|_| PaymentError::EventPublish)?;

    nats.publish("payment.completed.v1", payload.into()).await?;
    Ok(())
}