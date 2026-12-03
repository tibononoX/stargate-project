// Phase 1 placeholder: proves the page, the shared package and the API are wired together.
import { useEffect, useState } from 'react';
import { PROTOCOL_VERSION } from '@stargate/shared';

type Health = 'checking' | 'ok' | 'down' | 'mismatch';

export function App() {
  const [health, setHealth] = useState<Health>('checking');

  useEffect(() => {
    let cancelled = false;
    fetch('/api/health')
      .then((res) => (res.ok ? res.json() : Promise.reject(new Error(String(res.status)))))
      .then((body: { protocol?: number }) => {
        if (!cancelled) setHealth(body.protocol === PROTOCOL_VERSION ? 'ok' : 'mismatch');
      })
      .catch(() => {
        if (!cancelled) setHealth('down');
      });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <main className="placeholder">
      <h1>Stargate</h1>
      <p>Rebuild in progress.</p>
      <p className={`health ${health}`}>Server: {health}</p>
    </main>
  );
}
