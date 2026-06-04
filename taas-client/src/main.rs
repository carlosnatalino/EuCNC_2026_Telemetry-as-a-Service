//! TAAS Client - Push-based telemetry sender (benchmark tool)

use clap::Parser;
use prost::Message;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use taas_common::{
    CsvReporter, MetricsCollector, PayloadGenerator,
    proto::{TaasClient, TelemetryData},
};
use tokio::sync::Semaphore;
use tracing::{Level, error, info};
use tracing_subscriber::FmtSubscriber;

#[derive(Parser, Debug)]
#[command(name = "taas_client")]
#[command(about = "TAAS benchmark client for push-based telemetry")]
struct Args {
    /// Server address (host:port)
    #[arg(short = 'a', long, default_value = "127.0.0.1:50051")]
    server_addr: String,

    /// Number of messages to send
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

    /// Source identifier for this client
    #[arg(long, default_value = "taas-client-1")]
    source_id: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let args = Args::parse();

    info!("Connecting to TAAS server at {}", args.server_addr);

    let client = TaasClient::connect(format!("http://{}", args.server_addr)).await?;

    info!(
        "Starting benchmark: {} messages, concurrency={}, payload_size={}",
        args.num_messages, args.concurrency, args.payload_size
    );

    let payload_gen = PayloadGenerator::new(args.payload_size);
    let metrics = MetricsCollector::new();
    let semaphore = Arc::new(Semaphore::new(args.concurrency as usize));

    let mut handles = Vec::with_capacity(args.num_messages as usize);

    for i in 0..args.num_messages {
        let permit = semaphore.clone().acquire_owned().await?;
        let mut client = client.clone();
        let metrics = metrics.clone_ref();
        let notification = payload_gen.generate_notification(i);
        let source_id = args.source_id.clone();

        let handle = tokio::spawn(async move {
            let data = TelemetryData {
                collection_timestamp: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos() as i64,
                source_id,
                notification: vec![notification],
                sequence_number: i,
            };

            let size = data.encoded_len();
            let start = Instant::now();

            match client.send(data).await {
                Ok(_response) => {
                    let latency = start.elapsed();
                    metrics.record_success(latency, size);
                }
                Err(e) => {
                    error!("Send {} failed: {}", i, e);
                    metrics.record_failure();
                }
            }

            drop(permit);
        });

        handles.push(handle);
    }

    // Wait for all sends to complete
    for handle in handles {
        handle.await?;
    }

    // Compute and report statistics
    let stats = metrics.compute_stats();

    info!("=== Benchmark Results (TAAS Push) ===");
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
        reporter.write_record(&stats, "TAAS", "push", args.concurrency, args.payload_size)?;
        info!("Results written to {:?}", csv_path);
    }

    Ok(())
}
