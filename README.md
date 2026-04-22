<div align="center">

![Solana Privacy Layer Banner](public/images/Frame%20427319280.jpg)

# Solana Privacy Layer

**Privacy routing for Solana transactions without compromising transparency**

[![Website](https://img.shields.io/badge/Website-unipayfi.pro-00d4ff?style=for-the-badge&logo=google-chrome&logoColor=white)](https://unipayfi.pro)
[![Twitter](https://img.shields.io/badge/Twitter-@UniPaymentss-1DA1F2?style=for-the-badge&logo=twitter&logoColor=white)](https://x.com/UniPaymentss)
[![Docs](https://img.shields.io/badge/Docs-Documentation-00d4ff?style=for-the-badge&logo=gitbook&logoColor=white)](https://docs.unipayfi.pro)
[![Telegram](https://img.shields.io/badge/Telegram-UniPaymentss-26A5E4?style=for-the-badge&logo=telegram&logoColor=white)](https://t.me/UniPaymentss)

[![Rust](https://img.shields.io/badge/Rust-1.75+-orange?style=flat-square&logo=rust)](https://www.rust-lang.org)
[![Solana](https://img.shields.io/badge/Solana-Mainnet-14F195?style=flat-square&logo=solana)](https://solana.com)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.3+-3178C6?style=flat-square&logo=typescript)](https://www.typescriptlang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=flat-square)](https://opensource.org/licenses/MIT)

[![CI](https://img.shields.io/github/actions/workflow/status/unipayy/solana-privacy-layer/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/unipayy/solana-privacy-layer/actions)
[![Security Audit](https://img.shields.io/github/actions/workflow/status/unipayy/solana-privacy-layer/security.yml?branch=main&style=flat-square&label=Security)](https://github.com/unipayy/solana-privacy-layer/actions)
[![Version](https://img.shields.io/crates/v/solana-privacy-layer?style=flat-square)](https://crates.io/crates/solana-privacy-layer)

[Features](#features) • [Quick Start](#quick-start) • [Documentation](#documentation) • [Examples](#examples) • [Contributing](#contributing)

</div>

---

## Overview

Solana Privacy Layer is a non-custodial privacy routing protocol that breaks the direct on-chain link between source and destination addresses through multi-hop transfers. Built for developers who need practical privacy without sacrificing transparency or regulatory compliance.

### Key Highlights

🔒 **Privacy-First** - Multi-hop routing breaks on-chain transaction graphs  
⚡ **High Performance** - 18-24s average transfer time with 3 hops  
🛡️ **MEV Protection** - Integrated Jito bundle support  
🔍 **Risk Assessment** - Built-in honeypot and sanctions screening  
🌐 **Cross-Platform** - Rust core + TypeScript/React SDK  
📦 **Non-Custodial** - Users maintain full control of funds  

## Features

### Core Capabilities

- **Multi-Hop Privacy Routing** - Configurable hop count (1-5) for customizable privacy levels
- **Native SOL & SPL Tokens** - Full support for Token Program and Token-2022
- **Swap Integration** - Private token swaps with aggregator routing
- **MEV Protection** - Jito bundle submission for frontrunning protection
- **Risk Analysis** - Automated honeypot detection and liquidity scoring
- **Batch Payroll** - Send to up to 12 recipients in a single transaction

### Developer Tools

- **TypeScript SDK** - Full-featured client for web applications
- **React Hooks** - Ready-to-use hooks for React applications
- **Wallet Adapters** - Support for Phantom, Solflare, Backpack, and more
- **CLI Tool** - Command-line interface for testing and automation
- **Comprehensive Docs** - Architecture guides, API reference, and examples

## Quick Start

### Rust

```toml
[dependencies]
solana-privacy-layer = "0.3.0"
```

```rust
use solana_privacy::{PrivacyConfig, PrivacyLayer};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = PrivacyConfig::default();
    let privacy_layer = PrivacyLayer::new(config)?;

    // Generate ephemeral deposit address
    let deposit_address = privacy_layer.create_deposit_address().await?;
    println!("Deposit to: {}", deposit_address);

    // Execute private transfer
    let signature = privacy_layer
        .route_transaction(source, destination, 1_000_000, None)
        .await?;
    
    println!("Transfer complete: {}", signature);
    Ok(())
}
```

### TypeScript

```bash
npm install @solana-privacy/client @solana/web3.js
```

```typescript
import { PrivacyClient } from '@solana-privacy/client';
import { PublicKey } from '@solana/web3.js';

const client = new PrivacyClient({
  rpcEndpoint: 'https://api.mainnet-beta.solana.com',
  routingFeeBps: 10,
  maxHops: 3,
  timeoutSeconds: 30,
});

// Create deposit address
const depositAddress = await client.createDepositAddress();

// Execute private transfer
const result = await client.executePrivateTransfer({
  source: sourceKey,
  destination: destKey,
  amount: 1_000_000,
});

console.log('Signature:', result.signature);
```

### React

```typescript
import { usePrivacyClient, useTransferStatus } from '@solana-privacy/client';

function PrivacyTransfer() {
  const client = usePrivacyClient(config);
  const { status, loading } = useTransferStatus(signature, client);

  return (
    <div>
      <button onClick={handleTransfer}>Send Private Transfer</button>
      {loading && <p>Processing: {status}</p>}
    </div>
  );
}
```

## Architecture

```
┌──────────────┐     ┌──────────────┐     ┌──────────────┐
│   Client     │────▶│   Router     │────▶│   Solana     │
│   (TS/Rust)  │     │   Engine     │     │   Network    │
└──────────────┘     └──────────────┘     └──────────────┘
                            │
                            ▼
                     ┌──────────────┐
                     │  Ephemeral   │
                     │  Address     │
                     │  Generator   │
                     └──────────────┘
```

**How it works:**

1. Client requests private transfer
2. Router generates N ephemeral addresses
3. Transfer executes through multi-hop sequence:
   - Source → Ephemeral₁ → Ephemeral₂ → ... → Destination
4. Each hop is a separate on-chain transaction
5. Direct link between source and destination is broken

## Privacy Model

**Against passive chain analysis:** Source and destination addresses are not directly linkable on-chain.

**Against active adversary with routing layer access:** Linkability is recoverable through server logs.

**This is not a zero-knowledge mixer.** Users are informed of privacy tradeoffs before each transfer.

See [Privacy Model Documentation](docs/privacy-model.md) for detailed analysis.

## Examples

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

### Batch Payroll

```typescript
import { PayrollManager } from '@solana-privacy/client';

const payroll = new PayrollManager(connection);
const transactions = await payroll.createBatchTransfer(payer, recipients);
```

See [examples/](examples/) for complete working examples.

## Performance

| Operation | Average Time | Notes |
|-----------|-------------|-------|
| Address Generation | <10ms | OS-level CSPRNG |
| 3-Hop Routing | 18-24s | Network dependent |
| Swap Quote | <500ms | Cached results |
| Risk Assessment | <2s | Comprehensive analysis |

**Throughput:**
- Single instance: ~2.7 transfers/second
- Load balanced (3 instances): ~8.1 transfers/second
- Scales linearly with horizontal scaling

See [Performance Benchmarks](docs/performance.md) for detailed metrics.

## Documentation

- [Architecture](docs/architecture.md) - System design and components
- [API Reference](docs/api-reference.md) - Complete API documentation
- [Privacy Model](docs/privacy-model.md) - Privacy guarantees and limitations
- [Integration Guide](docs/integration-guide.md) - Integration examples
- [Performance](docs/performance.md) - Benchmarks and optimization
- [Deployment](docs/deployment.md) - Production deployment guide
- [FAQ](docs/faq.md) - Frequently asked questions
- [Roadmap](docs/roadmap.md) - Future plans and features

## Development

### Setup

```bash
# Clone repository
git clone https://github.com/unipayy/solana-privacy-layer.git
cd solana-privacy-layer

# Install dependencies
make install

# Run tests
make test

# Build release
make build
```

### Docker

```bash
docker build -t solana-privacy-layer .
docker run -e SOLANA_RPC_URL=https://api.mainnet-beta.solana.com solana-privacy-layer
```

### Available Commands

```bash
make help          # Show all commands
make build         # Build project
make test          # Run tests
make bench         # Run benchmarks
make fmt           # Format code
make lint          # Run linter
make docs          # Generate documentation
```

## Security

- **Cryptography:** Ed25519 signatures, SHA-256 hashing, OS-level CSPRNG
- **Non-Custodial:** No funds held by routing layer
- **Stateless:** No persistent user state
- **Auditable:** Open source, transparent operations

**Report vulnerabilities:** [GitHub Security Advisories](https://github.com/unipayy/solana-privacy-layer/security/advisories)

See [SECURITY.md](SECURITY.md) for details.

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Ways to Contribute

- 🐛 Report bugs
- 💡 Suggest features
- 📝 Improve documentation
- 🔧 Submit pull requests
- ⭐ Star the repository

## Roadmap

- [x] Multi-hop privacy routing
- [x] Swap aggregator integration
- [x] MEV protection
- [x] Risk assessment
- [x] TypeScript SDK
- [x] React hooks
- [ ] Deterministic session-key derivation
- [ ] Cross-chain privacy routing
- [ ] Native shielded-pool integration
- [ ] Mobile SDKs

See [Roadmap](docs/roadmap.md) for detailed plans.

## Community

- **GitHub Issues:** [Bug reports and feature requests](https://github.com/unipayy/solana-privacy-layer/issues)
- **GitHub Discussions:** [Questions and community support](https://github.com/unipayy/solana-privacy-layer/discussions)
- **Twitter:** [@UniPaymentss](https://x.com/UniPaymentss)
- **Telegram:** [UniPaymentss](https://t.me/UniPaymentss)
- **Website:** [unipayfi.pro](https://unipayfi.pro)
- **Documentation:** [docs.unipayfi.pro](https://docs.unipayfi.pro)

## License

This project is licensed under the MIT License - see [LICENSE](LICENSE) for details.

## Acknowledgments

- **Solana Foundation** - Blockchain infrastructure
- **Jupiter** - Swap aggregation inspiration
- **Jito** - MEV protection primitives
- **Community** - Feedback and contributions

## Disclaimer

This is experimental software. Use at your own risk. The privacy model has known limitations - see [Privacy Model](docs/privacy-model.md) for details.

---

<div align="center">

**Built with ❤️ for the Solana ecosystem**

[Website](https://unipayfi.pro) • [Documentation](https://docs.unipayfi.pro) • [Twitter](https://x.com/UniPaymentss) • [Telegram](https://t.me/UniPaymentss)

</div>
