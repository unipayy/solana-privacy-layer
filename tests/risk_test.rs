use solana_privacy::risk::{RiskAnalyzer, RiskAssessment};
use solana_sdk::pubkey::Pubkey;

#[tokio::test]
async fn test_risk_analyzer_initialization() {
    let analyzer = RiskAnalyzer::new();
    let mint = Pubkey::new_unique();
    
    let assessment = analyzer.analyze_token(mint).await.unwrap();
    
    assert_eq!(assessment.address, mint);
    assert!(assessment.risk_score >= 0.0 && assessment.risk_score <= 1.0);
}

#[tokio::test]
async fn test_safe_token_assessment() {
    let analyzer = RiskAnalyzer::new();
    
    let safe_assessment = RiskAssessment {
        address: Pubkey::new_unique(),
        risk_score: 0.2,
        is_honeypot: false,
        is_sanctioned: false,
        liquidity_score: 0.9,
        holder_concentration: 0.2,
    };
    
    assert!(analyzer.is_safe_to_trade(&safe_assessment));
}

#[tokio::test]
async fn test_risky_token_assessment() {
    let analyzer = RiskAnalyzer::new();
    
    let risky_assessment = RiskAssessment {
        address: Pubkey::new_unique(),
        risk_score: 0.8,
        is_honeypot: false,
        is_sanctioned: false,
        liquidity_score: 0.3,
        holder_concentration: 0.9,
    };
    
    assert!(!analyzer.is_safe_to_trade(&risky_assessment));
}

#[tokio::test]
async fn test_honeypot_detection() {
    let analyzer = RiskAnalyzer::new();
    
    let honeypot_assessment = RiskAssessment {
        address: Pubkey::new_unique(),
        risk_score: 1.0,
        is_honeypot: true,
        is_sanctioned: false,
        liquidity_score: 0.5,
        holder_concentration: 0.5,
    };
    
    assert!(!analyzer.is_safe_to_trade(&honeypot_assessment));
    assert_eq!(honeypot_assessment.risk_score, 1.0);
}

#[tokio::test]
async fn test_sanctioned_address() {
    let analyzer = RiskAnalyzer::new();
    
    let sanctioned_assessment = RiskAssessment {
        address: Pubkey::new_unique(),
        risk_score: 1.0,
        is_honeypot: false,
        is_sanctioned: true,
        liquidity_score: 0.8,
        holder_concentration: 0.3,
    };
    
    assert!(!analyzer.is_safe_to_trade(&sanctioned_assessment));
}
