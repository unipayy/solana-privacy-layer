import { Connection, PublicKey } from '@solana/web3.js';
import { TOKEN_PROGRAM_ID, TOKEN_2022_PROGRAM_ID } from '@solana/spl-token';

export interface TokenBalance {
  mint: PublicKey;
  amount: number;
  decimals: number;
  uiAmount: number;
}

export class BalanceManager {
  private connection: Connection;

  constructor(connection: Connection) {
    this.connection = connection;
  }

  async getSolBalance(address: PublicKey): Promise<number> {
    const balance = await this.connection.getBalance(address);
    return balance;
  }

  async getTokenBalances(address: PublicKey): Promise<TokenBalance[]> {
    const [classicTokens, token2022] = await Promise.all([
      this.getTokenAccountsByProgram(address, TOKEN_PROGRAM_ID),
      this.getTokenAccountsByProgram(address, TOKEN_2022_PROGRAM_ID),
    ]);

    return [...classicTokens, ...token2022];
  }

  private async getTokenAccountsByProgram(
    owner: PublicKey,
    programId: PublicKey
  ): Promise<TokenBalance[]> {
    try {
      const response = await this.connection.getParsedTokenAccountsByOwner(owner, {
        programId,
      });

      return response.value.map((account) => {
        const info = account.account.data.parsed.info;
        return {
          mint: new PublicKey(info.mint),
          amount: parseInt(info.tokenAmount.amount),
          decimals: info.tokenAmount.decimals,
          uiAmount: info.tokenAmount.uiAmount,
        };
      });
    } catch (error) {
      console.error(`[balances] Error fetching token accounts:`, error);
      return [];
    }
  }

  async getAllBalances(address: PublicKey): Promise<{
    sol: number;
    tokens: TokenBalance[];
  }> {
    const [sol, tokens] = await Promise.all([
      this.getSolBalance(address),
      this.getTokenBalances(address),
    ]);

    return { sol, tokens };
  }
}
