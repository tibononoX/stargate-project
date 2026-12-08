// The clouds that rise, as sprites (drawn by lib/glDecks.ts; the owner's request, 2026-12-05: varied heaped shapes
// with a cloudy feel rather than solid 3D ones): every cell of an endless field on the low deck's plane may hold a
// cloud, its place in its cell, its size and its look its own (hashed from the cell, so nothing repeats); the weather
// lets a share of them form (lib/skyDecks.ts Convection), the first the tallest. Each one the gate sees becomes a
// sprite: where its base stands on the screen (the sky's projection, lib/skyProjection.ts), as wide as its distance
// makes it, as tall as its own proportions (the eye's, not the projection's: drawn upright, a tower never leans), seen
// from below when it is high overhead. Far to near, so that the near ones hide the far; none the far air hides
// whole.
// A cloud only ever moves with the wind (the owner's report, 2026-12-06: towers "zooming fast in the sky"): the fields
// are of fixed sizes (`HEAP_CELLS`), the weather's own in between made of the two nearest. One field stretched to the
// weather's size, as it was, swept every cloud across the sky as a storm built. As the weather changes each cloud grows
// from a wisp or dwindles to one where it is. Pure.
import { airThrough, type Air, type Convection } from './skyDecks.ts';

/** The view the sprites are placed in: its width (px) and horizon's height, the scene's width, the projection's scales. */
export type HeapView = { vw: number; horizon: number; width: number; across: number; up: number; /** Seen the other way (glDecks.ts DeckFrame). */ behind?: boolean };

/**
 * A sprite's numbers, as the shader takes them: its base's middle on the screen (px), its half width and height (px);
 * its look's seed (its whole part; the rest, about a half: which side of a tower it is on), its height over its width, its distance (km), its bearing (radians, 0 ahead, right positive); how
 * thick it is (0 a thin wisp, white through; 1 a kilometre and a half or more, its base grey), how much it is seen
 * from below, its lean downwind (-1 to 1 across the screen), its anvil (below 0: a part in front of the rest of it, `inner`); its width (km), what falls from it (0 to 1),
 * how far down the ground is below its base (in its half widths, as drawn; nothing falling from it, how high its foot is
 * over the clouds' base, km: a tower's upper parts, below 0 an anvil), how much of it there is (0 to 1: forming, or lost far off).
 */
export const HEAP_FLOATS = 16;

/** The fields' cells, km: each twice the last one's. */
export const HEAP_CELLS = [0.7, 1.4, 2.8, 5.6, 11.2, 22.4] as const;

/** The fields that make the weather's clouds: the two whose cells its own lies between, each its part of them. */
export function heapFields({ cell, share }: Pick<Convection, 'cell' | 'share'>): { n: number; cell: number; share: number }[] {
  const last = HEAP_CELLS.length - 1;
  const at = Math.min(last, Math.max(0, Math.log2(Math.max(0.01, cell) / HEAP_CELLS[0])));
  const n = Math.min(last - 1, Math.floor(at));
  return [
    { n, cell: HEAP_CELLS[n]!, share: formed(share * (1 - (at - n))) },
    { n: n + 1, cell: HEAP_CELLS[n + 1]!, share: formed(share * (at - n)) },
  ].filter((f) => f.share > 0.0005);
}

/** A cell's own number for `k` (0 to 1). */
export function cellHash(i: number, j: number, k: number): number {
  let h = Math.imul(i | 0, 0x27d4eb2d) ^ Math.imul(j | 0, 0x165667b1) ^ Math.imul(k | 0, 0x9e3779b1);
  h = Math.imul(h ^ (h >>> 15), 0x85ebca6b);
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
  h ^= h >>> 16;
  return (h >>> 0) / 4294967296;
}

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const ease = (v: number) => {
  const t = clamp01(v);
  return t * t * (3 - 2 * t);
};

/**
 * How much of a cloud has grown (0 a wisp, 1 whole), its cell's number `id` (0 to 1) in a field `share` of whose cells
 * hold one: the last to form (`GROWING` of the cells) are still growing. As many more as that takes from the sky's cover.
 */
