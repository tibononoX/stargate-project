// "Save as new defaults", in every editor of the game's numbers (the owner's request, 2026-12-08: no more copying them out to paste elsewhere): writes them into the game's code
// (web/saveDefaults.ts, src/lib/saved.ts). In development only, on the computer the game is made on: the site can't change its own code, and doesn't show it.
import { useState } from 'react';
import { tidy } from '../lib/saved.ts';

export function SaveDefaults({ editors, onSaved, className, disabled }: { /** What to save, by editor (web/saveDefaults.ts `EDITORS`). */ editors: () => Record<string, object>; /** Saved: the page's own idea of the defaults changes; none: the page is loaded again. */ onSaved?: () => void; className?: string; disabled?: boolean }) {
  const [said, setSaid] = useState('');
  if (!import.meta.env.DEV) return null;
  const save = async () => {
    setSaid('Saving…');
    try {
      for (const [name, value] of Object.entries(editors())) {
        const answer = await fetch(`/__defaults/${name}`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(tidy(value)) });
        if (!answer.ok) throw new Error(`${answer.status} ${await answer.text()}`);
      }
      setSaid('Saved');
      if (onSaved) onSaved();
      else setTimeout(() => location.reload(), 500);
      setTimeout(() => setSaid(''), 2500);
    } catch (e) {
      setSaid(`Not saved: ${e instanceof Error ? e.message : String(e)}`);
    }
  };
  return (
    <button type="button" className={className} disabled={disabled} onClick={() => void save()} aria-live="polite">
      {said || 'Save as new defaults'}
    </button>
  );
}
