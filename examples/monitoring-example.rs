use solana_privacy::monitoring::MetricsCollector;
use std::time::Duration;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut collector = MetricsCollector::new();

    println!("Metrics Collection Example");
    println!("==========================\n");

    // Simulate transfers
    for i in 1..=10 {
        let timer = collector.record_transfer_start();

        // Simulate transfer processing
        tokio::time::sleep(Duration::from_millis(100 + i * 10)).await;

        if i % 3 == 0 {
            collector.record_transfer_failure(timer);
            println!("Transfer {} failed", i);
        } else {
            collector.record_transfer_success(timer, 1_000_000);
            println!("Transfer {} succeeded", i);
        }
    }

    println!("\nMetrics Summary:");
    println!("================");

    let metrics = collector.get_metrics();
    println!("Total transfers: {}", metrics.total_transfers);
    println!("Successful: {}", metrics.successful_transfers);
    println!("Failed: {}", metrics.failed_transfers);
    println!("Success rate: {:.2}%", collector.success_rate());
    println!("Average latency: {:.2}ms", metrics.average_latency_ms);
    println!("Total volume: {} lamports", metrics.total_volume_lamports);

    Ok(())
}
