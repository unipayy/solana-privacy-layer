use solana_privacy::mev::{MevProtection, MevPriority};
use solana_sdk::{pubkey::Pubkey, system_instruction, transaction::Transaction};

#[test]
fn test_mev_protection_initialization() {
    let mev = MevProtection::new("https://jito.wtf".to_string(), 10_000);
    
    let tip = mev.calculate_tip(MevPriority::Low);
    assert_eq!(tip, 10_000);
}

#[test]
fn test_tip_calculation() {
    let mev = MevProtection::new("https://jito.wtf".to_string(), 10_000);
    
    assert_eq!(mev.calculate_tip(MevPriority::Low), 10_000);
    assert_eq!(mev.calculate_tip(MevPriority::Medium), 20_000);
    assert_eq!(mev.calculate_tip(MevPriority::High), 50_000);
    assert_eq!(mev.calculate_tip(MevPriority::Critical), 100_000);
}

#[tokio::test]
async fn test_bundle_submission() {
    let mev = MevProtection::new("https://jito.wtf".to_string(), 10_000);
    
    let from = Pubkey::new_unique();
    let to = Pubkey::new_unique();
    
    let tx = Transaction::new_with_payer(
        &[system_instruction::transfer(&from, &to, 1_000_000)],
        Some(&from),
    );
    
    let bundle_id = mev.submit_bundle(vec![tx]).await.unwrap();
    
    assert!(!bundle_id.is_empty());
}

#[test]
fn test_priority_ordering() {
    let mev = MevProtection::new("https://jito.wtf".to_string(), 1_000);
    
    let low = mev.calculate_tip(MevPriority::Low);
    let medium = mev.calculate_tip(MevPriority::Medium);
    let high = mev.calculate_tip(MevPriority::High);
    let critical = mev.calculate_tip(MevPriority::Critical);
    
    assert!(low < medium);
    assert!(medium < high);
    assert!(high < critical);
}
