use solana_privacy::mev::{MevProtection, MevPriority};
use solana_sdk::{
    pubkey::Pubkey,
    system_instruction,
    transaction::Transaction,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize MEV protection
    let mev = MevProtection::new(
        "https://mainnet.block-engine.jito.wtf".to_string(),
        10_000, // 0.00001 SOL base tip
    );

    // Create sample transactions
    let from = Pubkey::new_unique();
    let to = Pubkey::new_unique();

    let mut tx = Transaction::new_with_payer(
        &[system_instruction::transfer(&from, &to, 1_000_000)],
        Some(&from),
    );

    println!("MEV Protection Example");
    println!("======================\n");

    // Calculate tips for different priorities
    println!("Tip calculations:");
    println!("Low priority: {} lamports", mev.calculate_tip(MevPriority::Low));
    println!("Medium priority: {} lamports", mev.calculate_tip(MevPriority::Medium));
    println!("High priority: {} lamports", mev.calculate_tip(MevPriority::High));
    println!("Critical priority: {} lamports", mev.calculate_tip(MevPriority::Critical));

    // Submit bundle
    println!("\nSubmitting transaction bundle to Jito...");
    let bundle_id = mev.submit_bundle(vec![tx]).await?;

    println!("Bundle submitted successfully!");
    println!("Bundle ID: {}", bundle_id);

    Ok(())
}
