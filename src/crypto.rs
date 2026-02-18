use ed25519_dalek::{Keypair, PublicKey, SecretKey, Signer};
use rand::rngs::OsRng;
use sha2::{Digest, Sha256};
use solana_sdk::pubkey::Pubkey;

use crate::error::{PrivacyError, Result};

/// Generate ephemeral keypair for privacy routing
pub fn generate_ephemeral_keypair() -> Result<Keypair> {
    let mut csprng = OsRng;
    Ok(Keypair::generate(&mut csprng))
}

/// Derive deterministic address from seed
pub fn derive_address(seed: &[u8], index: u32) -> Result<Pubkey> {
    let mut hasher = Sha256::new();
    hasher.update(seed);
    hasher.update(index.to_le_bytes());
    let hash = hasher.finalize();

    Pubkey::try_from(hash.as_slice())
        .map_err(|e| PrivacyError::CryptoError(format!("Failed to derive address: {}", e)))
}

/// Mix addresses using cryptographic hash function
pub fn mix_addresses(addresses: &[Pubkey]) -> Result<Vec<u8>> {
    let mut hasher = Sha256::new();
    for addr in addresses {
        hasher.update(addr.to_bytes());
    }
    Ok(hasher.finalize().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_ephemeral_keypair() {
        let keypair = generate_ephemeral_keypair().unwrap();
        assert_eq!(keypair.public.as_bytes().len(), 32);
    }

    #[test]
    fn test_derive_address_deterministic() {
        let seed = b"test_seed";
        let addr1 = derive_address(seed, 0).unwrap();
        let addr2 = derive_address(seed, 0).unwrap();
        assert_eq!(addr1, addr2);
    }
}
