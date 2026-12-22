import React, { useState, useEffect } from 'react';
import { API_BASE_URL } from '../config';

interface SwarmMsg {
  id?: string;
  topic: string;
  content?: string;
  payload?: string;
  sender?: string;
  timestamp?: number;
}

export const SwarmMessagePanel: React.FC = () => {
  const [topic, setTopic] = useState('xrnet-global');
  const [message, setMessage] = useState('');
  const [recentMessages, setRecentMessages] = useState<SwarmMsg[]>([]);
  const [statusText, setStatusText] = useState('');
  const [feedLive, setFeedLive] = useState(true);

  const fetchRecent = async () => {
    try {
      const res = await fetch(`${API_BASE_URL}/api/messages/recent`);
      if (res.ok) {
        const data = await res.json().catch(() => null);
        if (!data) {
          setFeedLive(false);
          return;
        }
        const list = Array.isArray(data) ? data : (data.messages || []);
        setRecentMessages(list);
        setFeedLive(true);
      } else {
        setFeedLive(false);
      }
    } catch {
      // Standalone mode fallback: keep local list, label the feed honestly below.
      setFeedLive(false);
    }
  };

  useEffect(() => {
    fetchRecent();
    const interval = setInterval(fetchRecent, 4000);
    return () => clearInterval(interval);
  }, []);

  const handleBroadcast = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!message) return;
    setStatusText('Publishing to swarm...');
    try {
      const res = await fetch(`${API_BASE_URL}/api/messages/send`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ topic, content: message, message, sender: 'local' })
      });
      if (!res.ok) {
        setStatusText('Broadcast failed: backend unreachable, nothing was sent.');
        return;
      }
      setStatusText('Broadcast published successfully');
      setMessage('');
      fetchRecent();
    } catch {
      setStatusText('Broadcast failed: backend unreachable, nothing was sent.');
    }
  };

  return (
    <section className="dashboard-card" title="Real-time multi-hop message dissemination across Gossipsub mesh topics">
      <h3>Global Mesh Feed & Broadcast</h3>
      <div className="message-feed">
        {recentMessages.length === 0 ? (
          <p className="empty-notice">{feedLive ? 'No mesh broadcasts received yet. Be the first to broadcast!' : 'Feed unreachable — showing local view only.'}</p>
        ) : (
          recentMessages.map((m, idx) => (
            <div key={m.id || idx} className="message-item">
              <span className="topic-badge">[{m.topic}]</span>
              <span className="msg-payload">{m.content || m.payload || '(empty)'}</span>
            </div>
          ))
        )}
      </div>
      {!feedLive && recentMessages.length > 0 && (
        <p className="empty-notice">Feed unreachable — showing last known local messages.</p>
      )}
      <form onSubmit={handleBroadcast} className="sub-form">
        <div className="form-row">
          <select value={topic} onChange={e => setTopic(e.target.value)} title="Target Gossipsub topic">
            <option value="xrnet-global">xrnet-global</option>
            <option value="xrnet-routing">xrnet-routing</option>
            <option value="spatial_sync">spatial_sync</option>
          </select>
          <input
            placeholder="Broadcast a message across the mesh..."
            value={message}
            onChange={e => setMessage(e.target.value)}
            required
          />
        </div>
        <button type="submit" className="action-button" title="Disseminate payload across peer swarm via Gossipsub">
          Broadcast to Swarm
        </button>
      </form>
      {statusText && <p className="tx-status">{statusText}</p>}
    </section>
  );
};
