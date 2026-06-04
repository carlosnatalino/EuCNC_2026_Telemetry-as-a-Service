//! CSV report generation for benchmark results

use crate::metrics::BenchmarkStats;
use anyhow::Result;
use serde::Serialize;
use std::fs::File;
use std::path::Path;

#[derive(Serialize)]
pub struct CsvRecord {
    pub protocol: String,
    pub mode: String,
    pub concurrency: u32,
    pub payload_size: usize,
    pub total_messages: u64,
    pub successful_messages: u64,
    pub failed_messages: u64,
    pub duration_secs: f64,
    pub latency_p50_us: u64,
    pub latency_p95_us: u64,
    pub latency_p99_us: u64,
    pub latency_min_us: u64,
    pub latency_max_us: u64,
    pub latency_mean_us: f64,
    pub messages_per_sec: f64,
    pub bytes_per_sec: f64,
    pub total_bytes: u64,
}

pub struct CsvReporter {
    writer: csv::Writer<File>,
}

impl CsvReporter {
    pub fn new(path: &Path) -> Result<Self> {
        let file = File::create(path)?;
        let writer = csv::Writer::from_writer(file);
        Ok(Self { writer })
    }

    pub fn write_record(
        &mut self,
        stats: &BenchmarkStats,
        protocol: &str,
        mode: &str,
        concurrency: u32,
        payload_size: usize,
    ) -> Result<()> {
        let record = CsvRecord {
            protocol: protocol.to_string(),
            mode: mode.to_string(),
            concurrency,
            payload_size,
            total_messages: stats.total_requests,
            successful_messages: stats.successful_requests,
            failed_messages: stats.failed_requests,
            duration_secs: stats.duration_secs,
            latency_p50_us: stats.latency_p50_us,
            latency_p95_us: stats.latency_p95_us,
            latency_p99_us: stats.latency_p99_us,
            latency_min_us: stats.latency_min_us,
            latency_max_us: stats.latency_max_us,
            latency_mean_us: stats.latency_mean_us,
            messages_per_sec: stats.messages_per_sec,
            bytes_per_sec: stats.bytes_per_sec,
            total_bytes: stats.total_bytes,
        };

        self.writer.serialize(record)?;
        self.writer.flush()?;
        Ok(())
    }
}
