//! TAAS Server - Push-based telemetry receiver

use clap::Parser;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use taas_common::proto::{SendResponse, Taas, TaasServer, TelemetryData};
use tonic::{Request, Response, Status, transport::Server};
use tracing::{Level, debug, info};
use tracing_subscriber::FmtSubscriber;

#[derive(Parser, Debug)]
#[command(name = "taas_server")]
#[command(about = "TAAS server for push-based telemetry")]
struct Args {
    /// Listen address (host:port)
    #[arg(short = 'a', long, default_value = "0.0.0.0:50051")]
    listen_addr: String,
}

struct TaasService {
    received_count: Arc<AtomicU64>,
}

#[tonic::async_trait]
impl Taas for TaasService {
    async fn send(
        &self,
        request: Request<TelemetryData>,
    ) -> Result<Response<SendResponse>, Status> {
        let data = request.into_inner();
        let count = self.received_count.fetch_add(1, Ordering::Relaxed);

        debug!(
            "Received telemetry: seq={}, notifications={}",
            data.sequence_number,
            data.notification.len()
        );

        let response = SendResponse {
            success: true,
            message: format!("Received {} notifications", data.notification.len()),
            received_sequence: data.sequence_number,
        };

        if count % 10000 == 0 && count > 0 {
            info!("Total messages received: {}", count);
        }

        Ok(Response::new(response))
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let args = Args::parse();
    let addr = args.listen_addr.parse()?;

    let service = TaasService {
        received_count: Arc::new(AtomicU64::new(0)),
    };

    info!("TAAS server listening on {}", addr);

    Server::builder()
        .add_service(TaasServer::new(service))
        .serve(addr)
        .await?;

    Ok(())
}
