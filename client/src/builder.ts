import { PublicKey, Transaction, SystemProgram } from '@solana/web3.js';
import { PrivateTransferParams } from './types';

export class PrivateTransferBuilder {
  private params: Partial<PrivateTransferParams> = {};

  setSource(source: PublicKey): this {
    this.params.source = source;
    return this;
  }

  setDestination(destination: PublicKey): this {
    this.params.destination = destination;
    return this;
  }

  setAmount(amount: number): this {
    this.params.amount = amount;
    return this;
  }

  setTokenMint(tokenMint: PublicKey): this {
    this.params.tokenMint = tokenMint;
    return this;
  }

  build(): PrivateTransferParams {
    if (!this.params.source || !this.params.destination || !this.params.amount) {
      throw new Error('Missing required parameters: source, destination, amount');
    }

    return {
      source: this.params.source,
      destination: this.params.destination,
      amount: this.params.amount,
      tokenMint: this.params.tokenMint,
    };
  }
}

export class BatchTransferBuilder {
  private recipients: Array<{ address: PublicKey; amount: number }> = [];
  private tokenMint?: PublicKey;

  addRecipient(address: PublicKey, amount: number): this {
    if (this.recipients.length >= 12) {
      throw new Error('Maximum 12 recipients per batch');
    }
    this.recipients.push({ address, amount });
    return this;
  }

  setTokenMint(mint: PublicKey): this {
    this.tokenMint = mint;
    return this;
  }

  build(): Array<{ address: PublicKey; amount: number; tokenMint?: PublicKey }> {
    if (this.recipients.length === 0) {
      throw new Error('No recipients added');
    }

    return this.recipients.map((r) => ({
      ...r,
      tokenMint: this.tokenMint,
    }));
  }

  getRecipientCount(): number {
    return this.recipients.length;
  }
}
