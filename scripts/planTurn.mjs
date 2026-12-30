// Waits until the Claude plan has room for a session that was told to wait (the owner, 2026-12-30: fewer sessions at once, in their order; docs/workflow/9-tokens.md, "By the
// plan's pace"), then ends: started in the background by that session, its end wakes it. It costs nothing meanwhile.
//
//   node scripts/planTurn.mjs <the session's id, as scripts/workflowHook.mjs gives it>
//
// The owner's overview (rust/overview, view/order.rs) says who waits, in `pace.json` beside the turns; a mark in `awaits/`, renewed while this runs, tells it that this one would
// go on. With the overview closed nothing is known to have changed, so it goes on waiting, but past the time the plan's week starts again.
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { folder } from './turn.mjs';
import { paceNow, startsAgain } from './workflowHook.mjs';

const EVERY = 20_000;

/** Whether a session that waits may go on. */
export function mayGo(turns, id, since, now) {
  const starts = startsAgain(turns);
  if (since < starts && starts <= now) return true;
  const p = paceNow(turns, starts, now);
  return !!p && p.level !== 'land' && !p.waits?.includes(id);
}

/** Waits, its mark renewed at each look, and takes it away. */
export async function wait(turns, id, every = EVERY) {
  const [since, mark] = [Date.now(), path.join(turns, 'awaits', id)];
  mkdirSync(path.dirname(mark), { recursive: true });
  try {
    do {
      writeFileSync(mark, String(process.pid));
      await new Promise((go) => setTimeout(go, every));
    } while (!mayGo(turns, id, since, Date.now()));
  } finally {
    rmSync(mark, { force: true });
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const id = process.argv[2] ?? '';
  if (!/^[\w-]+$/.test(id)) {
    console.error('[plan] node scripts/planTurn.mjs <the session\'s id>');
    process.exitCode = 1;
  } else {
    await wait(folder(), id);
    console.log('[plan] There is room for this session now: go on with the next step of what is agreed.');
  }
}
