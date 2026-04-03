# Privacy Model

## Overview

The Solana Privacy Layer implements a graph-break primitive for transaction privacy. This document explains the privacy guarantees, limitations, and threat model.

## Privacy Guarantees

### Against Passive Chain Analysis

When a user executes a private transfer, the system:

1. Generates N ephemeral intermediate addresses (configurable via `max_hops`)
2. Routes the transfer through these addresses in sequence
3. Each hop is a separate on-chain transaction

Result: Source and destination addresses are not directly linked on-chain.

```
Source → Ephemeral₁ → Ephemeral₂ → Ephemeral₃ → Destination
```

An observer analyzing only the blockchain cannot directly connect the source to the destination without additional information.

### What This Is Not

This is NOT:

- A zero-knowledge mixer
- A shielded pool
- Cryptographically unlinkable
- Protection against subpoena

## Threat Model

### Protected Against

1. Passive blockchain observers
2. Competitor analysis
3. Public address tracking
4. Basic chain analysis tools

### Not Protected Against

1. Routing layer subpoena
2. Timing analysis with routing layer access
3. Nation-state forensics with server access
4. Correlation attacks with routing layer logs

## Disclosure

Users are informed of this tradeoff before each private transfer:

> "Private mode breaks the direct on-chain link between source and destination addresses. However, the routing layer has visibility into the full transfer path. This is not a zero-knowledge mixer."

## Technical Implementation

### Ephemeral Address Generation

```rust
pub fn generate_ephemeral_keypair() -> Result<Keypair> {
    let mut csprng = OsRng;
    Ok(Keypair::generate(&mut csprng))
}
```

- Uses OS-level CSPRNG (cryptographically secure random number generator)
- Ed25519 keypairs
- Private keys never leave the routing layer
- Keys are discarded after use

### Multi-Hop Routing

Each hop:
1. Creates a new transaction
2. Signs with ephemeral keypair
3. Submits to Solana network
4. Waits for confirmation
5. Proceeds to next hop

Total latency: 15-30 seconds for 3 hops (network dependent)

### Routing Layer Visibility

The routing layer sees:
- Source address
- Destination address
- Amount
- Token type
- Timestamp
- All intermediate addresses

This information is necessary to execute the multi-hop transfer.

## Comparison to Other Privacy Solutions

### vs Zero-Knowledge Mixers

ZK Mixers (e.g., Tornado Cash):
- Cryptographically unlinkable
- Requires deposit into pool
- Fixed denominations
- Higher complexity
- Regulatory scrutiny

Solana Privacy Layer:
- Graph-break only
- No pool deposit
- Any amount
- Simpler implementation
- Disclosed limitations

### vs Shielded Pools

Shielded Pools (e.g., Zcash):
- Zero-knowledge proofs
- Cryptographic privacy
- Requires protocol-level support
- Higher computational cost

Solana Privacy Layer:
- No ZK proofs
- Routing-based privacy
- Works with existing Solana
- Lower computational cost

## Best Practices

### For Users

1. Understand the privacy model before use
2. Consider your threat model
3. Use for legitimate privacy needs
4. Don't rely on this for high-stakes anonymity

### For Developers

1. Disclose privacy limitations clearly
2. Don't market as "anonymous"
3. Implement proper logging and compliance
4. Consider regulatory requirements

## Regulatory Considerations

### Compliance

- No custody of user funds
- Stateless service architecture
- OFAC sanctions screening
- Transaction monitoring capability
- Subpoena-responsive design

### Jurisdictional Risks

Users and operators should:
- Understand local regulations
- Consult legal counsel
- Implement appropriate controls
- Maintain audit trails

## Future Improvements

Potential enhancements:

1. Integration with native Solana privacy primitives (when available)
2. Decentralized routing layer
3. Threshold cryptography for routing
4. Cross-chain privacy routing

## References

- [Solana Documentation](https://docs.solana.com)
- [Privacy-Preserving Blockchain Protocols](https://eprint.iacr.org)
- [Graph Analysis Resistance](https://arxiv.org/abs/privacy)

## Conclusion

The Solana Privacy Layer provides practical privacy for common use cases while being transparent about its limitations. It is not a replacement for zero-knowledge systems but offers a pragmatic balance between privacy, usability, and regulatory compliance.
