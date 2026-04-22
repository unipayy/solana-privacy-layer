# Integration Guide

## Overview

This guide covers integrating the Solana Privacy Layer into your application.

## Rust Integration

### Add Dependency

```toml
[dependencies]
solana-privacy-layer = "0.3.0"
tokio = { version = "1.35", features = ["full"] }
```

### Basic Setup

```rust
use solana_privacy::{PrivacyConfig, PrivacyLayer};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = PrivacyConfig {
        rpc_endpoint: "https://api.mainnet-beta.solana.com".to_string(),
        routing_fee_bps: 10,
        max_hops: 3,
        timeout_seconds: 30,
    };

    let privacy_layer = PrivacyLayer::new(config)?;
    
    // Use privacy_layer for transfers
    Ok(())
}
```

### Error Handling

```rust
use solana_privacy::error::{PrivacyError, Result};

async fn handle_transfer() -> Result<String> {
    match privacy_layer.route_transaction(source, dest, amount, None).await {
        Ok(signature) => Ok(signature),
        Err(PrivacyError::InsufficientBalance { required, available }) => {
            eprintln!("Insufficient balance: need {}, have {}", required, available);
            Err(PrivacyError::InsufficientBalance { required, available })
        }
        Err(e) => {
            eprintln!("Transfer failed: {}", e);
            Err(e)
        }
    }
}
```

## TypeScript Integration

### Installation

```bash
npm install @solana-privacy/client @solana/web3.js
```

### React Integration

```typescript
import { usePrivacyClient, useTransferStatus } from '@solana-privacy/client';
import { Connection } from '@solana/web3.js';

function PrivacyTransfer() {
  const connection = new Connection('https://api.mainnet-beta.solana.com');
  
  const client = usePrivacyClient({
    rpcEndpoint: 'https://api.mainnet-beta.solana.com',
    routingFeeBps: 10,
    maxHops: 3,
    timeoutSeconds: 30,
  });

  const [signature, setSignature] = useState<string | null>(null);
  const { status, loading } = useTransferStatus(signature, client);

  const handleTransfer = async () => {
    if (!client) return;
    
    const result = await client.executePrivateTransfer({
      source: sourceKey,
      destination: destKey,
      amount: 1_000_000,
    });
    
    setSignature(result.signature);
  };

  return (
    <div>
      <button onClick={handleTransfer}>Send Private Transfer</button>
      {loading && <p>Processing...</p>}
      {status && <p>Status: {status}</p>}
    </div>
  );
}
```

### Next.js Integration

```typescript
// pages/api/privacy-transfer.ts
import type { NextApiRequest, NextApiResponse } from 'next';
import { PrivacyClient } from '@solana-privacy/client';

export default async function handler(
  req: NextApiRequest,
  res: NextApiResponse
) {
  if (req.method !== 'POST') {
    return res.status(405).json({ error: 'Method not allowed' });
  }

  const { source, destination, amount } = req.body;

  const client = new PrivacyClient({
    rpcEndpoint: process.env.SOLANA_RPC_URL!,
    routingFeeBps: 10,
    maxHops: 3,
    timeoutSeconds: 30,
  });

  try {
    const result = await client.executePrivateTransfer({
      source,
      destination,
      amount,
    });

    res.status(200).json({ signature: result.signature });
  } catch (error) {
    res.status(500).json({ error: (error as Error).message });
  }
}
```

## Wallet Integration

### Phantom Wallet

```typescript
import { PrivacyClient } from '@solana-privacy/client';
import { WalletManager } from '@solana-privacy/client';

const connection = new Connection('https://api.mainnet-beta.solana.com');
const walletManager = new WalletManager(connection);

// Connect Phantom
const phantom = window.solana;
if (phantom?.isPhantom) {
  walletManager.setAdapter(phantom);
  await walletManager.connect();
}

// Execute private transfer
const client = new PrivacyClient(config);
const params = new PrivateTransferBuilder()
  .setSource(walletManager.getPublicKey()!)
  .setDestination(destKey)
  .setAmount(1_000_000)
  .build();

const result = await client.executePrivateTransfer(params);
```

### Solflare Wallet

```typescript
import { Solflare } from '@solflare-wallet/sdk';

const solflare = new Solflare();
await solflare.connect();

walletManager.setAdapter(solflare);
```

## Backend Integration

### Express.js API

```typescript
import express from 'express';
import { PrivacyClient } from '@solana-privacy/client';

const app = express();
app.use(express.json());

const client = new PrivacyClient({
  rpcEndpoint: process.env.SOLANA_RPC_URL!,
  routingFeeBps: 10,
  maxHops: 3,
  timeoutSeconds: 30,
});

app.post('/api/transfer', async (req, res) => {
  try {
    const { source, destination, amount } = req.body;
    
    const result = await client.executePrivateTransfer({
      source,
      destination,
      amount,
    });
    
    res.json({ signature: result.signature });
  } catch (error) {
    res.status(500).json({ error: (error as Error).message });
  }
});

app.listen(3000);
```

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_privacy_transfer() {
        let config = PrivacyConfig::default();
        let layer = PrivacyLayer::new(config).unwrap();
        
        let source = Pubkey::new_unique();
        let dest = Pubkey::new_unique();
        
        let result = layer.route_transaction(source, dest, 1_000_000, None).await;
        assert!(result.is_ok());
    }
}
```

### Integration Tests

```typescript
import { PrivacyClient } from '@solana-privacy/client';
import { Connection, Keypair } from '@solana/web3.js';

describe('Privacy Client', () => {
  let client: PrivacyClient;

  beforeEach(() => {
    client = new PrivacyClient({
      rpcEndpoint: 'https://api.devnet.solana.com',
      routingFeeBps: 10,
      maxHops: 3,
      timeoutSeconds: 30,
    });
  });

  it('should create deposit address', async () => {
    const address = await client.createDepositAddress();
    expect(address).toBeDefined();
  });
});
```

## Production Considerations

### Environment Variables

```bash
# .env
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
ROUTING_FEE_BPS=10
MAX_HOPS=3
TIMEOUT_SECONDS=30
```

### Rate Limiting

```typescript
import rateLimit from 'express-rate-limit';

const limiter = rateLimit({
  windowMs: 15 * 60 * 1000, // 15 minutes
  max: 100, // limit each IP to 100 requests per windowMs
});

app.use('/api/', limiter);
```

### Monitoring

```typescript
import { MetricsCollector } from '@solana-privacy/client';

const metrics = new MetricsCollector();

app.use((req, res, next) => {
  const timer = metrics.record_transfer_start();
  
  res.on('finish', () => {
    if (res.statusCode === 200) {
      metrics.record_transfer_success(timer, amount);
    } else {
      metrics.record_transfer_failure(timer);
    }
  });
  
  next();
});
```

## Best Practices

1. Use environment variables for configuration
2. Implement proper error handling
3. Add rate limiting for public APIs
4. Monitor transfer success rates
5. Use dedicated RPC endpoints
6. Implement retry logic with exponential backoff
7. Cache frequently accessed data
8. Log important events for debugging

## Support

For integration help:
- GitHub Issues: Technical questions
- GitHub Discussions: Community support
- Documentation: [docs.unipayfi.pro](https://docs.unipayfi.pro)
