import React, { useState } from 'react';
import { API_BASE_URL } from '../config';

interface GovernancePanelProps {
  neutralityIndex: number;
  bestArbitrator?: string;
}

export const GovernancePanel: React.FC<GovernancePanelProps> = ({
  neutralityIndex,
  bestArbitrator
}) => {
  const [peerId, setPeerId] = useState('');
  const [uptime, setUptime] = useState('120');
  const [stake, setStake] = useState('500');
  const [disputesResolved, setDisputesResolved] = useState('12');
  const [status, setStatus] = useState('');

  const handleSubmitMetric = async (e: React.FormEvent) => {
    e.preventDefault();
    setStatus('Submitting metric to governance consensus...');
    try {
      // Backend NeutralityMetric: { peer_id, score, completed_tasks, disputed_tasks, uptime_ratio }.
      // UI collects hrs/stake/resolved, so translate here; score is recomputed server-side.
      const uptimeHours = parseInt(uptime) || 0;
      const res = await fetch(`${API_BASE_URL}/api/governance/register_metric`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          peer_id: peerId,
          score: 0,
          completed_tasks: parseInt(disputesResolved) || 0,
          disputed_tasks: 0,
          uptime_ratio: Math.min(Math.max(uptimeHours / 720, 0), 1)
        })
      });
      if (!res.ok) {
        setStatus('Metric rejected by backend (no score returned). Nothing was recorded.');
        return;
      }
      const data = await res.json().catch(() => null);
      if (!data || data.error || typeof data.score !== 'number') {
        setStatus('Metric rejected by backend (no score returned). Nothing was recorded.');
      } else {
        setStatus(`Neutrality metric recorded! Calculated Score: ${(data.score * 100).toFixed(1)}%`);
      }
    } catch {
      setStatus('Metric failed: backend unreachable, nothing was recorded.');
    }
  };

  return (
    <section className="dashboard-card" title="Algorithmic reputation and dispute arbitration governance">
      <h3>Governance & Neutrality Scoring</h3>
      <div className="status-grid">
        <div className="status-item">
          <label title="Elected automated arbitrator node for mesh escrow disputes">Active Arbitrator:</label>
          <span className="mono">{bestArbitrator || 'None Available'}</span>
        </div>
        <div className="status-item">
          <label title="Weighted neutrality index across active cluster">Current Node Neutrality:</label>
          <span className="neutrality-val">{(neutralityIndex * 100).toFixed(1)}%</span>
        </div>
      </div>
      <form onSubmit={handleSubmitMetric} className="sub-form">
        <h4>Register Node Neutrality Metric</h4>
        <input
          placeholder="Peer ID or Alias to score"
          value={peerId}
          onChange={e => setPeerId(e.target.value)}
          required
        />
        <div className="metric-row">
          <div>
            <label>Uptime (hrs)</label>
            <input type="number" value={uptime} onChange={e => setUptime(e.target.value)} />
          </div>
          <div>
            <label title="Not sent to the backend in this build — NeutralityMetric carries no stake field">Stake (BOB, display-only)</label>
            <input type="number" value={stake} onChange={e => setStake(e.target.value)} />
          </div>
          <div>
            <label>Resolved</label>
            <input type="number" value={disputesResolved} onChange={e => setDisputesResolved(e.target.value)} />
          </div>
        </div>
        <button type="submit" className="action-button" title="Publish neutrality metric (uptime + resolved; stake is display-only in this build)">
          Register Neutrality Metric
        </button>
      </form>
      {status && <p className="tx-status">{status}</p>}
    </section>
  );
};