const GROWING = 0.05;
export const grownOf = (id: number, share: number) => clamp01((share - id) / GROWING);
const formed = (share: number) => share + 0.5 * Math.min(share, GROWING);

/**
 * How far the weather builds its clouds up (0 a fair day's flat heaps, 1 towers), from how deep it makes them against how
 * high their base is: the same on a world whose air is deep, its clouds' heights all stretched, as on Earth.
 */
export const toweringOf = ({ top, base }: Pick<Convection, 'top' | 'base'>) => ease((top / Math.max(0.05, base) - 1.25) / 2.2);

/**
 * A cloud's width and depth (km) from those the weather would give it: as steep as its kind can be (the owner,
 * 2026-12-06: a fair day's small clouds, as deep as the air let them, stood in the sky as pillars). A fair day's heap
 * at most a third to three fifths as deep as it is wide, a tower up to nearly twice; one too deep for its width grows wider for part of it,
 * a tower for all of it. `own`: its own number, 0 to 1.
 */
export function builtOf(width: number, whole: number, towering: number, own: number): { width: number; whole: number } {
  const steepest = (0.28 + 0.32 * own) * (1 - towering) + (1.15 + 0.6 * own) * towering;
  const over = whole / (steepest * width);
  if (over <= 1) return { width, whole };
  const wider = width * over ** (0.4 + 0.6 * towering);
  return { width: wider, whole: steepest * wider };
}

/** Where clouds gather and where they leave gaps, over the cells of a field: how many more or fewer of them form there (about 1). */
export function gathered(i: number, j: number, n: number): number {
  const [u, v] = [i / 3, j / 3];
  const [a, b] = [Math.floor(u), Math.floor(v)];
  const at = (x: number, y: number) => cellHash(a + x, b + y, 7000 + n);
  const [s, t] = [ease(u - a), ease(v - b)];
  const noise = (at(0, 0) * (1 - s) + at(1, 0) * s) * (1 - t) + (at(0, 1) * (1 - s) + at(1, 1) * s) * t;
  return 0.35 + (GATHERED - 0.35) * noise;
}
const GATHERED = 1.65;

/** A cloud's own build: how wide it is against its field's, from a slim turret to a massive one. */
export const buildOf = (own: number, field: number) => (field >= 2 ? 1.15 * Math.exp((own + own * own - 0.83) * 0.62) : Math.exp((own + own * own - 0.83) * 0.28));

/**
 * A part of a tower: its middle and its width (the tower's widths), how high its foot is and its height (its widths
 * too), where it lies across the tower (-1 to 1: the side of the sun or the other); an anvil's flat underside shows;
 * `inner`: 0 on the cloud's outline (its edge shines with the sun behind it) to 1 in front of the rest of it.
 */
export type Lobe = { x: number; y: number; w: number; h: number; side: number; flat: boolean; inner: number };

const between = (points: readonly (readonly [number, number])[], y: number) => {
  for (let i = 1; i < points.length; i++) {
    const [y0, w0] = points[i - 1]!;
    const [y1, w1] = points[i]!;
    if (y <= y1) return w0 + (w1 - w0) * ease((y - y0) / (y1 - y0));
  }
  return points[points.length - 1]![1];
};

/**
 * A fair day's heap (the owner, 2026-12-06: "shapes and believability" in every sky, not towers squashed flat): a few
 * domes of their own sizes side by side on one base, the tallest anywhere along it, each with smaller puffs on its crown
 * and down its front. Back to front, in its own widths; `detail` as a tower's.
 */
