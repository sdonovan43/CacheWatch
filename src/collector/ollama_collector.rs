//! Ollama collector for gathering LLM metrics

use reqwest;
use serde::{Deserialize, Serialize};
use crate::telemetry::metrics::{OllamaMetrics, OllamaModel, ModelPerformanceMetrics, ResourceUsageMetrics, AllMetrics};

#[derive(Debug, Serialize, Deserialize)]
pub struct OllamaResponse {
    pub models: Vec<OllamaModel>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OllamaStatsResponse {
    pub model: String,
    pub prompt_eval_count: u32,
    pub prompt_eval_duration: f64,
    pub eval_count: u32,
    pub eval_duration: f64,
}

pub struct OllamaCollector {
    client: reqwest::Client,
    base_url: String,
}

impl OllamaCollector {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: "http://localhost:11434".to_string(),
        }
    }

    pub async fn collect(&mut self) -> Result<OllamaMetrics, Box<dyn std::error::Error>> {
        println!("Collecting Ollama metrics...\n");
        
        let response = self.client
            .get(&format!("{}/api/ps", self.base_url))
            .send()
            .await?;
            
        let ollama_response: OllamaResponse = response.json().await?;
        
        // Process and return metrics
        Ok(OllamaMetrics {
            models: ollama_response.models,
            timestamp: chrono::Utc::now(),
        })
    }

    pub async fn collect_all(&mut self) -> Result<AllMetrics, Box<dyn std::error::Error>> {
        println!("Collecting all Ollama telemetry metrics...\n");
        
        // Collect basic Ollama models
        let ollama_response = self.client
            .get(&format!("{}/api/ps", self.base_url))
            .send()
            .await?;
            
        let ollama_models: OllamaResponse = ollama_response.json().await?;
        
        // Collect performance metrics for the first model (simplified approach)
        let mut model_performance_metrics = None;
        if let Some(first_model) = ollama_models.models.first() {
            // In a real implementation, this would make actual inference calls to get performance data
            // For now, we'll simulate some performance data
            model_performance_metrics = Some(ModelPerformanceMetrics {
                model_name: first_model.name.clone(),
                tokens_per_second: 50.0, // Simulated value
                context_window_size: 2048, // Simulated value
                inference_latency_ms: 150.0, // Simulated value
                memory_usage_mb: 1024.0, // Simulated value
                timestamp: chrono::Utc::now(),
            });
        }
        
        // Collect resource usage metrics (simplified approach)
        let resource_usage_metrics = Some(ResourceUsageMetrics {
            process_cpu_usage: 25.0, // Simulated value
            process_memory_used: 512 * 1024 * 1024, // 512 MB simulated
            thread_count: 8, // Simulated value
            open_file_handles: 32, // Simulated value
            timestamp: chrono::Utc::now(),
        });
        
        Ok(AllMetrics {
            ollama_metrics: OllamaMetrics {
                models: ollama_models.models,
                timestamp: chrono::Utc::now(),
            },
            gpu_metrics: None, // Will be implemented in later phases
            system_metrics: None, // Will be implemented in later phases
            model_performance_metrics,
            resource_usage_metrics,
        })
    }
}