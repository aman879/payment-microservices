use tonic::{Request, Response, Status};

use crate::payment::{ProcessPaymentRequest, ProcessPaymentResponse};
use crate::service::payment_service::PaymentService;
use crate::payment::payment_service_server::PaymentService as GrpcPayment;

pub struct PaymentGrpcHandler {
    pub service: PaymentService
}

#[tonic::async_trait]
impl GrpcPayment for PaymentGrpcHandler {
    async fn process_payment(
        &self,
        req: Request<ProcessPaymentRequest>
    ) -> Result<Response<ProcessPaymentResponse>, Status> {
        let resp = self
            .service
            .process(req.into_inner())
            .await
            .map_err(Status::from)?;

        Ok(Response::new(resp))
    }
}

