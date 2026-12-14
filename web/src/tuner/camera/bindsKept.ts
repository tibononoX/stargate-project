// Play in 3D's controls as the player bound them (binds.ts), kept in this browser (localStorage, `controls`: the /legal page's privacy says so), read by the
// page each beat and by its Controls page (ControlsPage.tsx), which is told when they change.
import { useSyncExternalStore } from 'react';
import { DEFAULT_BINDS, bindsFrom, type Binds } from './binds.ts';

const KEY = 'controls';
const read = (): Binds => {
  try {
    const text = typeof localStorage === 'undefined' ? null : localStorage.getItem(KEY);
    return text === null ? DEFAULT_BINDS : bindsFrom(JSON.parse(text));
  } catch {
    return DEFAULT_BINDS;
  }
};
let now: Binds = read();
const told = new Set<() => void>();

/** As they are now. */
export const bindsNow = (): Binds => now;
/** Changed, and kept. */
export function setBinds(next: Binds): void {
  now = next;
  try {
    localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    // (Not kept: a private window full, or none. They hold till the page is left.)
  }
  for (const tell of told) tell();
}
/** As they are, for a React page: drawn again as they change. */
export const useBinds = (): Binds =>
  useSyncExternalStore(
    (tell) => {
      told.add(tell);
      return () => void told.delete(tell);
    },
    bindsNow,
  );
