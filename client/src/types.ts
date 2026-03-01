import { PublicKey } from '@solana/web3.js';

export interface PrivacyConfig {
  rpcEndpoint: string;
  routingFeeB ps: number;
  maxHops: number;
  timeoutSeconds: number;
}

export interface PrivateTransferParams {
  source: PublicKey;
  destination: PublicKey;
  amount: number;
  tokenMint?: PublicKey;
}

export enum TransferStatus {
  Waiting = 'waiting',
  Confirming = 'confirming',
  Exchanging = 'exchanging',
  Sending = 'sending',
  Finished = 'finished',
  Failed = 'failed',
}

export interface TransferResult {
  signature: string;
  status: TransferStatus;
  ephemeralAddresses: PublicKey[];
}
