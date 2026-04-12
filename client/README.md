# Solana Privacy Client

TypeScript client library for the Solana Privacy Layer.

## Installation

```bash
npm install @solana-privacy/client
```

## Usage

```typescript
import { PrivacyClient, PrivateTransferBuilder } from '@solana-privacy/client';
import { Connection, PublicKey } from '@solana/web3.js';

const connection = new Connection('https://api.mainnet-beta.solana.com');

const client = new PrivacyClient({
  rpcEndpoint: 'https://api.mainnet-beta.solana.com',
  routingFeeBps: 10,
  maxHops: 3,
  timeoutSeconds: 30,
});

// Create deposit address
const depositAddress = await client.createDepositAddress();

// Execute private transfer
const params = new PrivateTransferBuilder()
  .setSource(sourceKey)
  .setDestination(destKey)
  .setAmount(1_000_000)
  .build();

const result = await client.executePrivateTransfer(params);
```

## API

See [API Reference](../docs/api-reference.md) for complete documentation.

## License

MIT
