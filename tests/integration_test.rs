use solana_privacy::{PrivacyConfig, PrivacyLayer};
use solana_sdk::pubkey::Pubkey;

#[tokio::test]
async fn test_privacy_layer_initialization() {
    let config = PrivacyConfig::default();
    let layer = PrivacyLayer::new(config);
    assert!(layer.is_ok());
}

#[tokio::test]
async fn test_ephemeral_address_generation() {
    let config = PrivacyConfig::default();
    let layer = PrivacyLayer::new(config).unwrap();

    let address1 = layer.create_deposit_address().await.unwrap();
    let address2 = layer.create_deposit_address().await.unwrap();

    // Each address should be unique
    assert_ne!(address1, address2);
    assert_eq!(address1.to_bytes().len(), 32);
}

#[tokio::test]
async fn test_private_transfer_routing() {
    let config = PrivacyConfig {
        rpc_endpoint: "https://api.mainnet-beta.solana.com".to_string(),
        routing_fee_bps: 10,
        max_hops: 3,
        timeout_seconds: 30,
    };

    let layer = PrivacyLayer::new(config).unwrap();

    let source = Pubkey::new_unique();
    let destination = Pubkey::new_unique();
    let amount = 1_000_000;

    let result = layer
        .route_transaction(source, destination, amount, None)
        .await;

    assert!(result.is_ok());
}
