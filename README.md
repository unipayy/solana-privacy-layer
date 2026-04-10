# Solana Privacy Layer

Privacy routing layer for Solana that enables graph-break transfers without exposing direct links between source and destination addresses. Non-custodial, stateless, and transparent about privacy tradeoffs.

[![CI](https://github.com/unipayy/solana-privacy-layer/workflows/CI/badge.svg)](https://github.com/unipayy/solana-privacy-layer/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)

## Features

- Multi-hop privacy routing with configurable hop count
- Native SOL and SPL token support including Token-2022
- Swap aggregator integration for private token exchanges
- MEV protection via Jito bundle submission
- Token risk assessment with honeypot detection
- TypeScript client SDK for browser integration
- Wallet adapter support for major Solana wallets
- Batch payroll transfers up to 12 recipients per transaction
- Comprehensive metrics and monitoring

## Installation

### Rust Library

```toml
[dependencies]
solana-privacy-layer = "0.2.0"
```

### TypeScript Client

```bash
npm install @solana-privacy/client
```

### From Source

```bash
git clone https://github.com/unipayy/solana-privacy-layer.git
cd solana-privacy-layer
cargo build --release
```

## Quick Start

### Rust

```rust
use solana_privacy::{PrivacyConfig, PrivacyLayer};
use solana_sdk::pubkey::Pubkey;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = PrivacyConfig {
        rpc_endpoint: "https://api.mainnet-beta.solana.com".to_string(),
        routing_fee_bps: 10,
        max_hops: 3,
        timeout_seconds: 30,
    };

    let privacy_layer = PrivacyLayer::new(config)?;

    let deposit_address = privacy_layer.create_deposit_address().await?;
    println!("Deposit address: {}", deposit_address);

    Ok(())
}
```

### TypeScript

```typescript
import { PrivacyClient } from '@solana-privacy/client';
import { Connection, PublicKey } from '@solana/web3.js';

const client = new PrivacyClient({
  rpcEndpoint: 'https://api.mainnet-beta.solana.com',
  routingFeeBps: 10,
  maxHops: 3,
  timeoutSeconds: 30,
});

const depositAddress = await client.createDepositAddress();
console.log('Deposit address:', depositAddress.toBase58());
```

## Architecture

```
┌──────────────┐     ┌──────────────┐     ┌──────────────┐
│   Client     │────▶│   Router     │────▶│   Solana     │
│   (TS/Rust)  │     │   Engine     │     │   RPC        │
└──────────────┘     └──────────────┘     └──────────────┘
                            │
                            ▼
                     ┌──────────────┐
                     │  Ephemeral   │
                     │  Address     │
                     │  Generator   │
                     └──────────────┘
```

The routing engine generates N intermediate addresses and executes multi-hop transfers to break the direct on-chain link between source and destination.

## Privacy Model

Against passive chain analysis: source and destination addresses are not directly linkable.

Against active adversary with routing layer access: linkability is recoverable through server logs.

This is not a zero-knowledge mixer. Users are informed of this tradeoff before each private transfer.

See [docs/privacy-model.md](docs/privacy-model.md) for detailed analysis.

## Examples

### Basic Transfer

```rust
let signature = privacy_layer
    .route_transaction(source, destination, 1_000_000, None)
    .await?;
```

### Private Swap

```rust
use solana_privacy::swap::SwapEngine;

let engine = SwapEngine::new(50); // 0.5% slippage
let quote = engine.get_quote(sol_mint, usdc_mint, 1_000_000_000).await?;
let signature = engine.execute_private_swap(quote, source, destination).await?;
```

### MEV Protection

```rust
use solana_privacy::mev::{MevProtection, MevPriority};

let mev = MevProtection::new("https://mainnet.block-engine.jito.wtf".to_string(), 10_000);
let bundle_id = mev.submit_bundle(vec![tx]).await?;
```

### Risk Analysis

```rust
use solana_privacy::risk::RiskAnalyzer;

let analyzer = RiskAnalyzer::new();
let assessment = analyzer.analyze_token(token_mint).await?;

if analyzer.is_safe_to_trade(&assessment) {
    // Proceed with trade
}
```

See [examples/](examples/) for complete working examples.

## Development

### Setup

```bash
./scripts/setup.sh
```

### Running Tests

```bash
cargo test                 # Rust tests
cargo test --all-features  # All features
./scripts/test.sh          # Full test suite
```

### Building

```bash
cargo build --release      # Production build
cargo run --bin privacy-router  # Run CLI
```

### Code Quality

```bash
cargo fmt                  # Format code
cargo clippy               # Lint code
cargo bench                # Run benchmarks
```

## Performance

- Ephemeral address generation: <10ms
- Multi-hop routing (3 hops): 15-30s (network dependent)
- Swap quote retrieval: <500ms
- Risk assessment: <2s

## Security

- Ephemeral keypairs generated with OS-level CSPRNG
- Ed25519 signatures for all transactions
- SHA-256 for address derivation
- No private keys stored on disk
- Stateless service architecture

See [SECURITY.md](SECURITY.md) for vulnerability reporting.

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## Roadmap

- Deterministic session-key derivation from wallet signature
- Native shielded-pool integration when available on Solana
- SDK published as npm package for wallet embedding
- Cross-chain privacy routing
- Decentralized routing layer

## Documentation

- [Architecture](docs/architecture.md)
- [API Reference](docs/api-reference.md)
- [Privacy Model](docs/privacy-model.md)

## License

This project is licensed under the MIT License - see [LICENSE](LICENSE) for details.

## Acknowledgments

- Solana Foundation for the blockchain infrastructure
- Jupiter for swap aggregation inspiration
- Jito for MEV protection primitives

## Support

- Issues: [GitHub Issues](https://github.com/unipayy/solana-privacy-layer/issues)
- Security: security@solana-privacy.dev
