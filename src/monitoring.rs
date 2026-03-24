use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metrics {
    pub total_transfers: u64,
    pub successful_transfers: u64,
    pub failed_transfers: u64,
    pub average_latency_ms: f64,
    pub total_volume_lamports: u64,
}

#[derive(Debug, Clone)]
pub struct MetricsCollector {
    metrics: Metrics,
    latency_samples: Vec<Duration>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        Self {
            metrics: Metrics {
                total_transfers: 0,
                successful_transfers: 0,
                failed_transfers: 0,
                average_latency_ms: 0.0,
                total_volume_lamports: 0,
            },
            latency_samples: Vec::new(),
        }
    }

    pub fn record_transfer_start(&mut self) -> TransferTimer {
        self.metrics.total_transfers += 1;
        TransferTimer::new()
    }

    pub fn record_transfer_success(&mut self, timer: TransferTimer, amount: u64) {
        self.metrics.successful_transfers += 1;
        self.metrics.total_volume_lamports += amount;
        self.record_latency(timer.elapsed());
    }

    pub fn record_transfer_failure(&mut self, _timer: TransferTimer) {
        self.metrics.failed_transfers += 1;
    }

    fn record_latency(&mut self, duration: Duration) {
        self.latency_samples.push(duration);

        if self.latency_samples.len() > 1000 {
            self.latency_samples.remove(0);
        }

        let total_ms: f64 = self
            .latency_samples
            .iter()
            .map(|d| d.as_millis() as f64)
            .sum();

        self.metrics.average_latency_ms = total_ms / self.latency_samples.len() as f64;
    }

    pub fn get_metrics(&self) -> &Metrics {
        &self.metrics
    }

    pub fn success_rate(&self) -> f64 {
        if self.metrics.total_transfers == 0 {
            return 0.0;
        }
        (self.metrics.successful_transfers as f64 / self.metrics.total_transfers as f64) * 100.0
    }
}

pub struct TransferTimer {
    start: Instant,
}

impl TransferTimer {
    fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }

    fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_collector() {
        let mut collector = MetricsCollector::new();

        let timer = collector.record_transfer_start();
        collector.record_transfer_success(timer, 1_000_000);

        assert_eq!(collector.get_metrics().total_transfers, 1);
        assert_eq!(collector.get_metrics().successful_transfers, 1);
        assert_eq!(collector.success_rate(), 100.0);
    }
}
