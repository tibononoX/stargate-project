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
export type HeapView = { vw: number; horizon: number; width: number; across: number; up: number };

/**
 * A sprite's numbers, as the shader takes them: its base's middle on the screen (px), its half width and height (px);
 * its look's seed (its whole part; the rest, about a half: which side of a tower it is on), its height over its width, its distance (km), its bearing (radians, 0 ahead, right positive); how
 * thick it is (0 a thin wisp, white through; 1 a kilometre and a half or more, its base grey), how much it is seen
 * from below, its lean downwind (-1 to 1 across the screen), its anvil; its width (km), what falls from it (0 to 1),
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

/** A cloud's own build: how wide it is against its field's, from a slim turret to a massive one. */
export const buildOf = (own: number, field: number) => (field >= 2 ? 1.15 * Math.exp((own + own * own - 0.83) * 0.62) : Math.exp((own + own * own - 0.83) * 0.28));

/**
 * A part of a tower: its middle and its width (the tower's widths), how high its foot is and its height (its widths
 * too), where it lies across the tower (-1 to 1: the side of the sun or the other); an anvil's flat underside shows.
 */
export type Lobe = { x: number; y: number; w: number; h: number; side: number; flat: boolean };

const between = (points: readonly (readonly [number, number])[], y: number) => {
  for (let i = 1; i < points.length; i++) {
    const [y0, w0] = points[i - 1]!;
    const [y1, w1] = points[i]!;
    if (y <= y1) return w0 + (w1 - w0) * ease((y - y0) / (y1 - y0));
  }
  return points[points.length - 1]![1];
};

/**
 * A tower as a pile of heaps, back to front (the owner, 2026-12-06: the towers "often just look the same"; one shape
 * drawn out to a tower looked like a tooth of rock), after the photographs the owner chose: a broad low skirt, a waist
 * and a swelling head; a column in steps; a wide heap; in a storm its top flaring out, under a flat anvil drawn out
 * downwind. Rows of heaps fill that outline from the crown down, each row in front of the one above and hiding its
 * foot, the middle of each in front of its ends, small knobs on them. `ratio`: its height over its width; `lean`: the
 * wind across the view; `anvil`: 0 to 1; `rows`: six, or three for one farther off. The same parts however it grows,
 * each moving and swelling with it.
 */
