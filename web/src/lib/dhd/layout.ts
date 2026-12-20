// The DHD of the show (the owner's request, 2026-12-07; docs/DHD_PLAN.md): its measures and where each key is. Places in
// metres from the middle of its dish, the dish's own way up (y out of it, x to the right, z towards who stands at it).
// The keys are in the prop's own order, each symbol turned as it is there. A symbol no other gate has (shared glyphs.ts
// `exclusive`: the planet's own point of origin) is anywhere among the others, by its gate's address (shared ring.ts `originKey`), its ring
// making room for it; Earth's has the place it has on the prop. Pure.
import { originKey, type Glyph } from '@stargate/shared';

type V3 = [number, number, number];

/**
 * The dial's two steps (a ring's inner and outer edge, the dial's height at each), the pleated collar round the dome, the dome:
 * radii and heights, m. Measured on the owner's photograph of the prop: its camera worked out from the dial's circles.
 */
export const HEAD = {
  outer: { r0: 0.283, r1: 0.41, y0: 0.056, y1: 0.04 },
  inner: { r0: 0.153, r1: 0.264, y0: 0.108, y1: 0.093 },
  collar: 0.152,
  dome: 0.115,
} as const;

/**
 * The dish is an oval, wider than it is deep, which the dial nearly fills from front to back: half its width, half its depth
 * in front and behind, m. `rim`: the middle of the thick rim round it, and behind it of the arms the rim goes on as, wider than the dish and reaching further back.
 */
export const OVAL = {
  dish: { across: 0.63, front: 0.48, back: 0.492 },
  rim: { across: 0.656, front: 0.508, back: 0.6 },
} as const;

/** A place on one of those ovals, `turn` radians clockwise from the front (a quarter turn is its side): x, z. */
export const onOval = (o: { across: number; front: number; back: number }, turn: number): [number, number] => {
  const c = Math.cos(turn);
  return [-Math.sin(turn) * o.across, c * (c > 0 ? o.front : o.back)];
};

/** Between two keys, m; how much a key stands out of the dial. */
export const GAP = 0.006;
export const KEY_HEIGHT = 0.009;
/** The dial's top comes up by this much at a ring's outer edge, m: a key stands out less there. */
export const DIAL_LIP = 0.004;
/** How far a key goes down as it is pressed, m: nearly a touch key (the owner's), and never under the dial's top, which hid part of it. */
export const KEY_PRESS = 0.0014;
/** Keys on a ring, the planet's own symbol apart. */
export const RING_KEYS = 19;
/** The most keys a DHD has. */
export const MAX_KEYS = 2 * RING_KEYS + 1;

/**
 * A key: the middle of it (`angle`, radians clockwise from the front as seen from above), half of what it takes of its ring, how far its
 * symbol is turned from the way the font draws it, degrees clockwise.
 */
export type DhdKey = { glyph: Glyph; ring: 'outer' | 'inner'; angle: number; half: number; turn: number; own: boolean };

/**
 * The prop's keys, clockwise from the front: each one's symbol, by its letter, and how it is turned there. Read off the production's own
 * drawing of the dial, which the owner found (2026-12-07), and checked on the photograph of the prop. It has no Aquila (M), but a
 * point of origin, which no constellation of ours is: Aquila has that place.
 */
const PROP: Record<'outer' | 'inner', readonly (readonly [string, number])[]> = {
  outer: [
    ['D', 270], ['T', 24], ['I', 348], ['E', 192], ['f', 264], ['M', 0], ['S', 324], ['V', 156], ['G', 121], ['l', 234],
    ['F', 348], ['c', 180], ['X', 190], ['h', 260], ['L', 270], ['k', 180], ['K', 78], ['U', 318], ['C', 165],
  ],
  inner: [
    ['Y', 342], ['j', 60], ['H', 264], ['a', 84], ['e', 252], ['O', 211], ['i', 61], ['d', 270], ['P', 4], ['b', 78],
    ['J', 174], ['g', 242], ['m', 198], ['Z', 108], ['W', 33], ['R', 252], ['N', 258], ['Q', 264], ['B', 153],
  ],
};
/** Whose place is the point of origin's on the prop: Earth's goes there, before it. */
const ORIGIN = 'M';

/** The keys of these symbols: the outer ring's, then the inner one's, clockwise from the front. */
export function dhdKeys(glyphs: readonly Glyph[]): DhdKey[] {
  const own = glyphs.find((g) => g.exclusive);
  const place = own && ((own.origin !== undefined && originKey({ address: own.origin, poo: own.id })) || { ring: 'outer', before: PROP.outer.findIndex(([letter]) => letter === ORIGIN) });
  return (['outer', 'inner'] as const).flatMap((ring) => {
    const keys = PROP[ring].flatMap(([letter, turn]) => glyphs.filter((g) => g.letter === letter).map((glyph) => ({ glyph, turn, own: false })));
    if (own && place?.ring === ring) keys.splice(place.before, 0, { glyph: own, turn: 0, own: true });
    const half = Math.PI / keys.length;
    return keys.map((k, i) => ({ ...k, ring, angle: (2 * i + 1) * half, half }));
  });
}

/** A place so far from the dial's middle, so far round from the front: x, z. */
export const around = (r: number, angle: number): [number, number] => [-Math.sin(angle) * r, Math.cos(angle) * r];

/** The dial's height at `r` on a ring, its keys aside. */
export function dialHeight(ring: 'outer' | 'inner', r: number): number {
  const { r0, r1, y0, y1 } = HEAD[ring];
  return y0 + ((y1 - y0) * (r - r0)) / (r1 - r0);
}

/** A key's outline on its top, `inset` m inside what it takes of its ring (half a gap: its own edge): its outer arc, then its inner one back. */
export function keyOutline(key: DhdKey, inset = 0, segments = 4, up = KEY_HEIGHT): V3[] {
  const { r0, r1 } = HEAD[key.ring];
  const arc = (r: number, from: number): V3[] =>
    Array.from({ length: segments + 1 }, (_, i) => {
      const [x, z] = around(r, key.angle + (key.half - inset / r) * from * (1 - (2 * i) / segments));
      return [x, dialHeight(key.ring, r) + up, z];
    });
  return [...arc(r1 - inset, -1), ...arc(r0 + inset, 1)];
}

/** The dome's outline, its collar with it. */
export const domeOutline = (segments = 24): V3[] =>
  Array.from({ length: segments }, (_, i) => {
    const [x, z] = around(HEAD.collar, (i / segments) * 2 * Math.PI);
    return [x, HEAD.inner.y0 + 0.02, z];
  });
