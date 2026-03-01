import { Connection, PublicKey } from '@solana/web3.js';
import { PrivacyConfig, PrivateTransferParams, TransferResult, TransferStatus } from './types';

export class PrivacyClient {
  private connection: Connection;
  private config: PrivacyConfig;

  constructor(config: PrivacyConfig) {
    this.config = config;
    this.connection = new Connection(config.rpcEndpoint, 'confirmed');
  }

  async createDepositAddress(): Promise<PublicKey> {
    // Generate ephemeral deposit address
    const response = await fetch(`${this.getApiEndpoint()}/deposit-address`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
    });

    const data = await response.json();
    return new PublicKey(data.address);
  }

  async executePrivateTransfer(params: PrivateTransferParams): Promise<TransferResult> {
    const { source, destination, amount, tokenMint } = params;

    const response = await fetch(`${this.getApiEndpoint()}/transfer`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        source: source.toBase58(),
        destination: destination.toBase58(),
        amount,
        tokenMint: tokenMint?.toBase58(),
      }),
    });

    const data = await response.json();

    return {
      signature: data.signature,
      status: TransferStatus.Waiting,
      ephemeralAddresses: data.ephemeralAddresses.map((addr: string) => new PublicKey(addr)),
    };
  }

  async getTransferStatus(signature: string): Promise<TransferStatus> {
    const response = await fetch(`${this.getApiEndpoint()}/status/${signature}`);
    const data = await response.json();
    return data.status as TransferStatus;
  }

  private getApiEndpoint(): string {
    return 'https://api.solana-privacy.dev';
  }
}
