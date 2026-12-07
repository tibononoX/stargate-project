// The SGC's keyboard (the owner's request, 2026-12-07, with photographs of one; docs/DHD_PLAN.md): an old PC's, the gate's symbols stuck on its
// keys, what Earth and the planets that dial as it does are dialled on. The symbols are where they are on the owner's: in the gate's order,
// from Q to the right, row after row; the emblem and Enter are the red button, the spare key at the end of the last row works the iris.
// Whole on a computer, its main block alone in a narrow window, and on a phone the same keys in rows of eight. Places in key widths
// (19.05 mm), from the back left corner of the keys: x to the right, z towards whoever types. Pure.
import type { Glyph } from '@stargate/shared';

/** A key's width and depth, m. */
export const KEY_M = 0.01905;

export type BoardKind = 'full' | 'main' | 'pad';

/** What a key does: a symbol, the red button, the iris; or nothing. */
export type CapDoes = 'glyph' | 'enter' | 'emblem' | 'iris' | null;

/**
 * A key: where it is and how big, its colour, what is printed on it (lines), what it does and the number of its lights (-1: none). `iso`: Enter's
 * own shape, a step in its left side.
 */
export type Cap = { x: number; z: number; w: number; d: number; grey: boolean; print: readonly string[]; does: CapDoes; key: number; glyph: Glyph | null; iso: boolean };

/** Blocks of keys in the case, each in a dark well; `margin`: the case round them (left and right, behind, in front); its lamps' plate. */
export type Board = {
  kind: BoardKind;
  caps: readonly Cap[];
  wells: readonly (readonly [number, number, number, number])[];
  width: number;
  depth: number;
  margin: { side: number; back: number; front: number };
  lamps: readonly [number, number, number, number] | null;
  /** The keys that light, in their lights' order: the symbols', then Enter, the emblem, the iris's. */
  keys: readonly Cap[];
};

/** Symbols on the ring: one a place. */
const SLOTS = 39;
/** How many keys can light: the symbols, Enter, the emblem, the iris. */
export const BOARD_KEYS = SLOTS + 3;

type Plain = [x: number, z: number, w: number, d: number, grey: 0 | 1, ...print: string[]];

/** The main block's rows, the numbers' the first. */
const ROW = { numbers: 0, q: 1, a: 2, z: 3, last: 4 } as const;
const NUMBERS = ['¬ `', '! 1', '" 2', '£ 3', '$ 4', '% 5', '^ 6', '& 7', '* 8', '( 9', ') 0', '_ -', '+ ='];
const MAIN: readonly Plain[] = [
  ...NUMBERS.map((n, i): Plain => [i, ROW.numbers, 1, 1, 0, ...n.split(' ')]),
  [13, ROW.numbers, 2, 1, 1, '←'],
  [0, ROW.q, 1.5, 1, 1, '⇤', '⇥'],
  [0, ROW.a, 1.75, 1, 1, 'Caps', 'Lock'],
  [0, ROW.z, 1.25, 1, 1, '⇧'],
  [1.25, ROW.z, 1, 1, 0, '—'],
  [12.25, ROW.z, 2.75, 1, 1, '⇧'],
  [3.75, ROW.last, 6.25, 1, 0],
];
/** Where the symbols are: their key, by their place on the gate's ring. */
const SEATS: readonly (readonly [x: number, z: number, w: number, grey: boolean])[] = [
  ...Array.from({ length: 12 }, (_, i) => [1.5 + i, ROW.q, 1, false] as const),
  ...Array.from({ length: 11 }, (_, i) => [1.75 + i, ROW.a, 1, false] as const),
  ...Array.from({ length: 10 }, (_, i) => [2.25 + i, ROW.z, 1, false] as const),
  ...[0, 1.25, 2.5, 10, 11.25, 12.5].map((x) => [x, ROW.last, 1.25, true] as const),
];

/** What the whole keyboard has besides: the function keys (1.4 rows further back), the middle block, the numbers' pad. */
const FROM_TOP = -1.4;
const REST: readonly Plain[] = [
  [0, FROM_TOP, 1, 1, 1, 'Esc'],
  ...Array.from({ length: 12 }, (_, i): Plain => [2 + i + 0.5 * Math.floor(i / 4), FROM_TOP, 1, 1, i >= 4 && i < 8 ? 1 : 0, `F${i + 1}`]),
  [15.25, FROM_TOP, 1, 1, 1, 'Print', 'Screen'],
  [16.25, FROM_TOP, 1, 1, 1, 'Scroll', 'Lock'],
  [17.25, FROM_TOP, 1, 1, 1, 'Pause'],
  ...(['Insert', 'Home', 'Page Up', 'Delete', 'End', 'Page Down'] as const).map((n, i): Plain => [15.25 + (i % 3), Math.floor(i / 3), 1, 1, 1, ...n.split(' ')]),
  [16.25, 3, 1, 1, 1, '↑'],
  [15.25, 4, 1, 1, 1, '←'],
  [16.25, 4, 1, 1, 1, '↓'],
  [17.25, 4, 1, 1, 1, '→'],
  [18.5, 0, 1, 1, 1, 'Num', 'Lock'],
  [19.5, 0, 1, 1, 1, '/'],
  [20.5, 0, 1, 1, 1, '*'],
  [21.5, 0, 1, 1, 1, '-'],
  ...['7', '8', '9', '4', '5', '6', '1', '2', '3'].map((n, i): Plain => [18.5 + (i % 3), 1 + Math.floor(i / 3), 1, 1, 0, n]),
  [21.5, 1, 1, 2, 1, '+'],
  [21.5, 3, 1, 2, 1, 'Enter'],
  [18.5, 4, 2, 1, 0, '0'],
  [20.5, 4, 1, 1, 0, '.'],
];

