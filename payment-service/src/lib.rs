pub mod error;
pub mod model;
pub mod db;
pub mod events;
pub mod entities;
pub mod service;
pub mod grpc;
pub mod payment {
    tonic::include_proto!("payment.v1");
}