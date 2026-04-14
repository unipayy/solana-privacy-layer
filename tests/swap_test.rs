use solana_privacy::swap::SwapEngine;
use solana_sdk::pubkey::Pubkey;

#[tokio::test]
async fn test_swap_quote_generation() {
    let engine = SwapEngine::new(50); // 0.5% slippage

    let sol_mint = Pubkey::new_unique();
    let usdc_mint = Pubkey::new_unique();
    let amount = 1_000_000_000; // 1 SOL

    let quote = engine.get_quote(sol_mint, usdc_mint, amount).await.unwrap();

    assert_eq!(quote.input_mint, sol_mint);
    assert_eq!(quote.output_mint, usdc_mint);
    assert_eq!(quote.in_amount, amount);
    assert!(quote.out_amount > 0);
    assert!(quote.price_impact_pct >= 0.0);
}

#[tokio::test]
async fn test_swap_slippage_calculation() {
    let low_slippage = SwapEngine::new(10); // 0.1%
    let high_slippage = SwapEngine::new(100); // 1.0%

    let sol_mint = Pubkey::new_unique();
    let usdc_mint = Pubkey::new_unique();
    let amount = 1_000_000_000;

    let quote_low = low_slippage.get_quote(sol_mint, usdc_mint, amount).await.unwrap();
    let quote_high = high_slippage.get_quote(sol_mint, usdc_mint, amount).await.unwrap();

    // Higher slippage should result in lower output amount
    assert!(quote_low.out_amount > quote_high.out_amount);
}

#[tokio::test]
async fn test_private_swap_execution() {
    let engine = SwapEngine::new(50);

    let sol_mint = Pubkey::new_unique();
    let usdc_mint = Pubkey::new_unique();

    let quote = engine.get_quote(sol_mint, usdc_mint, 1_000_000_000).await.unwrap();

    let source = Pubkey::new_unique();
    let destination = Pubkey::new_unique();

    let signature = engine
        .execute_private_swap(quote, source, destination)
        .await
        .unwrap();

    assert!(!signature.is_empty());
}