export function heapLobes(own: (k: number) => number, ratio: number, lean: number, detail: 0 | 1 | 2 = 2): Lobe[] {
  const domes = 2 + Math.floor(3.4 * own(0));
  const tallest = 0.62 * (own(1) - 0.5);
  const slope = 0.5 + 1.1 * own(2);
  const lobes: Lobe[] = [];
  const add = (x: number, y: number, w: number, h: number, side: number, inner: number) =>
    lobes.push({ x: x + 0.22 * lean * y, y, w, h, side: Math.min(0.9, Math.max(-0.9, 1.5 * x + side)), flat: false, inner });
  const all = Array.from({ length: domes }, (_, i) => {
    const k = 10 + 40 * i;
    const x = ((i + 0.5 + 0.55 * (own(k) - 0.5)) / domes - 0.5) * 0.8;
    // (Lower towards its ends: no wall at either.)
    const h = ratio * Math.max(0.26, (1 - slope * Math.abs(x - tallest) - 0.22 * own(k + 1)) * (1 - 2.6 * x * x));
    return { k, x, h, w: (1.05 / domes + 0.14) * (0.78 + 0.5 * own(k + 2)) };
  }).sort((a, b) => b.h - a.h);
  // (The tallest of them reaches the cloud's height.)
  const up = ratio / all[0]!.h;
  const shown = detail === 0 ? all.slice(0, 3) : all;
  for (const dome of shown) {
    // (As wide as it is tall at least: no dome a finger.)
    const h = dome.h * up;
    const d = { ...dome, w: Math.max(dome.w, h / 0.95) };
    // The crown's puffs behind, then its body, then those on its front.
    const crown = detail === 2 ? 4 : detail === 1 ? 2 : 0;
    for (let j = 0; j < crown; j++) {
      const a = Math.PI * ((j + 0.5 + 0.7 * (own(d.k + 3 + 3 * j) - 0.5)) / crown);
      const s = d.w * (detail === 2 ? 0.26 + 0.24 * own(d.k + 4 + 3 * j) : 0.4 + 0.2 * own(d.k + 4 + 3 * j));
      add(d.x - 0.36 * d.w * Math.cos(a), Math.max(0.04 * ratio, h * (0.5 + 0.46 * Math.sin(a)) - 0.84 * s), s, 0.96 * s, -0.35 * Math.cos(a), 0);
    }
    add(d.x, 0.02 - 0.07 * own(d.k + 20) * Math.min(1, 2 * ratio), d.w, 0.94 * h, 0, detail === 0 ? 0.3 : 0.8);
    const front = detail === 2 ? 3 : 0;
    for (let j = 0; j < front; j++) {
      const s = d.w * (0.24 + 0.22 * own(d.k + 22 + 3 * j));
      add(d.x + 0.62 * d.w * ((j + own(d.k + 23 + 3 * j)) / front - 0.5), h * (0.1 + 0.42 * own(d.k + 24 + 3 * j)), s, Math.min(0.7 * s, 0.6 * h), 0.5 * ((j + 0.5) / front - 0.5), 1);
    }
  }
  // The base they share: broad and low, run together, uneven, thinner towards its ends.
  const along = detail === 2 ? 5 : detail === 1 ? 3 : 1;
  for (let j = 0; j < along; j++) {
    const k = 230 + 4 * j;
    const x = along === 1 ? 0 : ((j + 0.5 + 0.35 * (own(k + 1) - 0.5)) / along - 0.5) * 0.94;
    const w = along === 1 ? 0.98 : (1.45 / along) * (0.75 + 0.55 * own(k)) * (1 - 0.35 * Math.abs(2 * x));
    add(x, (0.03 - 0.11 * own(k + 2)) * Math.min(1, 1.6 * ratio), w, Math.max(0.2 * w, Math.min(0.42 * ratio, 0.5 * w)), 0, 0.85);
  }
  return lobes;
}

/**
 * The ways a tower is built, each as often as `TOWERS` says: a broad skirt, a waist and a swelling head; a column in
 * steps; a wide heap; two heads of their own heights on one skirt; a long low bank with a few turrets standing out of
 * it; a thin neck, its head thrown over downwind; one great dome of a few big heaps.
 */
export const TOWERS = { head: 0.2, steps: 0.16, heap: 0.12, twin: 0.17, bank: 0.17, swept: 0.1, dome: 0.08 } as const;
export type Tower = keyof typeof TOWERS;

/** Which one `own` (0 to 1) makes. */
export function towerOf(own: number): Tower {
  let left = own;
  for (const kind of KINDS) if ((left -= TOWERS[kind]) < 0) return kind;
  return 'dome';
}
const KINDS = Object.keys(TOWERS) as Tower[];

