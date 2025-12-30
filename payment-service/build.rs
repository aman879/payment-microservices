fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure()
        .build_server(true)
        .build_client(true)
        .compile_protos(
            &[
                "../proto/v1/order.proto",
                "../proto/v1/payment.proto"
            ],
            &[
                "../proto"
            ]
        )?;

    Ok(())
}
