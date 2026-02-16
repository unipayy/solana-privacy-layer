use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacyConfig {
    pub rpc_endpoint: String,
    pub routing_fee_bps: u16,
    pub max_hops: u8,
    pub timeout_seconds: u64,
}

impl Default for PrivacyConfig {
    fn default() -> Self {
        Self {
            rpc_endpoint: "https://api.mainnet-beta.solana.com".to_string(),
            routing_fee_bps: 10,
            max_hops: 3,
            timeout_seconds: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivateTransfer {
    pub source: Pubkey,
    pub destination: Pubkey,
    pub amount: u64,
    pub token_mint: Option<Pubkey>,
    pub ephemeral_addresses: Vec<Pubkey>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransferStatus {
    Waiting,
    Confirming,
    Exchanging,
    Sending,
    Finished,
    Failed(String),
}