export function towerLobes(own: (k: number) => number, ratio: number, lean: number, anvil = 0, rows = 6): Lobe[] {
  const kind = own(0);
  const [m0, m1, m2] = [own(1), own(2), own(3)];
  const outline: readonly (readonly [number, number])[] =
    kind < 0.42
      ? [[0, 1], [0.12, 0.86], [0.4, 0.3 + 0.16 * m0], [0.74, 0.42 + 0.26 * m1], [0.9, 0.34 + 0.22 * m1], [1, 0.16 + 0.1 * m2]]
      : kind < 0.74
        ? [[0, 1], [0.2, 0.9 - 0.12 * m0], [0.36, 0.64], [0.6, 0.58 - 0.1 * m1], [0.74, 0.42], [0.92, 0.36 + 0.12 * m2], [1, 0.2]]
        : [[0, 1], [0.35, 0.94], [0.7, 0.66 + 0.12 * m0], [0.9, 0.4], [1, 0.2]];
  // (A storm's head spreads as it meets the tropopause.)
  const across = (y: number) => between(outline, y) + 0.35 * anvil * ease((y - 0.55) / 0.4);
  const bend = (0.28 * lean + 0.22 * (own(4) - 0.5)) * Math.min(1.4, ratio);
  const middle = (y: number) => bend * y * Math.sqrt(y);
  const step = ratio / rows;
  const lobes: Lobe[] = [];
  if (anvil > 0.02) {
    const head = across(0.95);
    const far = own(5);
    const wide = head + (0.7 + 1.5 * far) * anvil;
    lobes.push({ x: middle(1) + Math.sign(lean || 1) * 0.28 * (wide - head), y: 0.9 * ratio, w: wide, h: (0.1 + 0.05 * own(6)) * ratio * (0.4 + 0.6 * anvil) + 0.03, side: 0, flat: true });
  }
  let k = 8;
  for (let r = rows - 1; r >= 0; r--) {
    const y = (r + 0.35) / rows;
    const wide = across(y);
    const count = Math.min(6, Math.max(1, Math.round(between(outline, y) * (rows > 3 ? 2.9 + 1.3 * own(k++) : 2.3))));
    // From its ends to its middle.
    const order = Array.from({ length: count }, (_, c) => c).sort((c, d) => Math.abs(d - (count - 1) / 2) - Math.abs(c - (count - 1) / 2));
    for (const c of order) {
      const side = count === 1 ? 0.5 * (own(k) - 0.5) : (2 * c) / (count - 1) - 1;
      // (Those of the lowest row broader, run into one base.)
      const w = Math.max(0.15, (((r === 0 ? 2.1 : 1.5) * wide) / Math.max(1.4, count)) * (0.72 + 0.6 * own(k + 1)));
      // (The lowest row's, uneven: some hang a little lower, some fade a little higher.)
      const foot = r === 0 ? 0.02 - 0.06 * own(k + 2) : Math.max(0.05, (r - 0.95 - 0.35 * own(k + 2)) * step);
      // (Rounded at its shoulders, some knobs higher than others.)
      const top = (r + 1 + 0.35 * (own(k + 3) - 0.5) - (r === rows - 1 ? 0.1 : 0.45) * side * side) * step;
      lobes.push({ x: middle(y) + 0.5 * side * Math.max(0, wide - 0.72 * w) + 0.05 * (own(k + 4) - 0.5), y: foot, w, h: Math.min(1.15 * w, Math.max(0.34 * w, top - foot)), side: 0.9 * side, flat: false });
      k += 5;
    }
    // A knob on the front of the row, now and then.
    for (let c = 0; c < (rows > 3 ? 1 : 0); c++) {
      const side = 1.5 * (own(k) - 0.5);
      const w = (0.11 + 0.1 * own(k + 1)) * (0.6 + 0.6 * wide);
      if (own(k + 2) < 0.7) lobes.push({ x: middle(y) + 0.5 * side * Math.max(0, wide - w), y: Math.max(r === 0 ? 0.25 * step : 0, (r + 0.1 + 0.5 * own(k + 3)) * step - 0.4 * w), w, h: 0.85 * w, side: 0.9 * side, flat: false });
      k += 4;
    }
  }
  return lobes;
}

/**
 * The sprites of the clouds that rise, far to near (`HEAP_FLOATS` numbers each), at most `max` (the nearest); none
 * that `air` hides whole (lib/skyDecks.ts airThrough: hardly any of its top's light comes through).
 */
