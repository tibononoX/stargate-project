// What grass makes of its ground's colour once no tuft of it is drawn (docs/DETAIL_PLAN.md phase 3: the owner, 2026-12-15, "the grass not coloring the ground
// like trees does"): so much of its ground's own colour, so much of straw (its dead blades, its seed heads), by its kind and by how steeply one looks down on
// it. Each cover its grass, one table for the tufts (turf.ts) and for the ground past them. Pure.
import { COVERS, type Cover } from './cover.ts';
import type { Grass } from './grassCards.ts';

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));
/** Straw, as the tufts have it (grassCards.ts STRAW_TONE). */
export const STRAW = [0.6, 0.55, 0.38] as const;
/** How steeply each grass was looked down on (the sine). */
export const SLANTS = [0.19, 0.6, 1] as const;
type Seen = readonly [own: number, straw: number];
/**
 * Each grass at each slant (SLANTS): its tufts and the ground between them, as shares of its ground's colour and of straw. Measured on 2026-12-16 on one
 * meadow of world 3000 (38.2562 S, 98.4983 W), each grass grown there in turn, 270 to 370 m off (the cards that stand for it as far as it is drawn:
 * grassCards.ts CARDS), unlit (?show=albedo), three ways round; what they leave over is under 0.3 of 255.
 */
export const GRASS_SEEN: Record<Grass, readonly [Seen, Seen, Seen]> = {
  meadow: [[0.636, 0.384], [0.628, 0.391], [0.675, 0.355]],
  alpine: [[0.809, 0.184], [0.792, 0.207], [0.828, 0.187]],
  floor: [[1, 0], [1, 0], [1, 0]],
  woodland: [[0.515, 0.504], [0.511, 0.506], [0.56, 0.467]],
  steppe: [[0.842, 0.15], [0.832, 0.161], [0.844, 0.154]],
  savanna: [[0.463, 0.549], [0.459, 0.554], [0.503, 0.525]],
  tundra: [[0.888, 0.1], [0.877, 0.113], [0.898, 0.096]],
  wet: [[0.738, 0.266], [0.738, 0.265], [0.791, 0.217]],
  salt: [[0.67, 0.342], [0.66, 0.355], [0.718, 0.308]],
};

/**
 * Each cover's grass; any other's the meadow's. Where it has two, the first by `second`: a meadow's alpine turf where its summer is cool (`ALPINE`, °C), a
 * wood's floor's under its trees, the open woodland's in its glades.
 */
export const GRASS_OF: Partial<Record<Cover, Grass>> = {
  meadows: 'meadow',
  woods: 'woodland',
  'evergreen forest': 'woodland',
  steppe: 'steppe',
  mediterranean: 'steppe',
  'heath and moor': 'tundra',
  'temperate rainforest': 'floor',
  marsh: 'wet',
  'green ribbon': 'wet',
  'salt marsh': 'salt',
  'old lava': 'steppe',
  bog: 'tundra',
  savanna: 'savanna',
  tundra: 'tundra',
};
export const ELSE_GRASS: Grass = 'meadow';
export const SECOND: Partial<Record<Cover, { grass: Grass; where: 'cool' | 'wooded' }>> = { meadows: { grass: 'alpine', where: 'cool' }, woods: { grass: 'floor', where: 'wooded' }, 'evergreen forest': { grass: 'floor', where: 'wooded' } };
/** A meadow's grass is alpine under the first summer (°C), its own over the second. */
export const ALPINE = [8, 11] as const;
export const grassOf = (cover: Cover): Grass => GRASS_OF[cover] ?? ELSE_GRASS;

/** A grass seen so steeply (`up`, the sine): between its measures. */
export function seenAt(grass: Grass, up: number): [own: number, straw: number] {
  const [low, mid, top] = GRASS_SEEN[grass];
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  const [a, b] = [clamp((up - SLANTS[0]) / (SLANTS[1] - SLANTS[0])), clamp((up - SLANTS[1]) / (SLANTS[2] - SLANTS[1]))];
  return [0, 1].map((k) => low[k]! + (mid[k]! - low[k]!) * a + (top[k]! - mid[k]!) * b) as [number, number];
}
/**
 * A colour of open ground under the grass these covers grow (`shares`, COVERS' order; those without grass leave it as it is), seen so steeply; `wood`: how
 * much of it stands under its trees. */
