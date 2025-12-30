
use sea_orm::DbErr;
use thiserror::Error;
use tonic::Status;

pub type PaymentResult<T> = Result<T, PaymentError>;

#[derive(Debug, Error)]
pub enum PaymentError {
    #[error("invalid uuid")]
    InvalidUuid,

    #[error("duplicate request")]
    DuplicateRequest,

    #[error("database error")]
    Database(#[from] DbErr),

    #[error("Event bus error")]
    NatsError(#[from] async_nats::Error),

    #[error("event publish failed")]
    NatsPublish(
        #[from]
        async_nats::error::Error<async_nats::client::PublishErrorKind>
    ),

    #[error("event publish failed")]
    EventPublish,

    #[error("timeout")]
    Timeout,

    #[error("internal error")]
    Internal
}

impl From<PaymentError> for Status {
    fn from(err: PaymentError) -> Self {
        match err {
            PaymentError::InvalidUuid =>
                Status::invalid_argument("invalid uuid"),

            PaymentError::DuplicateRequest =>
                Status::already_exists("duplicate request"),

            PaymentError::Timeout =>
                Status::deadline_exceeded("payment timeout"),

            PaymentError::Database(_) =>
                Status::unavailable("database unavailable"),
            
            PaymentError::NatsError(_) =>
                Status::unavailable("Event bus error"),

            PaymentError::NatsPublish(_) => 
                Status::unavailable("event publish failed"),

            PaymentError::EventPublish =>
                Status::unavailable("event bus unavailable"),

            PaymentError::Internal =>
                Status::internal("internal error"),
        }
    }
}