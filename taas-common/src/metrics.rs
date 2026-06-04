//! Metrics collection using HdrHistogram for percentile calculations

use hdrhistogram::Histogram;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Configuration for histogram precision
const HISTOGRAM_SIGFIG: u8 = 3;
const MAX_LATENCY_US: u64 = 60_000_000; // 60 seconds max in microseconds

/// Statistics computed from benchmark run
#[derive(Debug, Clone)]
pub struct BenchmarkStats {
    pub total_requests: u64,
    pub successful_requests: u64,
    pub failed_requests: u64,
    pub total_bytes: u64,
    pub duration_secs: f64,

    // Latency percentiles (in microseconds)
    pub latency_p50_us: u64,
    pub latency_p95_us: u64,
    pub latency_p99_us: u64,
    pub latency_min_us: u64,
    pub latency_max_us: u64,
    pub latency_mean_us: f64,

    // Throughput
    pub messages_per_sec: f64,
    pub bytes_per_sec: f64,
}

/// Thread-safe metrics collector for concurrent benchmark tasks
pub struct MetricsCollector {
    latency_histogram: Arc<Mutex<Histogram<u64>>>,
    start_time: Instant,
    total_bytes: Arc<AtomicU64>,
    successful: Arc<AtomicU64>,
    failed: Arc<AtomicU64>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        let histogram = Histogram::<u64>::new_with_max(MAX_LATENCY_US, HISTOGRAM_SIGFIG)
            .expect("Failed to create histogram");

        Self {
            latency_histogram: Arc::new(Mutex::new(histogram)),
            start_time: Instant::now(),
            total_bytes: Arc::new(AtomicU64::new(0)),
            successful: Arc::new(AtomicU64::new(0)),
            failed: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Record a successful request with latency and payload size
    pub fn record_success(&self, latency: Duration, bytes: usize) {
        let latency_us = latency.as_micros() as u64;

        if let Ok(mut hist) = self.latency_histogram.lock() {
            let _ = hist.record(latency_us.min(MAX_LATENCY_US));
        }

        self.total_bytes.fetch_add(bytes as u64, Ordering::Relaxed);
        self.successful.fetch_add(1, Ordering::Relaxed);
    }

    /// Record a failed request
    pub fn record_failure(&self) {
        self.failed.fetch_add(1, Ordering::Relaxed);
    }

    /// Compute final statistics from collected metrics
    pub fn compute_stats(&self) -> BenchmarkStats {
        let duration = self.start_time.elapsed();
        let duration_secs = duration.as_secs_f64();

        let hist = self.latency_histogram.lock().unwrap();
        let total_bytes = self.total_bytes.load(Ordering::Relaxed);
        let successful = self.successful.load(Ordering::Relaxed);
        let failed = self.failed.load(Ordering::Relaxed);

        BenchmarkStats {
            total_requests: successful + failed,
            successful_requests: successful,
            failed_requests: failed,
            total_bytes,
            duration_secs,

            latency_p50_us: hist.value_at_quantile(0.50),
            latency_p95_us: hist.value_at_quantile(0.95),
            latency_p99_us: hist.value_at_quantile(0.99),
            latency_min_us: hist.min(),
            latency_max_us: hist.max(),
            latency_mean_us: hist.mean(),

            messages_per_sec: if duration_secs > 0.0 {
                successful as f64 / duration_secs
            } else {
                0.0
            },
            bytes_per_sec: if duration_secs > 0.0 {
                total_bytes as f64 / duration_secs
            } else {
                0.0
            },
        }
    }

    /// Clone for sharing across async tasks
    pub fn clone_ref(&self) -> Self {
        Self {
            latency_histogram: Arc::clone(&self.latency_histogram),
            start_time: self.start_time,
            total_bytes: Arc::clone(&self.total_bytes),
            successful: Arc::clone(&self.successful),
            failed: Arc::clone(&self.failed),
        }
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}
