# Frequently Asked Questions

## General

### What is Solana Privacy Layer?

A privacy routing layer for Solana that breaks the direct on-chain link between source and destination addresses through multi-hop transfers.

### Is this a mixer?

No. This is not a zero-knowledge mixer. It's a graph-break primitive that routes transfers through intermediate addresses. The routing layer has visibility into the full transfer path.

### Is it anonymous?

Against passive blockchain observers: yes, source and destination are not directly linked.

Against active adversary with routing layer access: no, linkability is recoverable.

### Do you custody funds?

No. The system is non-custodial. Users maintain control of their funds at all times.

## Technical

### How many hops are used?

Configurable, default is 3 hops. More hops = more privacy but higher latency.

### What's the latency?

Approximately 6-8 seconds per hop. For 3 hops: 18-24 seconds total.

### Which tokens are supported?

- Native SOL
- All SPL tokens (Token Program)
- Token-2022 mints

### Can I use this on devnet?

The code supports devnet, but the public deployment is mainnet-beta only.

### What RPC endpoint should I use?

Any Solana RPC endpoint. For production, use a dedicated endpoint (Helius, QuickNode, etc.) to avoid rate limiting.

## Privacy

### Can transactions be traced?

By passive observers: No, the direct link is broken.

By routing layer operator: Yes, full path is visible.

By law enforcement with subpoena: Yes, routing logs can be accessed.

### Is this OFAC compliant?

Yes. The system includes sanctions screening and is designed to be subpoena-responsive.

### What data is logged?

- Source and destination addresses
- Transfer amounts
- Timestamps
- Intermediate addresses used

Logs are retained for 30 days.

### Can I run my own routing layer?

Yes. The code is open source. You can deploy your own instance.

## Usage

### How do I get started?

```rust
let config = PrivacyConfig::default();
let layer = PrivacyLayer::new(config)?;
let deposit_addr = layer.create_deposit_address().await?;
```

See [examples/](../examples/) for complete code.

### What are the fees?

- Routing fee: 0.1% (10 bps) default
- Solana network fees: ~0.000005 SOL per transaction
- Total for 3-hop transfer: ~0.000015 SOL + routing fee

### Is there a minimum amount?

No hard minimum, but consider network fees. Transfers below 0.001 SOL may not be economical.

### Can I batch transfers?

Yes. Use the payroll feature to batch up to 12 recipients per transaction.

### What happens if a transfer fails?

The system will retry with exponential backoff. If all retries fail, an error is returned and no funds are lost.

## Security

### How are ephemeral addresses generated?

Using OS-level CSPRNG (cryptographically secure random number generator) with Ed25519 keypairs.

### Are private keys stored?

No. Ephemeral private keys are generated on-demand and discarded after use.

### What if the routing layer is compromised?

Funds cannot be stolen (non-custodial). However, privacy would be compromised as the attacker could see transfer paths.

### Has this been audited?

Not yet. This is experimental software. Use at your own risk.

### How do I report a security issue?

Use GitHub Security Advisories: [github.com/unipayy/solana-privacy-layer/security/advisories](https://github.com/unipayy/solana-privacy-layer/security/advisories)

Do not create public GitHub issues for security vulnerabilities.

## Integration

### Can I integrate this into my wallet?

Yes. Use the TypeScript client SDK:

```typescript
import { PrivacyClient } from '@solana-privacy/client';
```

### Is there a React library?

Yes. React hooks are included:

```typescript
import { usePrivacyClient, useTransferStatus } from '@solana-privacy/client';
```

### Can I use this with Phantom/Solflare?

Yes. The client supports any Wallet Standard-compliant Solana wallet.

### Is there an API?

The routing layer exposes HTTP endpoints. See [docs/api-reference.md](api-reference.md).

## Performance

### How fast is it?

- Address generation: <10ms
- 3-hop routing: 18-24s
- Swap quote: <500ms
- Risk assessment: <2s

### Can it handle high volume?

Yes. The system is stateless and scales horizontally. Deploy multiple instances behind a load balancer.

### What's the throughput?

- Single instance: ~2.7 transfers/second
- 3 instances: ~8.1 transfers/second
- Scales linearly

## Comparison

### vs Tornado Cash?

Tornado Cash uses zero-knowledge proofs for cryptographic anonymity. This system uses routing for graph-break privacy. Tornado Cash is more private but more complex and faces regulatory challenges.

### vs Zcash?

Zcash has native protocol-level privacy with shielded pools. This is an application-layer solution for Solana. Zcash is more private but requires protocol support.

### vs Direct transfers?

Direct transfers are faster (6-8s) but link source and destination on-chain. Privacy routing adds 3x latency for privacy.

## Troubleshooting

### Transfer is stuck

Check transaction status on Solscan. If stuck for >60s, contact support.

### RPC errors

Use a dedicated RPC endpoint. Public endpoints have rate limits.

### Out of memory

Increase server resources or reduce concurrent transfers.

### High latency

Network congestion. Try during off-peak hours or increase timeout.

## Support

### Where can I get help?

- GitHub Issues: Bug reports and feature requests
- GitHub Discussions: Questions and community support
- Telegram: [t.me/UniPaymentss](https://t.me/UniPaymentss)
- Website: [unipayfi.pro](https://unipayfi.pro)

### Is there a Discord?

Not currently. Join our Telegram community at [t.me/UniPaymentss](https://t.me/UniPaymentss) for discussions and support.

### Can I contribute?

Yes! See [CONTRIBUTING.md](../CONTRIBUTING.md) for guidelines.