/** How much wider each is for its height: a bank is long, two heads need room. */
const SPREAD: Record<Tower, number> = { head: 1, steps: 0.9, heap: 1.15, twin: 1.25, bank: 1.7, swept: 0.95, dome: 1 };

/** Its outline: how wide it is (its widths) from its foot (0) to its top (1). */
function outlineOf(kind: Tower | 'wall', m0: number, m1: number, m2: number): readonly (readonly [number, number])[] {
  switch (kind) {
    case 'steps':
      return [[0, 1], [0.2, 0.9 - 0.12 * m0], [0.36, 0.64], [0.6, 0.58 - 0.1 * m1], [0.74, 0.42], [0.92, 0.36 + 0.12 * m2], [1, 0.2]];
    case 'heap':
      return [[0, 1], [0.35, 0.94], [0.7, 0.66 + 0.12 * m0], [0.9, 0.4], [1, 0.2]];
    case 'swept':
      return [[0, 1], [0.14, 0.8], [0.36, 0.44 + 0.1 * m0], [0.62, 0.36 + 0.1 * m1], [0.84, 0.44 + 0.14 * m2], [1, 0.22]];
    case 'dome':
      return [[0, 0.92], [0.16, 0.8 - 0.1 * m0], [0.45, 0.8 + 0.08 * m1], [0.74, 0.74 + 0.1 * m1], [0.92, 0.5], [1, 0.3]];
    case 'wall':
      return [[0, 1], [0.5, 0.96], [1, 0.72 + 0.16 * m0]];
    default:
      return [[0, 1], [0.12, 0.86], [0.4, 0.3 + 0.16 * m0], [0.74, 0.42 + 0.26 * m1], [0.9, 0.34 + 0.22 * m1], [1, 0.16 + 0.1 * m2]];
  }
}

/**
 * A tower as piles of heaps, back to front (the owner, 2026-12-06: the towers "often just look the same"; one shape
 * drawn out to a tower looked like a tooth of rock; then, of one pile each, "still a bit too samey"), after the
 * photographs the owner chose: one pile, or a few of their own widths and heights on one base (`TOWERS`); in a storm its
 * top flaring out, under a flat anvil drawn out downwind. `ratio`: its height over its width; `lean`: the wind across the
 * view; `anvil`: 0 to 1; `detail`: 2 near, its main pile in six rows; 1 farther off, in three; 0 far off, three of a heap
 * or two. The same parts however it grows, each moving and swelling with it.
 */
export function towerLobes(own: (k: number) => number, ratio: number, lean: number, anvil = 0, detail: 0 | 1 | 2 = 2): Lobe[] {
  const kind = towerOf(own(0));
  const [m0, m1, m2] = [own(1), own(2), own(3)];
  const rows = detail === 2 ? 6 : 3;
  const lower = detail === 2 ? 4 : 2;
  const way = own(4) < 0.5 ? -1 : 1;
  // (Behind first: where each pile stands across the tower, how wide and how high it is, its outline, its rows.)
  const piles: [x: number, w: number, h: number, outline: Tower | 'wall', rows: number][] =
    kind === 'twin'
      ? [
          [-0.19 * way, 0.68, 1, m2 < 0.6 ? 'head' : 'steps', rows],
          [(0.2 + 0.06 * m0) * way, 0.56 + 0.12 * m1, 0.45 + 0.38 * m2, m0 < 0.5 ? 'heap' : 'head', lower],
        ]
      : kind === 'bank'
        ? [
            [(0.02 + 0.14 * m0) * way, 0.36 + 0.14 * m1, 1, m1 < 0.5 ? 'head' : 'steps', detail === 2 ? 5 : 3],
            [(-0.3 + 0.08 * m1) * way, 0.3 + 0.12 * m2, 0.55 + 0.34 * m0, 'head', lower],
            ...(m2 < 0.55 ? [[0.36 * way, 0.26 + 0.1 * m0, 0.5 + 0.3 * m1, 'heap', lower] as [number, number, number, Tower, number]] : []),
            [0, 1, 0.3 + 0.14 * m0, 'wall', detail === 0 ? 1 : 2],
          ]
        : [[0, 1, 1, kind, rows]];
  return piles.flatMap(([x, narrow, h, outline, n], p) => {
    // (None so slim that it would be a string of beads.)
    const w = Math.max(narrow, (ratio * h) / 2.2);
    const tall = (ratio * h) / w;
    const pile = pileOf((k) => own(k + 97 * p), outline, tall, lean, p === 0 ? anvil : 0, n, detail, w);
    // (Lit as one tower, each of its piles turning its own sides a little too.)
    return pile.map((l) => ({ x: x + w * l.x, y: w * l.y, w: w * l.w, h: w * l.h, side: Math.min(0.9, Math.max(-0.9, piles.length > 1 ? 0.55 * l.side + 1.5 * x : l.side)), flat: l.flat, inner: Math.max(l.inner, kind === 'bank' && outline === 'wall' ? 0.6 : 0) }));
  });
}

