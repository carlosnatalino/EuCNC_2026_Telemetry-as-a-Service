//! gNMI Server - Pull-based telemetry server (benchmark baseline)

use clap::Parser;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use taas_common::{
    PayloadGenerator,
    proto::{GNmi, GNmiServer, GetRequest, GetResponse},
};
use tonic::{Request, Response, Status, transport::Server};
use tracing::{Level, info};
use tracing_subscriber::FmtSubscriber;

#[derive(Parser, Debug)]
#[command(name = "gnmi_server")]
#[command(about = "gNMI server for pull-based telemetry benchmarking")]
struct Args {
    /// Listen address (host:port)
    #[arg(short = 'a', long, default_value = "0.0.0.0:50051")]
    listen_addr: String,

    /// Number of updates per notification (payload size)
    #[arg(short = 'p', long, default_value_t = 10)]
    payload_size: usize,
}

struct GnmiService {
    payload_gen: PayloadGenerator,
    request_count: Arc<AtomicU64>,
}

#[tonic::async_trait]
impl GNmi for GnmiService {
    async fn get(&self, _request: Request<GetRequest>) -> Result<Response<GetResponse>, Status> {
        let count = self.request_count.fetch_add(1, Ordering::Relaxed);

        // Generate response with configured payload size
        let notification = self.payload_gen.generate_notification(count);

        let response = GetResponse {
            notification: vec![notification],
        };

        if count % 10000 == 0 && count > 0 {
            info!("Processed {} requests", count);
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

    let service = GnmiService {
        payload_gen: PayloadGenerator::new(args.payload_size),
        request_count: Arc::new(AtomicU64::new(0)),
    };

    info!(
        "gNMI server listening on {} (payload_size={})",
        addr, args.payload_size
    );

    Server::builder()
        .add_service(GNmiServer::new(service))
        .serve(addr)
        .await?;

    Ok(())
}
