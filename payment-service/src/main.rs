use std::env;

use dotenv::dotenv;
use payment_service::{db::connect_db, grpc::handler::PaymentGrpcHandler, payment, service::payment_service::PaymentService};
use tonic::transport::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    dotenv().ok();
    let database_url = env::var("DATABASE_URL")
        .map_err(|e| AppError::ConfigError(format!("DATABASE_URL not set: {}", e)))?;
    let db = connect_db(&database_url).await?;

    let nats = async_nats::connect("localhost").await?;

    let service = PaymentService {db, nats};

    let grpc = PaymentGrpcHandler { service };


    Server::builder()
        .add_service(
            payment::payment_service_server::PaymentServiceServer::new(grpc)
        )
        .serve("[::1]:50051".parse()?)
        .await?;
    Ok(())
}
