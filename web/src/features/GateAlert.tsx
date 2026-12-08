// What the player must know (lib/gateAlert.ts), as a slim strip over the gate, in the look of the DHD's panels: it fades in, stays while a gate dials in, a few
// seconds for what lasts, then leaves it to the line in the corner (./Dhd.tsx `whereabouts`). It never flashes.
import { useEffect, useRef, useState } from 'react';
import { STRIP_FOR, type GateAlert } from '../lib/gateAlert.ts';
import './gateAlert.css';

/** Whether the strip is up: from what it says starting, for as long as it stays. */
export function useStrip(alert: GateAlert | null): boolean {
  const [done, setDone] = useState<string | null>(null);
  const seen = useRef(new Set<string>());
  const key = alert?.key ?? null;
  const stays = alert?.stays ?? false;
  const once = alert?.once ?? false;
  useEffect(() => {
    setDone(null);
    if (key === null || stays) return;
    if (once && seen.current.has(key)) return setDone(key);
    seen.current.add(key);
    const timer = setTimeout(() => setDone(key), STRIP_FOR);
    return () => clearTimeout(timer);
  }, [key, stays, once]);
  return key !== null && done !== key;
}

/** `onAct`: its link is clicked. */
export function GateStrip({ alert, up, onAct }: { alert: GateAlert | null; up: boolean; onAct: () => void }) {
  // (What it said last, as it fades out.)
  const last = useRef<GateAlert | null>(null);
  if (alert && up) last.current = alert;
  const shown = last.current;
  return (
    <>
      <p className="alertHeard" role="status">
        {alert && [alert.text, alert.note].filter(Boolean).join('. ')}
      </p>
      {shown && (
        <p className={alert && up ? `gateStrip ${shown.tone} up` : `gateStrip ${shown.tone}`}>
          <i className="alertDot" />
          <span>{shown.text}</span>
          {shown.action && (
            <button type="button" className="noticeLink" onClick={onAct}>
              {shown.action}
            </button>
          )}
          {shown.note && <small>{shown.note}</small>}
          {shown.chevrons !== undefined && (
            <span className="stripChevrons">
              {Array.from({ length: 7 }, (_, i) => (
                <i key={i} className={i < shown.chevrons! ? 'lit' : undefined} />
              ))}
            </span>
          )}
        </p>
      )}
    </>
  );
}
