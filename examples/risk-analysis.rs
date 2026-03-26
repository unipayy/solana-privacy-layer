use solana_privacy::risk::RiskAnalyzer;
use solana_sdk::pubkey::Pubkey;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let analyzer = RiskAnalyzer::new();

    // Analyze a token mint
    let token_mint = Pubkey::new_unique();

    println!("Token Risk Analysis");
    println!("===================\n");
    println!("Analyzing token: {}\n", token_mint);

    let assessment = analyzer.analyze_token(token_mint).await?;

    println!("Risk Assessment Results:");
    println!("------------------------");
    println!("Overall Risk Score: {:.2}/1.00", assessment.risk_score);
    println!("Honeypot Detected: {}", assessment.is_honeypot);
    println!("Sanctioned Address: {}", assessment.is_sanctioned);
    println!("Liquidity Score: {:.2}", assessment.liquidity_score);
    println!("Holder Concentration: {:.2}", assessment.holder_concentration);

    println!("\nSafety Assessment:");
    if analyzer.is_safe_to_trade(&assessment) {
        println!("✓ Token appears safe to trade");
    } else {
        println!("✗ WARNING: High risk detected, trade with caution");
    }

    // Risk interpretation
    println!("\nRisk Level:");
    if assessment.risk_score < 0.3 {
        println!("LOW - Minimal risk detected");
    } else if assessment.risk_score < 0.6 {
        println!("MEDIUM - Moderate risk, proceed with caution");
    } else {
        println!("HIGH - Significant risk, not recommended");
    }

    Ok(())
}