/** A phone's rows: eight keys each. */
const ACROSS = 8;

/** The keyboard for these symbols (a planet's: features/Dhd.tsx). One no other gate has (Earth's own) is on Q, else that key is spare. */
export function boardOf(kind: BoardKind, glyphs: readonly Glyph[]): Board {
  const pad = kind === 'pad';
  const keys: Cap[] = [];
  const does = (cap: Omit<Cap, 'key'>): Cap => {
    const made = { ...cap, key: keys.length };
    keys.push(made);
    return made;
  };
  const plain = ([x, z, w, d, grey, ...print]: Plain): Cap => ({ x, z, w, d, grey: grey === 1, print, does: null, key: -1, glyph: null, iso: false });
  const seat = (i: number) => (pad ? ([i % ACROSS, Math.floor(i / ACROSS), 1, false] as const) : SEATS[i]!);
  const symbols = Array.from({ length: SLOTS }, (_, slot) => {
    const [x, z, w, grey] = seat(slot);
    const glyph = glyphs.find((g) => g.ringSlot === slot);
    return glyph ? does({ x, z, w, d: 1, grey, print: [glyph.letter], does: 'glyph', glyph, iso: false }) : plain([x, z, w, 1, grey ? 1 : 0, '—']);
  });
  const key = (x: number, z: number, w: number, d: number, grey: boolean, print: string, what: CapDoes, iso = false) => does({ x, z, w, d, grey, print: [print], does: what, glyph: null, iso });
  const enter = pad ? key(2, 5.15, 6, 1, true, '↵', 'enter') : key(13.5, ROW.q, 1.5, 2, true, '↵', 'enter', true);
  const emblem = pad ? key(0, 5.15, 2, 1, false, 'SGC', 'emblem') : key(12.75, ROW.a, 1, 1, false, 'SGC', 'emblem');
  const iris = pad ? key(7, 4, 1, 1, true, '—', 'iris') : key(13.75, ROW.last, 1.25, 1, true, '—', 'iris');
  // Back to front, so each hides what is behind it.
  const caps = [...symbols, enter, emblem, iris, ...(pad ? [] : MAIN.map(plain)), ...(kind === 'full' ? REST.map(plain) : [])].sort((a, b) => a.z - b.z || a.x - b.x);
  const size = { full: { width: 22.5, depth: 5 }, main: { width: 15, depth: 5 }, pad: { width: ACROSS, depth: 6.15 } }[kind];
  return {
    kind,
    caps,
    keys,
    ...size,
    margin: { full: { side: 0.42, back: 3, front: 0.85 }, main: { side: 0.42, back: 0.75, front: 0.85 }, pad: { side: 0.2, back: 0.3, front: 0.3 } }[kind],
    wells: {
      full: [[0, FROM_TOP, 1, 1], [2, FROM_TOP, 4, 1], [6.5, FROM_TOP, 4, 1], [11, FROM_TOP, 4, 1], [15.25, FROM_TOP, 3, 1], [0, 0, 15, 5], [15.25, 0, 3, 2], [16.25, 3, 1, 1], [15.25, 4, 3, 1], [18.5, 0, 4, 5]] as const,
      main: [[0, 0, 15, 5]] as const,
      pad: [[0, 0, ACROSS, 5], [0, 5.15, ACROSS, 1]] as const,
    }[kind],
    lamps: kind === 'full' ? [18.5, FROM_TOP, 4, 1] : null,
  };
}

/** A key's outline, so far inside its place on each side: clockwise as seen from above, from its back left corner. */
export function capOutline(cap: Pick<Cap, 'x' | 'z' | 'w' | 'd' | 'iso'>, inside: { side: number; back: number; front: number }): [number, number][] {
  const { side, back, front } = inside;
  const [x0, x1, z0, z1] = [cap.x + side, cap.x + cap.w - side, cap.z + back, cap.z + cap.d - front];
  // (Enter: a quarter of a key narrower in its second row.)
  return cap.iso ? [[x0, z0], [x1, z0], [x1, z1], [x0 + 0.25, z1], [x0 + 0.25, cap.z + 1 - front], [x0, cap.z + 1 - front]] : [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
}
