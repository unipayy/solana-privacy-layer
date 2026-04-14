use solana_privacy::crypto::*;

#[test]
fn test_ephemeral_keypair_generation() {
    let keypair1 = generate_ephemeral_keypair().unwrap();
    let keypair2 = generate_ephemeral_keypair().unwrap();

    // Each keypair should be unique
    assert_ne!(keypair1.public.as_bytes(), keypair2.public.as_bytes());
    assert_eq!(keypair1.public.as_bytes().len(), 32);
}

#[test]
fn test_derive_address_deterministic() {
    let seed = b"test_seed_12345";

    let addr1 = derive_address(seed, 0).unwrap();
    let addr2 = derive_address(seed, 0).unwrap();

    // Same seed and index should produce same address
    assert_eq!(addr1, addr2);
}

#[test]
fn test_derive_address_different_indices() {
    let seed = b"test_seed_12345";

    let addr1 = derive_address(seed, 0).unwrap();
    let addr2 = derive_address(seed, 1).unwrap();

    // Different indices should produce different addresses
    assert_ne!(addr1, addr2);
}

#[test]
fn test_mix_addresses() {
    use solana_sdk::pubkey::Pubkey;

    let addresses = vec![
        Pubkey::new_unique(),
        Pubkey::new_unique(),
        Pubkey::new_unique(),
    ];

    let mixed = mix_addresses(&addresses).unwrap();

    // Should produce 32-byte hash
    assert_eq!(mixed.len(), 32);
}

#[test]
fn test_mix_addresses_deterministic() {
    use solana_sdk::pubkey::Pubkey;

    let addr1 = Pubkey::new_unique();
    let addr2 = Pubkey::new_unique();

    let addresses = vec![addr1, addr2];

    let mixed1 = mix_addresses(&addresses).unwrap();
    let mixed2 = mix_addresses(&addresses).unwrap();

    // Same addresses should produce same mix
    assert_eq!(mixed1, mixed2);
}
