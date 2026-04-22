use solana_sdk::pubkey::Pubkey;
use crate::error::{PrivacyError, Result};

/// Validator for transaction parameters
pub struct TransactionValidator {
    min_amount: u64,
    max_amount: u64,
}

impl TransactionValidator {
    pub fn new(min_amount: u64, max_amount: u64) -> Self {
        Self {
            min_amount,
            max_amount,
        }
    }

    pub fn default() -> Self {
        Self {
            min_amount: 1_000,           // 0.000001 SOL
            max_amount: 1_000_000_000_000, // 1000 SOL
        }
    }

    /// Validate transfer amount
    pub fn validate_amount(&self, amount: u64) -> Result<()> {
        if amount < self.min_amount {
            return Err(PrivacyError::InvalidConfig(
                format!("Amount {} is below minimum {}", amount, self.min_amount)
            ));
        }

        if amount > self.max_amount {
            return Err(PrivacyError::InvalidConfig(
                format!("Amount {} exceeds maximum {}", amount, self.max_amount)
            ));
        }

        Ok(())
    }

    /// Validate Solana address
    pub fn validate_address(&self, address: &Pubkey) -> Result<()> {
        // Check if address is not default/zero
        if address == &Pubkey::default() {
            return Err(PrivacyError::InvalidPublicKey(
                "Address cannot be default/zero".to_string()
            ));
        }

        Ok(())
    }

    /// Validate transfer parameters
    pub fn validate_transfer(
        &self,
        source: &Pubkey,
        destination: &Pubkey,
        amount: u64,
    ) -> Result<()> {
        self.validate_address(source)?;
        self.validate_address(destination)?;
        self.validate_amount(amount)?;

        // Ensure source and destination are different
        if source == destination {
            return Err(PrivacyError::InvalidConfig(
                "Source and destination cannot be the same".to_string()
            ));
        }

        Ok(())
    }

    /// Validate batch transfer recipients
    pub fn validate_batch(
        &self,
        recipients: &[(Pubkey, u64)],
        max_recipients: usize,
    ) -> Result<()> {
        if recipients.is_empty() {
            return Err(PrivacyError::InvalidConfig(
                "No recipients provided".to_string()
            ));
        }

        if recipients.len() > max_recipients {
            return Err(PrivacyError::InvalidConfig(
                format!("Too many recipients: {} (max: {})", recipients.len(), max_recipients)
            ));
        }

        for (i, (address, amount)) in recipients.iter().enumerate() {
            self.validate_address(address)
                .map_err(|e| PrivacyError::InvalidConfig(
                    format!("Recipient {}: {}", i, e)
                ))?;
            
            self.validate_amount(*amount)
                .map_err(|e| PrivacyError::InvalidConfig(
                    format!("Recipient {}: {}", i, e)
                ))?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_amount() {
        let validator = TransactionValidator::default();

        assert!(validator.validate_amount(1_000_000).is_ok());
        assert!(validator.validate_amount(500).is_err());
        assert!(validator.validate_amount(2_000_000_000_000).is_err());
    }

    #[test]
    fn test_validate_address() {
        let validator = TransactionValidator::default();

        let valid_addr = Pubkey::new_unique();
        assert!(validator.validate_address(&valid_addr).is_ok());

        let invalid_addr = Pubkey::default();
        assert!(validator.validate_address(&invalid_addr).is_err());
    }

    #[test]
    fn test_validate_transfer() {
        let validator = TransactionValidator::default();

        let source = Pubkey::new_unique();
        let dest = Pubkey::new_unique();

        assert!(validator.validate_transfer(&source, &dest, 1_000_000).is_ok());
        assert!(validator.validate_transfer(&source, &source, 1_000_000).is_err());
    }
}
