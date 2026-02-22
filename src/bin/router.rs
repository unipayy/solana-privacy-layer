use solana_privacy::{PrivacyConfig, PrivacyLayer};
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let rpc_endpoint = env::var("SOLANA_RPC_URL")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());

    let config = PrivacyConfig {
        rpc_endpoint,
        routing_fee_bps: 10,
        max_hops: 3,
        timeout_seconds: 30,
    };

    let privacy_layer = PrivacyLayer::new(config)?;

    println!("Privacy routing layer initialized");
    println!("Generating ephemeral deposit address...");

    let deposit_address = privacy_layer.create_deposit_address().await?;
    println!("Deposit address: {}", deposit_address);

    Ok(())
}
