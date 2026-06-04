//! gNMI Client - Pull-based telemetry client (benchmark tool)

use clap::Parser;
use prost::Message;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use taas_common::{
    CsvReporter, MetricsCollector,
    proto::{Encoding, GNmiClient, GetRequest, Path},
};
use tokio::sync::Semaphore;
use tracing::{Level, error, info};
use tracing_subscriber::FmtSubscriber;

#[derive(Parser, Debug)]
#[command(name = "gnmi_client")]
#[command(about = "gNMI benchmark client for pull-based telemetry")]
struct Args {
    /// Server address (host:port)
    #[arg(short = 'a', long, default_value = "127.0.0.1:50051")]
    server_addr: String,

    /// Number of messages to request
    #[arg(short = 'n', long, default_value_t = 10000)]
    num_messages: u64,

    /// Number of updates per notification (payload size)
    #[arg(short = 'p', long, default_value_t = 10)]
    payload_size: usize,

    /// Concurrency level (parallel requests)
    #[arg(short = 'c', long, default_value_t = 1)]
    concurrency: u32,

    /// Output CSV file path
    #[arg(short = 'o', long)]
    output_csv: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let args = Args::parse();

    info!("Connecting to gNMI server at {}", args.server_addr);

    let client = GNmiClient::connect(format!("http://{}", args.server_addr)).await?;

    info!(
        "Starting benchmark: {} messages, concurrency={}, payload_size={}",
        args.num_messages, args.concurrency, args.payload_size
    );

    let metrics = MetricsCollector::new();
    let semaphore = Arc::new(Semaphore::new(args.concurrency as usize));

    let mut handles = Vec::with_capacity(args.num_messages as usize);

    for i in 0..args.num_messages {
        let permit = semaphore.clone().acquire_owned().await?;
        let mut client = client.clone();
        let metrics = metrics.clone_ref();

        let handle = tokio::spawn(async move {
            let request = GetRequest {
                prefix: Some(Path::default()),
                path: vec![Path {
                    elem: vec![],
                    origin: "openconfig".to_string(),
                    ..Default::default()
                }],
                r#type: 0, // ALL
                encoding: Encoding::Proto as i32,
            };

            let start = Instant::now();

            match client.get(request).await {
                Ok(response) => {
                    let latency = start.elapsed();
                    let size = response.get_ref().encoded_len();
                    metrics.record_success(latency, size);
                }
                Err(e) => {
                    error!("Request {} failed: {}", i, e);
                    metrics.record_failure();
                }
            }

            drop(permit);
        });

        handles.push(handle);
    }

    // Wait for all requests to complete
    for handle in handles {
        handle.await?;
    }

    // Compute and report statistics
    let stats = metrics.compute_stats();

    info!("=== Benchmark Results (gNMI Pull) ===");
    info!("Total requests: {}", stats.total_requests);
    info!("Successful: {}", stats.successful_requests);
    info!("Failed: {}", stats.failed_requests);
    info!("Duration: {:.2}s", stats.duration_secs);
    info!("Latency p50: {} us", stats.latency_p50_us);
    info!("Latency p95: {} us", stats.latency_p95_us);
    info!("Latency p99: {} us", stats.latency_p99_us);
    info!("Latency min: {} us", stats.latency_min_us);
    info!("Latency max: {} us", stats.latency_max_us);
    info!("Latency mean: {:.2} us", stats.latency_mean_us);
    info!("Throughput: {:.2} msg/s", stats.messages_per_sec);
    info!("Throughput: {:.2} bytes/s", stats.bytes_per_sec);
    info!("Total bytes: {}", stats.total_bytes);

    // Write CSV if requested
    if let Some(csv_path) = &args.output_csv {
        let mut reporter = CsvReporter::new(csv_path)?;
        reporter.write_record(&stats, "gNMI", "pull", args.concurrency, args.payload_size)?;
        info!("Results written to {:?}", csv_path);
    }

    Ok(())
}
