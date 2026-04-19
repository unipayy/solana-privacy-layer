use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use solana_sdk::pubkey::Pubkey;

use crate::error::{PrivacyError, Result};

/// Connection pool for managing ephemeral addresses
pub struct AddressPool {
    available: Arc<RwLock<Vec<Pubkey>>>,
    in_use: Arc<RwLock<HashMap<Pubkey, u64>>>,
    max_size: usize,
}

impl AddressPool {
    pub fn new(max_size: usize) -> Self {
        Self {
            available: Arc::new(RwLock::new(Vec::new())),
            in_use: Arc::new(RwLock::new(HashMap::new())),
            max_size,
        }
    }

    /// Acquire an address from the pool
    pub async fn acquire(&self) -> Result<Pubkey> {
        let mut available = self.available.write().await;
        
        if let Some(addr) = available.pop() {
            let mut in_use = self.in_use.write().await;
            in_use.insert(addr, std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs());
            Ok(addr)
        } else {
            // Generate new address if pool not at capacity
            let in_use = self.in_use.read().await;
            if in_use.len() < self.max_size {
                drop(in_use);
                let addr = Pubkey::new_unique();
                let mut in_use = self.in_use.write().await;
                in_use.insert(addr, std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs());
                Ok(addr)
            } else {
                Err(PrivacyError::RoutingFailed("Address pool exhausted".to_string()))
            }
        }
    }

    /// Release an address back to the pool
    pub async fn release(&self, addr: Pubkey) -> Result<()> {
        let mut in_use = self.in_use.write().await;
        in_use.remove(&addr);
        
        let mut available = self.available.write().await;
        if available.len() < self.max_size {
            available.push(addr);
        }
        
        Ok(())
    }

    /// Get pool statistics
    pub async fn stats(&self) -> PoolStats {
        let available = self.available.read().await;
        let in_use = self.in_use.read().await;
        
        PoolStats {
            available: available.len(),
            in_use: in_use.len(),
            total_capacity: self.max_size,
        }
    }

    /// Clean up expired addresses
    pub async fn cleanup_expired(&self, max_age_seconds: u64) -> Result<usize> {
        let mut in_use = self.in_use.write().await;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let expired: Vec<Pubkey> = in_use
            .iter()
            .filter(|(_, &timestamp)| now - timestamp > max_age_seconds)
            .map(|(addr, _)| *addr)
            .collect();
        
        let count = expired.len();
        for addr in expired {
            in_use.remove(&addr);
        }
        
        Ok(count)
    }
}

#[derive(Debug, Clone)]
pub struct PoolStats {
    pub available: usize,
    pub in_use: usize,
    pub total_capacity: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_address_pool() {
        let pool = AddressPool::new(10);
        
        let addr = pool.acquire().await.unwrap();
        let stats = pool.stats().await;
        
        assert_eq!(stats.in_use, 1);
        
        pool.release(addr).await.unwrap();
        let stats = pool.stats().await;
        
        assert_eq!(stats.available, 1);
    }
}
