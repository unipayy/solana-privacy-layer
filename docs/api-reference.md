# API Reference

## Rust API

### PrivacyLayer

Main interface for privacy-preserving transfers.

```rust
pub struct PrivacyLayer {
    router: Router,
    config: PrivacyConfig,
}
```

#### Methods

##### `new(config: PrivacyConfig) -> Result<Self>`

Create a new privacy layer instance.

```rust
let config = PrivacyConfig::default();
let layer = PrivacyLayer::new(config)?;
```

##### `create_deposit_address() -> Result<Pubkey>`

Generate ephemeral deposit address for privacy routing.

```rust
let deposit_addr = layer.create_deposit_address().await?;
```

##### `route_transaction(source, destination, amount, token_mint) -> Result<String>`

Route transaction through privacy layer.

```rust
let signature = layer.route_transaction(
    source_pubkey,
    dest_pubkey,
    1_000_000,
    None
).await?;
```

### SwapEngine

Swap aggregator with privacy routing.

```rust
pub struct SwapEngine {
    slippage_bps: u16,
}
```

#### Methods

##### `new(slippage_bps: u16) -> Self`

Create swap engine with slippage tolerance.

```rust
let engine = SwapEngine::new(50); // 0.5% slippage
```

##### `get_quote(input_mint, output_mint, amount) -> Result<SwapQuote>`

Get swap quote from aggregator.

```rust
let quote = engine.get_quote(
    sol_mint,
    usdc_mint,
    1_000_000_000
).await?;
```

##### `execute_private_swap(quote, source, destination) -> Result<String>`

Execute swap with privacy routing.

```rust
let signature = engine.execute_private_swap(
    quote,
    source,
    destination
).await?;
```

### MevProtection

MEV protection via Jito bundles.

```rust
pub struct MevProtection {
    jito_endpoint: String,
    tip_lamports: u64,
}
```

#### Methods

##### `new(jito_endpoint, tip_lamports) -> Self`

Initialize MEV protection.

```rust
let mev = MevProtection::new(
    "https://mainnet.block-engine.jito.wtf".to_string(),
    10_000
);
```

##### `submit_bundle(transactions) -> Result<String>`

Submit transaction bundle to Jito.

```rust
let bundle_id = mev.submit_bundle(vec![tx]).await?;
```

##### `calculate_tip(priority: MevPriority) -> u64`

Calculate optimal tip based on priority.

```rust
let tip = mev.calculate_tip(MevPriority::High);
```

### RiskAnalyzer

Token risk assessment.

```rust
pub struct RiskAnalyzer {
    honeypot_threshold: f64,
    liquidity_threshold: u64,
}
```

#### Methods

##### `new() -> Self`

Create risk analyzer with default thresholds.

```rust
let analyzer = RiskAnalyzer::new();
```

##### `analyze_token(mint) -> Result<RiskAssessment>`

Analyze token contract for risks.

```rust
let assessment = analyzer.analyze_token(token_mint).await?;
```

##### `is_safe_to_trade(assessment) -> bool`

Check if token is safe to trade.

```rust
if analyzer.is_safe_to_trade(&assessment) {
    // Proceed with trade
}
```

## TypeScript API

### PrivacyClient

Browser client for privacy layer.

```typescript
class PrivacyClient {
  constructor(config: PrivacyConfig)
}
```

#### Methods

##### `createDepositAddress(): Promise<PublicKey>`

Generate ephemeral deposit address.

```typescript
const depositAddr = await client.createDepositAddress();
```

##### `executePrivateTransfer(params): Promise<TransferResult>`

Execute private transfer.

```typescript
const result = await client.executePrivateTransfer({
  source: sourceKey,
  destination: destKey,
  amount: 1_000_000,
  tokenMint: usdcMint
});
```

##### `getTransferStatus(signature): Promise<TransferStatus>`

Poll transfer status.

```typescript
const status = await client.getTransferStatus(signature);
```

### PrivateTransferBuilder

Fluent builder for transfer parameters.

```typescript
class PrivateTransferBuilder {
  setSource(source: PublicKey): this
  setDestination(destination: PublicKey): this
  setAmount(amount: number): this
  setTokenMint(tokenMint: PublicKey): this
  build(): PrivateTransferParams
}
```

#### Usage

```typescript
const params = new PrivateTransferBuilder()
  .setSource(sourceKey)
  .setDestination(destKey)
  .setAmount(1_000_000)
  .build();
```

### WalletManager

Wallet adapter management.

```typescript
class WalletManager {
  constructor(connection: Connection)
  setAdapter(adapter: WalletAdapter): void
  connect(): Promise<PublicKey>
  disconnect(): Promise<void>
  signTransaction<T>(transaction: T): Promise<T>
  signAndSendTransaction(transaction: Transaction): Promise<string>
}
```

### BalanceManager

Balance queries for SOL and SPL tokens.

```typescript
class BalanceManager {
  constructor(connection: Connection)
  getSolBalance(address: PublicKey): Promise<number>
  getTokenBalances(address: PublicKey): Promise<TokenBalance[]>
  getAllBalances(address: PublicKey): Promise<{sol: number, tokens: TokenBalance[]}>
}
```

## Types

### PrivacyConfig

```rust
pub struct PrivacyConfig {
    pub rpc_endpoint: String,
    pub routing_fee_bps: u16,
    pub max_hops: u8,
    pub timeout_seconds: u64,
}
```

### TransferStatus

```rust
pub enum TransferStatus {
    Waiting,
    Confirming,
    Exchanging,
    Sending,
    Finished,
    Failed(String),
}
```

### SwapQuote

```rust
pub struct SwapQuote {
    pub input_mint: Pubkey,
    pub output_mint: Pubkey,
    pub in_amount: u64,
    pub out_amount: u64,
    pub price_impact_pct: f64,
    pub route: Vec<Pubkey>,
}
```

### RiskAssessment

```rust
pub struct RiskAssessment {
    pub address: Pubkey,
    pub risk_score: f64,
    pub is_honeypot: bool,
    pub is_sanctioned: bool,
    pub liquidity_score: f64,
    pub holder_concentration: f64,
}
```