/**
 * A pile of heaps (in its own widths): rows of them fill its outline from the crown down, each row in front of the one
 * above and hiding its foot, the middle of each in front of its ends, small knobs on them. `share`: its width, of the
 * tower's (an anvil spreads as far over a slim turret).
 */
function pileOf(own: (k: number) => number, kind: Tower | 'wall', ratio: number, lean: number, anvil: number, rows: number, detail: 0 | 1 | 2, share: number): Lobe[] {
  const outline = outlineOf(kind, own(1), own(2), own(3));
  // (A storm's head spreads as it meets the tropopause.)
  const across = (y: number) => between(outline, y) + 0.35 * anvil * ease((y - 0.55) / 0.4);
  const swept = kind === 'swept' ? 0.4 * (Math.abs(lean) > 0.2 ? lean : own(4) < 0.5 ? -0.6 : 0.6) : 0;
  const bend = (0.28 * lean + 0.22 * (own(4) - 0.5) + swept) * Math.min(1.4, ratio) * (kind === 'wall' ? 0.2 : 1);
  const middle = (y: number) => bend * y * Math.sqrt(y);
  // How big its heaps are: a few great ones, or many small.
  const grain = kind === 'dome' ? 0.62 : 0.78 + 0.5 * own(7);
  const step = ratio / rows;
  const lobes: Lobe[] = [];
  if (anvil > 0.02) {
    const head = across(0.95);
    const far = own(5);
    const wide = head + ((0.7 + 1.5 * far) * anvil) / share;
    lobes.push({ x: middle(1) + Math.sign(lean || 1) * 0.28 * (wide - head), y: 0.9 * ratio, w: wide, h: (0.1 + 0.05 * own(6)) * ratio * (0.4 + 0.6 * anvil) + 0.03, side: 0, flat: true, inner: 0 });
  }
  let k = 8;
  for (let r = rows - 1; r >= 0; r--) {
    const y = (r + 0.35) / rows;
    const wide = across(y);
    const count = Math.min(7, Math.max(1, Math.round(between(outline, y) * grain * (kind === 'wall' ? (detail === 0 ? 2.8 : 5 + 1.5 * own(k++)) : detail === 2 ? 2.9 + 1.3 * own(k++) : detail === 1 ? 2.3 : 1.5))));
    // From its ends to its middle.
    for (let nth = 0; nth < count; nth++) {
      const c = nth % 2 ? count - 1 - (nth - 1) / 2 : nth / 2;
      const side = count === 1 ? 0.5 * (own(k) - 0.5) : (2 * c) / (count - 1) - 1;
      // (Those of the lowest row broader, run into one base.)
      // (Never so small that the rows would come apart, nor wider than the pile.)
      const w = Math.max(0.15, (r === 0 ? 1 : 1.25) * step, Math.min(1.1 * wide, (((r === 0 ? 2.1 : 1.5) * wide) / Math.max(1.4, count)) * (0.72 + 0.6 * own(k + 1))));
      // (The lowest row's, uneven: some hang a little lower, some fade a little higher.)
      const foot = r === 0 ? 0.02 - 0.06 * own(k + 2) : Math.max(0.05, (r - 0.95 - 0.35 * own(k + 2)) * step);
      // (Rounded at its shoulders, some knobs higher than others.)
      const top = (r + 1 + 0.35 * (own(k + 3) - 0.5) - (r === rows - 1 ? 0.1 : 0.45) * side * side) * step;
      lobes.push({ x: middle(y) + 0.5 * side * Math.max(0, wide - 0.72 * w) + 0.05 * (own(k + 4) - 0.5), y: foot, w, h: Math.min(1.15 * w, Math.max(0.34 * w, top - foot)), side: 0.9 * side, flat: false, inner: r === rows - 1 ? 0 : 0.8 * (1 - side * side) });
      k += 5;
    }
    // A knob on the front of the row, now and then.
    if (detail === 2) {
      const side = 1.5 * (own(k) - 0.5);
      const w = (0.11 + 0.1 * own(k + 1)) * (0.6 + 0.6 * wide);
      if (own(k + 2) < 0.7) lobes.push({ x: middle(y) + 0.5 * side * Math.max(0, wide - w), y: Math.max(r === 0 ? 0.25 * step : 0, (r + 0.1 + 0.5 * own(k + 3)) * step - 0.4 * w), w, h: 0.85 * w, side: 0.9 * side, flat: false, inner: 0.9 });
      k += 4;
    }
  }
  return lobes;
}

