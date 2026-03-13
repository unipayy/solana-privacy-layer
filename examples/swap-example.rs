use solana_privacy::swap::SwapEngine;
use solana_sdk::pubkey::Pubkey;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize swap engine with 0.5% slippage
    let swap_engine = SwapEngine::new(50);

    // Define token mints
    let sol_mint = Pubkey::new_from_array([0; 32]); // Native SOL
    let usdc_mint = Pubkey::new_unique(); // USDC mint

    // Get swap quote
    println!("Fetching swap quote...");
    let quote = swap_engine
        .get_quote(sol_mint, usdc_mint, 1_000_000_000) // 1 SOL
        .await?;

    println!("\nSwap Quote:");
    println!("Input: {} lamports", quote.in_amount);
    println!("Output: {} tokens", quote.out_amount);
    println!("Price Impact: {:.2}%", quote.price_impact_pct);
    println!("Route hops: {}", quote.route.len());

    // Execute private swap
    let source = Pubkey::new_unique();
    let destination = Pubkey::new_unique();

    println!("\nExecuting private swap...");
    let signature = swap_engine
        .execute_private_swap(quote, source, destination)
        .await?;

    println!("Swap completed!");
    println!("Signature: {}", signature);

    Ok(())
}
