use solana_privacy::{PrivacyConfig, PrivacyLayer};
use solana_sdk::pubkey::Pubkey;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = PrivacyConfig::default();
    let privacy_layer = PrivacyLayer::new(config)?;

    println!("Batch Payroll Example");
    println!("=====================\n");

    // Define payroll recipients
    let recipients = vec![
        (Pubkey::new_unique(), 1_000_000, "Alice"),
        (Pubkey::new_unique(), 1_500_000, "Bob"),
        (Pubkey::new_unique(), 2_000_000, "Charlie"),
        (Pubkey::new_unique(), 1_200_000, "Diana"),
        (Pubkey::new_unique(), 1_800_000, "Eve"),
    ];

    let total_amount: u64 = recipients.iter().map(|(_, amount, _)| amount).sum();

    println!("Payroll Summary:");
    println!("Total recipients: {}", recipients.len());
    println!("Total amount: {} lamports ({} SOL)", total_amount, total_amount as f64 / 1e9);
    println!();

    // Execute batch transfer
    println!("Processing payroll...\n");

    for (i, (recipient, amount, name)) in recipients.iter().enumerate() {
        println!("Payment {}/{}", i + 1, recipients.len());
        println!("  Recipient: {} ({})", name, recipient);
        println!("  Amount: {} lamports", amount);

        let source = Pubkey::new_unique();
        let signature = privacy_layer
            .route_transaction(source, *recipient, *amount, None)
            .await?;

        println!("  Signature: {}", signature);
        println!("  Status: ✓ Completed\n");
    }

    println!("Payroll processing complete!");
    println!("All {} payments sent successfully", recipients.len());

    Ok(())
}
