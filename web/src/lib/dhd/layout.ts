// The DHD of the show (the owner's request, 2026-12-07; docs/DHD_PLAN.md): its measures and where each key is. Places in
// metres from the middle of its dish, the dish's own way up (y out of it, x to the right, z towards who stands at it).
// The keys follow the gate's order, clockwise from the front: the first nineteen on the outer ring, the others on the
// inner one, as on the real one. A symbol no other gate has (shared glyphs.ts `exclusive`: the planet's own point of
// origin) has a key of its own at the front of the outer ring, which makes room for it: Abydos's today, every planet's
// once each has its own (docs/BACKLOG.md). Pure.
import type { Glyph } from '@stargate/shared';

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
 * in front and behind, m. `rim`: the middle of the thick rim round it, and behind it of the arms the rim goes on as.
 */
export const OVAL = {
  dish: { across: 0.63, front: 0.48, back: 0.492 },
  rim: { across: 0.656, front: 0.508, back: 0.452 },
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

/** A key: the middle of it (`angle`, radians clockwise from the front as seen from above) and half of what it takes of its ring. */
export type DhdKey = { glyph: Glyph; ring: 'outer' | 'inner'; angle: number; half: number; own: boolean };

/** Where the keys of these symbols are, in the symbols' order. */
export function dhdKeys(glyphs: readonly Glyph[]): DhdKey[] {
  const own = glyphs.find((g) => g.exclusive) ?? null;
  const shared = glyphs.filter((g) => g !== own);
  const outer = Math.min(RING_KEYS, shared.length);
  return glyphs.map((glyph) => {
    // Its own symbol in front, the ring goes on from it; else it closes there.
    const step = (2 * Math.PI) / (outer + (own ? 1 : 0));
    if (glyph === own) return { glyph, ring: 'outer', angle: 0, half: step / 2, own: true };
    const i = shared.indexOf(glyph);
    if (i < outer) return { glyph, ring: 'outer', angle: (i + (own ? 1 : 0.5)) * step, half: step / 2, own: false };
    const inner = (2 * Math.PI) / (shared.length - outer);
    return { glyph, ring: 'inner', angle: (i - outer + 0.5) * inner, half: inner / 2, own: false };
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
