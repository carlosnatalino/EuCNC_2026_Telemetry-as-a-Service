//! TAAS Common Library
//!
//! Shared code for telemetry benchmarking system comparing
//! pull-based (gNMI) vs push-based (TAAS) protocols.

pub mod csv_output;
pub mod metrics;
pub mod payload;
pub mod proto;

pub use csv_output::CsvReporter;
pub use metrics::{BenchmarkStats, MetricsCollector};
pub use payload::PayloadGenerator;
