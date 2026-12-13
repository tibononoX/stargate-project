// The three keys one picks in Play in 3D's Options > Game, kept with the settings (lib/settings.ts). The one that uses what the character stands at, the
// DHD (the owner's request, 2026-12-12: F by default; before, E), the 2D game's too; the one that opens and shuts Play in 3D's address book, anywhere
// (their request, the same day: H by default); and the one that turns his flashlight on and off (their request, 2026-12-13: T by default). By their places on the keyboard (`KeyboardEvent.code`), as the walking keys (controls.ts); called by what is
// written on them there where the browser says (Chrome and Edge), else on an English keyboard. Pure but for that.
export const USE_KEY = 'KeyF';
export const BOOK_KEY = 'KeyH';
export const TORCH_KEY = 'KeyT';
/** What the character and Play in 3D's view have already (controls.ts; src/tuner/camera/hand.ts: its flying keys aside, no DHD is used then). */
const TAKEN = ['KeyW', 'KeyA', 'KeyS', 'KeyD', 'KeyC', 'KeyV', 'KeyM', 'KeyG'];
/** Whether it can be picked: a letter, a digit or a sign that nothing else has; `others`: the other keys picked (one, or a list). */
export const canUse = (code: string, others: string | readonly string[] = '') =>
  /^(Key[A-Z]|Digit\d|Backquote|Bracket(Left|Right)|Semicolon|Quote|Comma|Period|Slash|Backslash|IntlBackslash)$/.test(code) && !TAKEN.includes(code) && !(typeof others === 'string' ? [others] : others).includes(code);
/** The three of them, from what was kept (null: nothing): each as it comes where that can't be it, else the first of the three defaults none has; never two the same. */
export function keysKept(use: string | null, book: string | null, torch: string | null = null): { useKey: string; bookKey: string; torchKey: string } {
  const pick = (kept: string | null, own: string, taken: string[]) => (kept !== null && canUse(kept, taken) ? kept : [own, USE_KEY, BOOK_KEY, TORCH_KEY].find((k) => !taken.includes(k))!);
  const useKey = pick(use, USE_KEY, []);
  const bookKey = pick(book, BOOK_KEY, [useKey]);
  return { useKey, bookKey, torchKey: pick(torch, TORCH_KEY, [useKey, bookKey]) };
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
