import { Connection, PublicKey, Transaction, VersionedTransaction } from '@solana/web3.js';

export interface WalletAdapter {
  publicKey: PublicKey | null;
  connected: boolean;
  connect(): Promise<void>;
  disconnect(): Promise<void>;
  signTransaction<T extends Transaction | VersionedTransaction>(transaction: T): Promise<T>;
  signAllTransactions<T extends Transaction | VersionedTransaction>(transactions: T[]): Promise<T[]>;
}

export class WalletManager {
  private adapter: WalletAdapter | null = null;
  private connection: Connection;

  constructor(connection: Connection) {
    this.connection = connection;
  }

  setAdapter(adapter: WalletAdapter): void {
    this.adapter = adapter;
  }

  async connect(): Promise<PublicKey> {
    if (!this.adapter) {
      throw new Error('No wallet adapter set');
    }

    await this.adapter.connect();

    if (!this.adapter.publicKey) {
      throw new Error('Failed to connect wallet');
    }

    return this.adapter.publicKey;
  }

  async disconnect(): Promise<void> {
    if (!this.adapter) {
      return;
    }

    await this.adapter.disconnect();
  }

  async signTransaction<T extends Transaction | VersionedTransaction>(
    transaction: T
  ): Promise<T> {
    if (!this.adapter || !this.adapter.connected) {
      throw new Error('Wallet not connected');
    }

    return this.adapter.signTransaction(transaction);
  }

  async signAndSendTransaction(transaction: Transaction): Promise<string> {
    if (!this.adapter || !this.adapter.publicKey) {
      throw new Error('Wallet not connected');
    }

    const signed = await this.signTransaction(transaction);
    const signature = await this.connection.sendRawTransaction(signed.serialize());

    await this.connection.confirmTransaction(signature, 'confirmed');

    return signature;
  }

  getPublicKey(): PublicKey | null {
    return this.adapter?.publicKey || null;
  }

  isConnected(): boolean {
    return this.adapter?.connected || false;
  }
}