export function grassed(own: readonly number[], shares: ArrayLike<number>, grassy: Record<Cover, number | boolean>, up: number, summer: number, wood = 0): [number, number, number] {
  let [a, b] = [1, 0];
  const add = (grass: Grass, w: number) => {
    const s = seenAt(grass, up);
    [a, b] = [a + w * (s[0] - 1), b + w * s[1]];
  };
  COVERS.forEach((c, i) => {
    const w = shares[i]!;
    if (!grassy[c] || !(w > 0)) return;
    const t = Math.min(1, Math.max(0, (summer - ALPINE[0]) / (ALPINE[1] - ALPINE[0])));
    const other = SECOND[c] ? (SECOND[c].where === 'cool' ? 1 - t * t * (3 - 2 * t) : wood) : 0;
    add(grassOf(c), w * (1 - other));
    if (other) add(SECOND[c]!.grass, w * other);
  });
  return [0, 1, 2].map((k) => own[k]! * a + STRAW[k]! * b) as [number, number, number];
}

/**
 * GLSL, the land's (glTrial.ts), after cover.ts COVER_GLSL (its shares cw): `grassed`, the same. `grassy`: cover.ts GRASSY. One sum of shares a grass: three
 * of its measures each, no lookup by number (Windows' compiler: docs/terrain/).
 */
export function grassSeenGlsl(grassy: Record<Cover, number | boolean>): string {
  const by = new Map<Grass, string[]>();
  const put = (g: Grass, w: string) => by.set(g, [...(by.get(g) ?? []), w]);
  COVERS.forEach((c, i) => {
    if (!grassy[c]) return;
    const by_ = SECOND[c] && (SECOND[c].where === 'cool' ? 'cool_' : 'wood');
    put(grassOf(c), by_ ? `(1.0 - ${by_}) * cw${i}_` : `cw${i}_`);
    if (by_) put(SECOND[c]!.grass, `${by_} * cw${i}_`);
  });
  const v = (s: Seen, less: Seen) => `vec2(${f(Number((s[0] - less[0]).toFixed(4)))}, ${f(Number((s[1] - less[1]).toFixed(4)))})`;
  return `
// What grass makes of the open ground's colour own there, its covers' shares being what they are, seen so steeply (up, the sine), so much of it under its trees (wood): grassSeen.ts.
vec3 grassed(vec3 own, float up, float summer, float wood) {
  float a = clamp((up - ${f(SLANTS[0])}) / ${f(Number((SLANTS[1] - SLANTS[0]).toFixed(4)))}, 0.0, 1.0);
  float b = clamp((up - ${f(SLANTS[1])}) / ${f(Number((SLANTS[2] - SLANTS[1]).toFixed(4)))}, 0.0, 1.0);
  float cool_ = 1.0 - smoothstep(${f(ALPINE[0])}, ${f(ALPINE[1])}, summer);
  vec2 s = vec2(1.0, 0.0);
${[...by]
  .filter(([g]) => GRASS_SEEN[g].some(([o, d]) => o !== 1 || d !== 0))
  .map(([g, w]) => `  s += (${w.join(' + ')}) * (${v(GRASS_SEEN[g][0], [1, 0])} + a * ${v(GRASS_SEEN[g][1], GRASS_SEEN[g][0])} + b * ${v(GRASS_SEEN[g][2], GRASS_SEEN[g][1])});`)
  .join('\n')}
  return own * s.x + vec3(${STRAW.map(f).join(', ')}) * s.y;
}`;
}
/** GLSL, a card's corner's (grassCards.ts cardVs): how its grass is seen (`names`' order), so steeply: `seenAt`, the same. */
export const GRASS_SEEN_BY = (names: readonly Grass[]) => `${SLANTS.map((_, k) => `const vec2 SEEN${k}_[${names.length}] = vec2[${names.length}](${names.map((g) => `vec2(${GRASS_SEEN[g][k as 0 | 1 | 2].map(f).join(', ')})`).join(', ')});`).join('\n')}
vec2 seenBy_(int type, float up) {
  vec2 a = mix(SEEN0_[type], SEEN1_[type], clamp((up - ${f(SLANTS[0])}) / ${f(Number((SLANTS[1] - SLANTS[0]).toFixed(4)))}, 0.0, 1.0));
  return mix(a, SEEN2_[type], clamp((up - ${f(SLANTS[1])}) / ${f(Number((SLANTS[2] - SLANTS[1]).toFixed(4)))}, 0.0, 1.0));
}`;
