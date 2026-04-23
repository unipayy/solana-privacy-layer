use solana_privacy::validator::TransactionValidator;
use solana_sdk::pubkey::Pubkey;

#[test]
fn test_validator_initialization() {
    let validator = TransactionValidator::default();
    
    let amount = 1_000_000;
    assert!(validator.validate_amount(amount).is_ok());
}

#[test]
fn test_amount_validation() {
    let validator = TransactionValidator::new(1_000, 1_000_000_000);
    
    // Valid amounts
    assert!(validator.validate_amount(1_000).is_ok());
    assert!(validator.validate_amount(500_000).is_ok());
    assert!(validator.validate_amount(1_000_000_000).is_ok());
    
    // Invalid amounts
    assert!(validator.validate_amount(999).is_err());
    assert!(validator.validate_amount(1_000_000_001).is_err());
}

#[test]
fn test_address_validation() {
    let validator = TransactionValidator::default();
    
    // Valid address
    let valid_addr = Pubkey::new_unique();
    assert!(validator.validate_address(&valid_addr).is_ok());
    
    // Invalid address (default/zero)
    let invalid_addr = Pubkey::default();
    assert!(validator.validate_address(&invalid_addr).is_err());
}

#[test]
fn test_transfer_validation() {
    let validator = TransactionValidator::default();
    
    let source = Pubkey::new_unique();
    let dest = Pubkey::new_unique();
    let amount = 1_000_000;
    
    // Valid transfer
    assert!(validator.validate_transfer(&source, &dest, amount).is_ok());
    
    // Invalid: same source and destination
    assert!(validator.validate_transfer(&source, &source, amount).is_err());
    
    // Invalid: default address
    let default_addr = Pubkey::default();
    assert!(validator.validate_transfer(&default_addr, &dest, amount).is_err());
    
    // Invalid: amount too small
    assert!(validator.validate_transfer(&source, &dest, 100).is_err());
}

#[test]
fn test_batch_validation() {
    let validator = TransactionValidator::default();
    
    let recipients = vec![
        (Pubkey::new_unique(), 1_000_000),
        (Pubkey::new_unique(), 2_000_000),
        (Pubkey::new_unique(), 3_000_000),
    ];
    
    // Valid batch
    assert!(validator.validate_batch(&recipients, 10).is_ok());
    
    // Invalid: too many recipients
    assert!(validator.validate_batch(&recipients, 2).is_err());
    
    // Invalid: empty batch
    assert!(validator.validate_batch(&[], 10).is_err());
}

#[test]
fn test_batch_with_invalid_recipient() {
    let validator = TransactionValidator::default();
    
    let recipients = vec![
        (Pubkey::new_unique(), 1_000_000),
        (Pubkey::default(), 2_000_000), // Invalid address
        (Pubkey::new_unique(), 3_000_000),
    ];
    
    assert!(validator.validate_batch(&recipients, 10).is_err());
}

#[test]
fn test_batch_with_invalid_amount() {
    let validator = TransactionValidator::default();
    
    let recipients = vec![
        (Pubkey::new_unique(), 1_000_000),
        (Pubkey::new_unique(), 100), // Amount too small
        (Pubkey::new_unique(), 3_000_000),
    ];
    
    assert!(validator.validate_batch(&recipients, 10).is_err());
}

#[test]
fn test_custom_limits() {
    let validator = TransactionValidator::new(10_000, 100_000_000);
    
    assert!(validator.validate_amount(10_000).is_ok());
    assert!(validator.validate_amount(50_000_000).is_ok());
    assert!(validator.validate_amount(100_000_000).is_ok());
    
    assert!(validator.validate_amount(9_999).is_err());
    assert!(validator.validate_amount(100_000_001).is_err());
}
