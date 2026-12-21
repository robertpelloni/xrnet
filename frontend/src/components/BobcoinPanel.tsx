import React, { useState } from 'react';
import { API_BASE_URL } from '../config';

export const BobcoinPanel: React.FC = () => {
  const [account, setAccount] = useState('alice');
  const [balance, setBalance] = useState<number | null>(null);
  const [recipient, setRecipient] = useState('');
  const [amount, setAmount] = useState('');
  const [txStatus, setTxStatus] = useState('');

  const fetchBalance = async () => {
    try {
      const res = await fetch(`${API_BASE_URL}/api/bobcoin/balance/${account}`);
      if (!res.ok) {
        setBalance(null);
        setTxStatus('Backend unreachable or no consensus node — no balance to show.');
        return;
      }
      const data = await res.json().catch(() => null);
      if (!data || data.error || data.balance === undefined) {
        setBalance(null);
        setTxStatus('Backend unreachable or no consensus node — no balance to show.');
        return;
      }
      setBalance(data.balance);
    } catch {
      // Honest-degraded: backend unreachable, never show demo funds as real.
      setBalance(null);
      setTxStatus('Backend unreachable — showing no balance.');
    }
  };

  const handleTransfer = async (e: React.FormEvent) => {
    e.preventDefault();
    setTxStatus('Broadcasting transfer...');
    try {
      const res = await fetch(`${API_BASE_URL}/api/bobcoin/process`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ sender: account, recipient, amount: parseFloat(amount) || 0 })
      });
      if (!res.ok) {
        setTxStatus('Transfer failed: backend unreachable, nothing was sent.');
        return;
      }
      const data = await res.json().catch(() => null);
      if (!data) {
        setTxStatus('Transfer failed: backend unreachable, nothing was sent.');
        return;
      }
      if (data.error) {
        setTxStatus(`Transfer failed: ${data.error} (consensus node unreachable?)`);
      } else if (data.tx_hash) {
        setTxStatus(`Transfer confirmed: ${data.tx_hash}`);
      } else {
        setTxStatus('Process returned without confirmation (no tx hash) — verify before resending.');
      }
    } catch {
      setTxStatus('Transfer failed: backend unreachable, nothing was sent.');
    }
  };

  return (
    <section className="dashboard-card" title="Native economic micropayment settlement layer using Bobcoin consensus">
      <h3>Bobcoin Consensus & Micropayments</h3>
      <div className="form-row">
        <label title="Target Bobcoin wallet address or alias">Active Account:</label>
        <input value={account} onChange={e => setAccount(e.target.value)} />
        <button className="action-button secondary" onClick={fetchBalance} title="Query the ledger for active account balance">Check</button>
      </div>
      {balance !== null && <p className="stat-highlight">Balance: <strong>{balance} BOB</strong></p>}
      <form onSubmit={handleTransfer} className="sub-form">
        <h4>Transfer Bobcoin</h4>
        <input placeholder="Recipient account / address" value={recipient} onChange={e => setRecipient(e.target.value)} required />
        <input placeholder="Amount" type="number" step="0.01" value={amount} onChange={e => setAmount(e.target.value)} required />
        <button type="submit" className="action-button" title="Sign and propagate cryptographic payment across the mesh">Send BOB Transaction</button>
      </form>
      {txStatus && <p className="tx-status">{txStatus}</p>}
    </section>
  );
};
