pub mod types;
pub mod routing;
pub mod crypto;
pub mod error;
pub mod transaction;
pub mod swap;
pub mod mev;
pub mod risk;
pub mod monitoring;
pub mod pool;
pub mod cache;
pub mod validator;

pub use types::*;
pub use routing::Router;
pub use error::{PrivacyError, Result};
pub use validator::TransactionValidator;

use solana_sdk::pubkey::Pubkey;

/// Core privacy layer interface for Solana transactions
pub struct PrivacyLayer {
    router: Router,
    config: PrivacyConfig,
}

impl PrivacyLayer {
    pub fn new(config: PrivacyConfig) -> Result<Self> {
        let router = Router::new(config.clone())?;
        Ok(Self { router, config })
    }

    /// Generate ephemeral deposit address for privacy routing
    pub async fn create_deposit_address(&self) -> Result<Pubkey> {
        self.router.generate_ephemeral_address().await
    }

    /// Route transaction through privacy layer
    pub async fn route_transaction(
        &self,
        source: Pubkey,
        destination: Pubkey,
        amount: u64,
        token_mint: Option<Pubkey>,
    ) -> Result<String> {
        self.router
            .execute_private_transfer(source, destination, amount, token_mint)
            .await
    }
}
