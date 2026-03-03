# Architecture

## System Overview

The Solana Privacy Layer implements a graph-break primitive for transaction privacy on Solana mainnet-beta. The system routes transfers through ephemeral intermediate addresses to prevent direct on-chain linkability between source and destination.

## Core Components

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

### Router Engine

The routing engine generates N intermediate addresses (configurable via `max_hops`) and executes a multi-hop transfer sequence:

1. Source → Ephemeral₁
2. Ephemeral₁ → Ephemeral₂
3. ...
4. EphemeralN → Destination

Each hop is a separate transaction, breaking the direct graph link.

### Cryptographic Primitives

- Ed25519 keypair generation for ephemeral addresses
- SHA-256 for deterministic address derivation
- Solana's native signature verification

### Transaction Builder

Supports both native SOL and SPL token transfers with automatic ATA creation.

## Privacy Model

Against passive chain analysis: source and destination are not directly linked.

Against active adversary with routing layer access: linkability is recoverable through server logs.

This tradeoff is disclosed to users before each private transfer.

## Performance Characteristics

- Ephemeral address generation: <10ms
- Multi-hop routing (3 hops): ~15-30s depending on network congestion
- RPC overhead: 2-5 requests per hop

## Security Considerations

- Ephemeral keypairs are generated with OS-level CSPRNG
- Private keys never leave the routing layer
- No user funds are custodied
- All transactions are signed atomically
