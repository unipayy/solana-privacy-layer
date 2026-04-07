import { Connection, PublicKey, Transaction } from '@solana/web3.js';

export interface PayrollRecipient {
  address: PublicKey;
  amount: number;
  tokenMint?: PublicKey;
}

export class PayrollManager {
  private connection: Connection;
  private maxRecipientsPerBatch = 12;

  constructor(connection: Connection) {
    this.connection = connection;
  }

  async createBatchTransfer(
    payer: PublicKey,
    recipients: PayrollRecipient[]
  ): Promise<Transaction[]> {
    if (recipients.length === 0) {
      throw new Error('No recipients provided');
    }

    const batches: PayrollRecipient[][] = [];
    for (let i = 0; i < recipients.length; i += this.maxRecipientsPerBatch) {
      batches.push(recipients.slice(i, i + this.maxRecipientsPerBatch));
    }

    const transactions: Transaction[] = [];

    for (const batch of batches) {
      const tx = await this.createBatchTransaction(payer, batch);
      transactions.push(tx);
    }

    return transactions;
  }

  private async createBatchTransaction(
    payer: PublicKey,
    recipients: PayrollRecipient[]
  ): Promise<Transaction> {
    const transaction = new Transaction();

    // Add transfer instructions for each recipient
    for (const recipient of recipients) {
      // In production: add actual transfer instructions
      // This is a placeholder for the structure
    }

    transaction.feePayer = payer;
    const { blockhash } = await this.connection.getLatestBlockhash();
    transaction.recentBlockhash = blockhash;

    return transaction;
  }

  validateRecipients(recipients: PayrollRecipient[]): {
    valid: boolean;
    errors: string[];
  } {
    const errors: string[] = [];

    if (recipients.length === 0) {
      errors.push('No recipients provided');
    }

    recipients.forEach((recipient, index) => {
      if (!recipient.address) {
        errors.push(`Recipient ${index}: missing address`);
      }

      if (recipient.amount <= 0) {
        errors.push(`Recipient ${index}: amount must be positive`);
      }
    });

    return {
      valid: errors.length === 0,
      errors,
    };
  }

  calculateTotalAmount(recipients: PayrollRecipient[]): number {
    return recipients.reduce((sum, r) => sum + r.amount, 0);
  }

  getBatchCount(recipientCount: number): number {
    return Math.ceil(recipientCount / this.maxRecipientsPerBatch);
  }
}
