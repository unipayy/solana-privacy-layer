use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    system_instruction,
    transaction::Transaction,
};

use crate::error::{PrivacyError, Result};

/// Transaction builder for privacy-preserving transfers
pub struct TransactionBuilder {
    instructions: Vec<Instruction>,
    fee_payer: Option<Pubkey>,
}

impl TransactionBuilder {
    pub fn new() -> Self {
        Self {
            instructions: Vec::new(),
            fee_payer: None,
        }
    }

    pub fn set_fee_payer(&mut self, payer: Pubkey) -> &mut Self {
        self.fee_payer = Some(payer);
        self
    }

    pub fn add_transfer(
        &mut self,
        from: Pubkey,
        to: Pubkey,
        lamports: u64,
    ) -> &mut Self {
        let instruction = system_instruction::transfer(&from, &to, lamports);
        self.instructions.push(instruction);
        self
    }

    pub fn add_spl_transfer(
        &mut self,
        source: Pubkey,
        destination: Pubkey,
        authority: Pubkey,
        amount: u64,
        decimals: u8,
    ) -> Result<&mut Self> {
        // Simulate SPL token transfer instruction
        let instruction = Instruction {
            program_id: spl_token_program_id(),
            accounts: vec![
                AccountMeta::new(source, false),
                AccountMeta::new(destination, false),
                AccountMeta::new_readonly(authority, true),
            ],
            data: encode_transfer_checked(amount, decimals),
        };
        self.instructions.push(instruction);
        Ok(self)
    }

    pub fn build(&self) -> Result<Vec<Instruction>> {
        if self.instructions.is_empty() {
            return Err(PrivacyError::InvalidConfig(
                "No instructions added".to_string(),
            ));
        }
        Ok(self.instructions.clone())
    }
}

fn spl_token_program_id() -> Pubkey {
    Pubkey::new_from_array([
        6, 221, 246, 225, 215, 101, 161, 147, 217, 203, 225, 70, 206, 235, 121, 172, 28, 180,
        133, 237, 95, 91, 55, 145, 58, 140, 245, 133, 126, 255, 0, 169,
    ])
}

fn encode_transfer_checked(amount: u64, decimals: u8) -> Vec<u8> {
    let mut data = vec![12]; // TransferChecked instruction discriminator
    data.extend_from_slice(&amount.to_le_bytes());
    data.push(decimals);
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transaction_builder() {
        let mut builder = TransactionBuilder::new();
        let from = Pubkey::new_unique();
        let to = Pubkey::new_unique();

        builder.add_transfer(from, to, 1_000_000);
        let instructions = builder.build().unwrap();

        assert_eq!(instructions.len(), 1);
    }
}
