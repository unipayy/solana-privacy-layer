use solana_privacy::{PrivacyConfig, PrivacyLayer};
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize privacy layer
    let config = PrivacyConfig {
        rpc_endpoint: "https://api.mainnet-beta.solana.com".to_string(),
        routing_fee_bps: 10,
        max_hops: 3,
        timeout_seconds: 30,
    };

    let privacy_layer = PrivacyLayer::new(config)?;

    // Generate ephemeral deposit address
    println!("Generating ephemeral deposit address...");
    let deposit_address = privacy_layer.create_deposit_address().await?;
    println!("Deposit address: {}", deposit_address);

    // Execute private transfer
    let source = Pubkey::from_str("11111111111111111111111111111111")?;
    let destination = Pubkey::from_str("22222222222222222222222222222222")?;
    let amount = 1_000_000; // 0.001 SOL

    println!("\nExecuting private transfer...");
    println!("Source: {}", source);
    println!("Destination: {}", destination);
    println!("Amount: {} lamports", amount);

    let signature = privacy_layer
        .route_transaction(source, destination, amount, None)
        .await?;

    println!("\nTransfer completed!");
    println!("Signature: {}", signature);

    Ok(())
}
