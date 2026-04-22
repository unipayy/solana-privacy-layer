import { PublicKey } from '@solana/web3.js';

// Token mints
export const NATIVE_SOL = PublicKey.default;

export const USDC_MINT = new PublicKey('EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v');
export const USDT_MINT = new PublicKey('Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB');

// Program IDs
export const TOKEN_PROGRAM_ID = new PublicKey(
  'TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA'
);

export const TOKEN_2022_PROGRAM_ID = new PublicKey(
  'TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb'
);

// API endpoints
export const DEFAULT_RPC_ENDPOINT = 'https://api.mainnet-beta.solana.com';
export const PRIVACY_API_ENDPOINT = 'https://api.solana-privacy.dev';

// Configuration defaults
export const DEFAULT_ROUTING_FEE_BPS = 10;
export const DEFAULT_MAX_HOPS = 3;
export const DEFAULT_TIMEOUT_SECONDS = 30;
export const DEFAULT_SLIPPAGE_BPS = 50; // 0.5%

// Limits
export const MAX_PAYROLL_RECIPIENTS = 12;
export const MIN_TRANSFER_AMOUNT = 1000; // lamports
export const FEE_RESERVE_LAMPORTS = 5000; // 0.000005 SOL

// Polling intervals
export const STATUS_POLL_INTERVAL_MS = 6000;
export const BALANCE_REFRESH_INTERVAL_MS = 30000;

// Cache TTLs
export const QUOTE_CACHE_TTL_MS = 30000;
export const BALANCE_CACHE_TTL_MS = 10000;
export const RISK_CACHE_TTL_MS = 300000; // 5 minutes
