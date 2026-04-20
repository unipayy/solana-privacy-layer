import { useEffect, useState, useCallback } from 'react';
import { Connection, PublicKey } from '@solana/web3.js';
import { PrivacyClient } from './client';
import { PrivacyConfig, TransferStatus } from './types';

export function usePrivacyClient(config: PrivacyConfig) {
  const [client, setClient] = useState<PrivacyClient | null>(null);

  useEffect(() => {
    const privacyClient = new PrivacyClient(config);
    setClient(privacyClient);
  }, [config]);

  return client;
}

export function useTransferStatus(signature: string | null, client: PrivacyClient | null) {
  const [status, setStatus] = useState<TransferStatus | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<Error | null>(null);

  useEffect(() => {
    if (!signature || !client) return;

    let cancelled = false;
    setLoading(true);

    const pollStatus = async () => {
      try {
        while (!cancelled) {
          const currentStatus = await client.getTransferStatus(signature);
          setStatus(currentStatus);

          if (
            currentStatus === TransferStatus.Finished ||
            currentStatus === TransferStatus.Failed
          ) {
            break;
          }

          await new Promise((resolve) => setTimeout(resolve, 6000));
        }
      } catch (err) {
        if (!cancelled) {
          setError(err as Error);
        }
      } finally {
        if (!cancelled) {
          setLoading(false);
        }
      }
    };

    pollStatus();

    return () => {
      cancelled = true;
    };
  }, [signature, client]);

  return { status, loading, error };
}

export function useBalance(address: PublicKey | null, connection: Connection) {
  const [balance, setBalance] = useState<number | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<Error | null>(null);

  const refresh = useCallback(async () => {
    if (!address) return;

    setLoading(true);
    setError(null);

    try {
      const bal = await connection.getBalance(address);
      setBalance(bal);
    } catch (err) {
      setError(err as Error);
    } finally {
      setLoading(false);
    }
  }, [address, connection]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return { balance, loading, error, refresh };
}

export function useDepositAddress(client: PrivacyClient | null) {
  const [address, setAddress] = useState<PublicKey | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<Error | null>(null);

  const generate = useCallback(async () => {
    if (!client) return;

    setLoading(true);
    setError(null);

    try {
      const addr = await client.createDepositAddress();
      setAddress(addr);
    } catch (err) {
      setError(err as Error);
    } finally {
      setLoading(false);
    }
  }, [client]);

  return { address, loading, error, generate };
}
