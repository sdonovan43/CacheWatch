use cache_watch::collector::ollama_collector::OllamaCollector;
use cache_watch::storage::sqlite_storage::SqliteStorage;
use chrono::Utc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let storage = SqliteStorage::new().await?;
    
    let mut ollama_collector = OllamaCollector::new();
    
    println!("CacheWatch Rust Telemetry System started...");
    println!("Collecting metrics from Ollama server");
    println!();

    // Simple loop for collection without UI manager
    let mut collection_count = 0;
    let max_collections = 5; // For testing purposes

    loop {
        if collection_count >= max_collections {
            println!("Maximum collection count reached. Stopping...");
            break;
        }

        // Collect metrics from Ollama
        println!("Collecting Ollama metrics...");
        if let Ok(all_metrics) = ollama_collector.collect_all().await {
            // Save all collected metrics
            storage.save_ollama_metrics(&all_metrics.ollama_metrics).await?;
            
            // Save GPU metrics if available
            if let Some(gpu_metrics) = all_metrics.gpu_metrics {
                storage.save_gpu_metrics(&gpu_metrics).await?;
            }
            
            // Save system metrics if available
            if let Some(system_metrics) = all_metrics.system_metrics {
                storage.save_system_metrics(&system_metrics).await?;
            }
            
            // Save model performance metrics if available
            if let Some(performance_metrics) = all_metrics.model_performance_metrics {
                storage.save_model_performance_metrics(&performance_metrics).await?;
            }
            
            // Save resource usage metrics if available
            if let Some(resource_metrics) = all_metrics.resource_usage_metrics {
                storage.save_resource_usage_metrics(&resource_metrics).await?;
            }
        }

        println!("Metrics collected and stored at {}", Utc::now());
        
        collection_count += 1;
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await; // Wait 2 seconds between collections
    }

    println!("Collection completed successfully!");
    Ok(())
}