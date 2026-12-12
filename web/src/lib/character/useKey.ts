// The two keys one picks in Play in 3D's Options > Game, kept with the settings (lib/settings.ts). The one that uses what the character stands at, the
// DHD (the owner's request, 2026-12-12: F by default; before, E), the 2D game's too; and the one that opens and shuts Play in 3D's address book, anywhere
// (their request, the same day: H by default). By their places on the keyboard (`KeyboardEvent.code`), as the walking keys (controls.ts); called by what is
// written on them there where the browser says (Chrome and Edge), else on an English keyboard. Pure but for that.
export const USE_KEY = 'KeyF';
export const BOOK_KEY = 'KeyH';
/** What the character and Play in 3D's view have already (controls.ts; src/tuner/camera/hand.ts: its flying keys aside, no DHD is used then). */
const TAKEN = ['KeyW', 'KeyA', 'KeyS', 'KeyD', 'KeyC', 'KeyV', 'KeyM', 'KeyG'];
/** Whether it can be picked: a letter, a digit or a sign that nothing else has; `other`: the other of the two. */
export const canUse = (code: string, other = '') => /^(Key[A-Z]|Digit\d|Backquote|Bracket(Left|Right)|Semicolon|Quote|Comma|Period|Slash|Backslash|IntlBackslash)$/.test(code) && !TAKEN.includes(code) && code !== other;
/** The two of them, from what was kept (null: nothing): each as it comes where that can't be it, never both the same. */
export function keysKept(use: string | null, book: string | null): { useKey: string; bookKey: string } {
  const useKey = use !== null && canUse(use) ? use : USE_KEY;
  return { useKey, bookKey: book !== null && canUse(book, useKey) ? book : useKey === BOOK_KEY ? USE_KEY : BOOK_KEY };
}

type Layout = { get(code: string): string | undefined };
let layout: Layout | null = null;
/** Asks the browser what is written on the keys, once; `then`: called if it says. */
export function readLayout(then: () => void): void {
  const { keyboard } = navigator as { keyboard?: { getLayoutMap?: () => Promise<Layout> } };
  if (layout || !keyboard?.getLayoutMap) return;
  keyboard.getLayoutMap().then(
    (map) => {
      layout = map;
      then();
    },
    () => undefined,
  );
}
/** What a key is called. */
export const keyName = (code: string, map: Layout | null = layout) => (map?.get(code) ?? code.replace(/^(Key|Digit)/, '')).toUpperCase();
