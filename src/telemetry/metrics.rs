//! Telemetry metrics data structures

use serde::{Deserialize, Serialize};
use chrono::DateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaModel {
    pub name: String,
    pub size: i64, // Changed from u64 to i64 for SQLx compatibility
    pub modified_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaMetrics {
    pub models: Vec<OllamaModel>,
    pub timestamp: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuMetrics {
    pub gpu_utilization: f64,
    pub memory_used: i64,
    pub memory_total: i64,
    pub temperature: f64,
    pub timestamp: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub cpu_usage: f64,
    pub memory_used: i64,
    pub memory_total: i64,
    pub timestamp: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPerformanceMetrics {
    pub model_name: String,
    pub tokens_per_second: f64,
    pub context_window_size: u32,
    pub inference_latency_ms: f64,
    pub memory_usage_mb: f64,
    pub timestamp: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsageMetrics {
    pub process_cpu_usage: f64,
    pub process_memory_used: i64,
    pub thread_count: u32,
    pub open_file_handles: u32,
    pub timestamp: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllMetrics {
    pub ollama_metrics: OllamaMetrics,
    pub gpu_metrics: Option<GpuMetrics>,
    pub system_metrics: Option<SystemMetrics>,
    pub model_performance_metrics: Option<ModelPerformanceMetrics>,
    pub resource_usage_metrics: Option<ResourceUsageMetrics>,
}