export function heapSprites(cv: Convection, offset: readonly [number, number], view: HeapView, air?: Air, max = 2400): Float32Array {
  if (cv.share < 0.0005) return new Float32Array(0);
  const scale = view.vw * view.across;
  const [ox, oz] = offset;
  const wind = Math.hypot(cv.wind[0], cv.wind[1]);
  const wx = wind > 0 ? cv.wind[0] / wind : 0;
  const wz = wind > 0 ? cv.wind[1] / wind : 0;
  const list: { d: number; v: number[] }[] = [];
  /** One cloud: where it stands (km from the gate), how wide and how deep it is (km), its own numbers. */
  const add = (c: { x: number; z: number; width: number; whole: number; reach: number; own: (k: number) => number; shows: number; anvil: number; rains: boolean; piles: boolean }) => {
    const { x, z } = c;
    // (Never slimmer than this: a tower stands on a foot as broad as half its height or more.)
    const width = Math.max(c.width, c.whole / (c.piles ? 1.75 : 2));
    const dist = Math.hypot(x, cv.base, z);
    if (dist > c.reach) return;
    const dx = x / dist;
    const dy = cv.base / dist;
    const dz = z / dist;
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
    const tall = Math.max(0.22, c.whole / width);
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
    const deep = clamp01((c.whole - 2.2) / 2.5);
    const falls = c.rains ? cv.rain * deep * Math.max(0, 1 - 3 * below) : 0;
    // A far one's base drawn higher than the sky's drawing, which squeezes its height, would put it: else its rain is
    // a line on the horizon.
    const raised = 1 + 1.8 * falls * clamp01((0.3 - elevation) / 0.18);
    const base = view.horizon - (view.horizon - py) * raised;
    const ground = falls > 0 ? ((view.horizon - base) * 2 * tall) / Math.max(1, height) : 0;
    // (Drawn fading out below a third of its light through: lost in the air below a hundredth.)
    if (air && airThrough(air, dist, cv.base + whole) < 0.01) return;
    // None comes or goes at once: thin as it forms, thin where the farthest are left out, or too small to see.
    const shows = c.shows * ease((c.reach - dist) / (0.15 * c.reach)) * clamp01((half - 0.7) / 0.7);
    if (shows < 0.004) return;
    // A deep one near enough to see its parts is a pile of heaps, a farther one of fewer, a far one a shape of its own:
    // each comes over the last, which goes once it is hidden (both half there, the sky would show through them).
    const piled = c.piles ? clamp01((half - 20) / 8) : 0;
    const closer = clamp01((half - 60) / 16);
    const comes = (v: number) => Math.min(1, 2 * v);
    if (piled < 1) list.push({ d: dist * (piled > 0 ? 1.02 : 1), v: [px, base, half, height, Math.floor(c.own(0) * 997) + 0.5, tall, dist, bearing, thick, below, lean, c.anvil, width, falls, ground, shows * comes(1 - piled)] });
    for (const [rows, part] of [[3, comes(piled) * comes(1 - closer)], [6, comes(piled) * comes(closer)]] as const) {
      if (part <= 0) continue;
      const lobes = towerLobes((k) => c.own(k + 2), tall, lean, c.anvil, rows);
      lobes.forEach((l, i) => {
        const h = half * l.w;
        const under = l.y <= 0;
        const t = l.h / l.w;
        list.push({
          // (Each in front of the last.)
          d: dist * (1 + 0.0003 * (lobes.length - i) + (rows === 3 ? 0.01 : 0)),
          v: [px + 2 * half * l.x, base - 2 * half * l.y * (1 - 0.5 * below), h, 2 * t * h * (1 - 0.5 * below), Math.floor(c.own(i + 300) * 997) + 0.5 + 0.49 * l.side, t, dist, bearing, under || l.flat ? thick : 0.8 * thick, below, lean, 0, width * l.w, under ? falls : 0, under ? (falls > 0 ? (ground * half) / h : 0) : (l.flat ? -1 : 1) * l.y * width, shows * part],
        });
      });
    }
  };
  for (const { n, cell, share } of heapFields(cv)) {
    // As far as a cloud still shows as a few pixels (and no farther than the far air lets anything through).
    const reach = Math.min(110, 20 + 22 * cell);
    for (let j = Math.floor((oz - 0.35 * reach) / cell); j <= Math.ceil((oz + reach) / cell); j++)
      for (let i = Math.floor((ox - reach) / cell); i <= Math.ceil((ox + reach) / cell); i++) {
        const own = (k: number) => cellHash(i, j, k + 4096 * (n - 1));
        const id = own(0);
        if (id >= share) continue;
        const x = (i + 0.15 + 0.7 * own(1)) * cell - ox;
        const z = (j + 0.15 + 0.7 * own(2)) * cell - oz;
        const size = own(3);
        // Forming, it grows from a wisp; going, it dwindles to one.
        const grown = grownOf(id, share);
        const rank = 1 - id / share;
        const width = (0.45 + 0.4 * size) * cell * 0.85 * buildOf(own(6), n);
        // The first to form the tallest; a small one low too (a cloud grows as deep as it is wide, about).
        const whole = Math.min(cv.top * (0.5 + 0.5 * rank * rank), cv.cap - cv.base) * (0.55 + 0.45 * size);
        const anvil = cv.anvil * Math.min(1, Math.max(0, (cv.top * (0.5 + 0.5 * rank * rank)) / (cv.cap - cv.base) - 0.85) / 0.15);
        const full = 0.3 + 0.7 * ease(grown);
        add({ x, z, width: width * full, whole: whole * full, reach, own: (k) => (k === 0 ? own(4) : own(k + 40)), shows: ease(grown / 0.5), anvil: anvil * ease(grown), rains: own(5) < 0.6, piles: n >= 2 });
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
            piles: true,
          });
          from += 0.35 * wide;
        }
      }
  }
  list.sort((a, b) => a.d - b.d);
  const kept = list.slice(0, max).reverse();
  const out = new Float32Array(kept.length * HEAP_FLOATS);
  kept.forEach((s, n) => out.set(s.v, n * HEAP_FLOATS));
  return out;
}