/**
 * The sprites of the clouds that rise, far to near (`HEAP_FLOATS` numbers each), at most `max` (the nearest); none
 * that `air` hides whole (lib/skyDecks.ts airThrough: hardly any of its top's light comes through). `open`: how much of
 * them the low deck lets show (0 to 1: they rise over it, hidden from below as it closes).
 */
export function heapSprites(cv: Convection, offset: readonly [number, number], view: HeapView, air?: Air, open = 1, max = 3200): Float32Array {
  if (cv.share < 0.0005 || open < 0.004) return new Float32Array(0);
  const scale = view.vw * view.across;
  const [ox, oz] = offset;
  const face = view.behind ? -1 : 1;
  const wind = Math.hypot(cv.wind[0], cv.wind[1]);
  const wx = wind > 0 ? cv.wind[0] / wind : 0;
  const wz = wind > 0 ? cv.wind[1] / wind : 0;
  // (Each cloud's sprites one after the other, back to front: the clouds are put in order, not every part of them.)
  const clouds: { dist: number; from: number; to: number }[] = [];
  let count = 0;
  const put = (...numbers: number[]) => {
    if ((count + 1) * HEAP_FLOATS > gathering.length) {
      const more = new Float32Array(2 * gathering.length);
      more.set(gathering);
      gathering = more;
    }
    const at = count++ * HEAP_FLOATS;
    for (let k = 0; k < HEAP_FLOATS; k++) gathering[at + k] = numbers[k]!;
  };
  const towering = toweringOf(cv);
  /** One cloud: where it stands (km from the gate), how wide and how deep the weather would have it (km), its own numbers. */
  const add = (c: { x: number; z: number; width: number; whole: number; reach: number; own: (k: number) => number; shows: number; anvil: number; rains: boolean }) => {
    const { x, z } = c;
    const built = builtOf(c.width, c.whole, towering, c.own(1));
    const width = built.width * (1 + (SPREAD[towerOf(c.own(2))] - 1) * towering);
    const dist = Math.hypot(x, cv.base, z);
    if (dist > c.reach) return;
    const dx = (face * x) / dist;
    const dy = cv.base / dist;
    const dz = (face * z) / dist;
    // Behind the view (the projection's far side).
    if (dz < -0.6) return;
    const X = dx / (1 + dz);
    const Y = dy / (1 + dz);
    const px = view.vw / 2 + X * scale;
    // A radian there, in pixels (the projection grows away from its middle).
    const perRad = (scale * (1 + X * X + Y * Y)) / 2;
    const half = (width / 2 / dist) * perRad;
    // (Its sprite reaches past its width: a leaning crown, an anvil.)
    if (half < 0.7 || px + 5 * half < 0 || px - 5 * half > view.width) return;
    const tall = Math.max(0.2, built.whole / width);
    const whole = tall * width;
    // High overhead it is seen from below: its sides foreshortened, its flat base more of it.
    const elevation = Math.asin(dy);
    const below = clamp01((elevation - 0.35) / 0.8);
    const height = 2 * tall * half * (1 - 0.5 * below);
    const py = view.horizon - Y * view.horizon * view.up;
    const bearing = Math.atan2(x, z);
    // Downwind across the screen: the wind's share along the cloud's own right.
    const lean = wx * Math.cos(bearing) - wz * Math.sin(bearing);
    const thick = Math.min(1, whole / 1.5);
    // The deep ones rain, three in five of them; seen from the side only (overhead it rains on the gate).
    const deep = clamp01((whole - 2.2) / 2.5);
    const falls = c.rains ? cv.rain * deep * Math.max(0, 1 - 3 * below) : 0;
    // A far one's base drawn higher than the sky's drawing, which squeezes its height, would put it: else its rain is
    // a line on the horizon.
    const raised = 1 + 1.8 * falls * clamp01((0.3 - elevation) / 0.18);
    const base = view.horizon - (view.horizon - py) * raised;
    const ground = falls > 0 ? ((view.horizon - base) * 2 * tall) / Math.max(1, height) : 0;
    // (Drawn fading out below a third of its light through: lost in the air below a hundredth.)
    if (air && airThrough(air, dist, cv.base + whole) < 0.01) return;
    // None comes or goes at once: thin as it forms, thin where the farthest are left out, or too small to see.
    const shows = open * c.shows * ease((c.reach - dist) / (0.15 * c.reach)) * clamp01((half - 0.7) / 0.7);
    if (shows < 0.004) return;
    // One big enough on the screen to see its parts is made of heaps, a smaller one of fewer, a speck a shape of its own:
    // each comes over the last, which goes once it is hidden (both half there, the sky would show through them).
    const from = count;
    const seen = half * (0.7 + 0.6 * tall);
    const piled = clamp01((seen - 14) / 5);
    const nearer = clamp01((seen - 34) / 12);
    const closer = clamp01((seen - 84) / 24);
    const comes = (v: number) => Math.min(1, 2 * v);
    // (A speck never taller than wide: a far tower's would be a little pillar on the horizon.)
    const speck = Math.min(1, 0.95 / tall);
    if (piled < 1) put(px, base, half, height * speck, Math.floor(c.own(0) * 997) + 0.5, tall * speck, dist, bearing, thick, below, lean, c.anvil, width, falls, ground * speck, shows * comes(1 - piled));
    // (A fair day's heap as it builds up into a tower: the one's parts over the other's, once it is as tall as that.)
    const rises = ease((tall - 0.72) / 0.16);
    for (const [detail, level] of [[0, comes(piled) * comes(1 - nearer)], [1, comes(piled) * comes(nearer) * comes(1 - closer)], [2, comes(piled) * comes(closer)]] as const) for (const tower of [false, true]) {
      const part = level * comes(tower ? rises : 1 - rises);
      if (part <= 0) continue;
      const lobes = tower ? towerLobes((k) => c.own(k + 2), tall, lean, c.anvil, detail) : heapLobes((k) => c.own(k + 2), tall, lean, detail);
      lobes.forEach((l, i) => {
        const h = half * l.w;
        const under = l.y <= 0;
        const t = l.h / l.w;
        put(
          px + 2 * half * l.x, base - 2 * half * l.y * (1 - 0.5 * below), h, 2 * t * h * (1 - 0.5 * below),
          Math.floor(c.own(i + 300) * 997) + 0.5 + 0.49 * l.side, t, dist, bearing,
          under || l.flat ? thick : 0.8 * thick, below, lean, -l.inner,
          width * l.w, under ? falls : 0, under ? (falls > 0 ? (ground * half) / h : 0) : (l.flat ? -1 : 1) * l.y * width, shows * part,
        );
      });
    }
    clouds.push({ dist, from, to: count });
  };
  for (const { n, cell, share: all } of heapFields(cv)) {
    // As far as a cloud still shows as a few pixels (and no farther than the far air lets anything through).
    const reach = Math.min(110, 20 + 22 * cell);
    for (let j = Math.floor((oz - (view.behind ? 1 : 0.35) * reach) / cell); j <= Math.ceil((oz + (view.behind ? 0.35 : 1) * reach) / cell); j++)
      for (let i = Math.floor((ox - reach) / cell); i <= Math.ceil((ox + reach) / cell); i++) {
        const own = (k: number) => cellHash(i, j, k + 4096 * (n - 1));
        const id = own(0);
        // (The deep ones in groups, with gaps between.)
        if (id >= (n >= 2 ? GATHERED * all : all)) continue;
        const share = n >= 2 ? Math.min(1, all * gathered(i, j, n)) : all;
        if (id >= share) continue;
        const x = (i + 0.15 + 0.7 * own(1)) * cell - ox;
        const z = (j + 0.15 + 0.7 * own(2)) * cell - oz;
        const size = own(3);
        // Forming, it grows from a wisp; going, it dwindles to one.
        const grown = grownOf(id, share);
        const rank = 1 - id / share;
        const width = (0.45 + 0.4 * size) * cell * 0.85 * buildOf(own(6), n);
        // The first to form the tallest; a small one low too (a cloud grows as deep as it is wide, about).
        // (Towers of every height: a few stand far over the rest.)
        const whole = Math.min(cv.top * (0.5 + 0.5 * rank * rank), cv.cap - cv.base) * (n >= 2 ? 0.36 + 0.64 * size ** 1.4 : 0.55 + 0.45 * size);
        const anvil = cv.anvil * Math.min(1, Math.max(0, (cv.top * (0.5 + 0.5 * rank * rank)) / (cv.cap - cv.base) - 0.85) / 0.15);
        const full = 0.3 + 0.7 * ease(grown);
        add({ x, z, width: width * full, whole: whole * full, reach, own: (k) => (k === 0 ? own(4) : own(k + 40)), shows: ease(grown / 0.5), anvil: anvil * ease(grown), rains: own(5) < 0.6 });
        // A deep one seldom stands alone: up to three younger ones beside it, in a line of their own, each lower than the
        // last (a storm's flanking line); they come after it and go before it.
        // (Too far off to tell apart, none.)
        const others = n >= 2 ? 3 * own(7) * clamp01((whole - 2) / 2) * clamp01((10 * cell - Math.hypot(x, z)) / (3 * cell)) : 0;
        const way = 2 * Math.PI * own(8);
        let from = 0.35 * width;
        for (let m = 0; m < others; m++) {
          const k = 9 + 5 * m;
          const young = Math.min(1.6 * grown - 0.35 - 0.15 * m, others - m, 1);
          if (young <= 0) break;
          const wide = width * (0.85 - 0.13 * m) * (0.6 + 0.6 * own(k));
          from += 0.45 * wide;
          const side = 0.3 * width * (own(k + 1) - 0.5);
          const grows = 0.3 + 0.7 * ease(young);
          add({
            x: x + from * Math.cos(way) - side * Math.sin(way),
            z: z + from * Math.sin(way) + side * Math.cos(way),
            width: wide * grows,
            whole: whole * (0.72 - 0.17 * m) * (0.7 + 0.35 * own(k + 2)) * grows,
            reach,
            own: (q) => own(q + 400 * (m + 1) + 40),
            shows: ease(young / 0.5),
            anvil: 0,
            rains: false,
          });
          from += 0.35 * wide;
        }
      }
  }
  clouds.sort((a, b) => b.dist - a.dist);
  // (Past `max`, the farthest are left out.)
  let skip = 0;
  let left = count;
  while (left > max) left -= clouds[skip]!.to - clouds[skip++]!.from;
  const out = new Float32Array(left * HEAP_FLOATS);
  let at = 0;
  for (const { from, to } of clouds.slice(skip)) {
    out.set(gathering.subarray(from * HEAP_FLOATS, to * HEAP_FLOATS), at);
    at += (to - from) * HEAP_FLOATS;
  }
  return out;
}

/** Where the sprites are gathered before they are put in order (kept from one time to the next). */
let gathering = new Float32Array(1024 * HEAP_FLOATS);
