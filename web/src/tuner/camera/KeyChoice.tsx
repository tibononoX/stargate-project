// A key picked by pressing it (Play in 3D's Options > Game): its button clicked, the next key pressed is it, if nothing else has it, the `others` one
// picks included; Esc, or a click elsewhere, keeps the one there was.
import { useEffect, useState } from 'react';
import { useKeyName } from '../../features/useKeyName.ts';
import { canUse, keyName } from '../../lib/character/useKey.ts';

export function KeyChoice({ label, value, others, onChange }: { label: string; value: string; others: readonly string[]; onChange: (code: string) => void }) {
  /** Asking for it; what was pressed and can't be it. */
  const [asks, setAsks] = useState<{ taken: string } | null>(null);
  const name = useKeyName(value);
  useEffect(() => {
    if (!asks) return;
    const key = (e: KeyboardEvent) => {
      // (Before the menu's own Esc, and the game's keys.)
      e.preventDefault();
      e.stopImmediatePropagation();
      if (e.repeat) return;
      const can = canUse(e.code, others);
      if (can) onChange(e.code);
      setAsks(can || e.code === 'Escape' ? null : { taken: keyName(e.code) });
    };
    window.addEventListener('keydown', key, true);
    return () => window.removeEventListener('keydown', key, true);
  }, [asks, others, onChange]);
  return (
    <button type="button" aria-label={`${label}: ${name}`} onClick={() => setAsks(asks ? null : { taken: '' })} onBlur={() => setAsks(null)}>
      {!asks ? name : asks.taken ? `Not ${asks.taken}: another…` : 'Press a key…'}
    </button>
  );
}
