// How Play in 3D's trees stand beside one another (docs/seeded-trees-plan/07-how-they-stand.md, 09; tried first in the tree maker, trees/stands.ts), in two copies, here and in GLSL: A CHANGE TO ONE
// IS A CHANGE TO THE OTHER (treePlaces.ts treesIn, treePlacesGlsl.ts; glWoods.ts compareTrees measures the two against each other). A cell may grow one tree, as ever, every draw from its own
// numbers; what is new:
// - STANDS some 45 m across, each opened at its own time: a thicket, a grown wood, an old one. Its trees' ages go by it, and which kinds do best there.
// - KIN: in squares of 22 m, most with a mother tree: her kind, and more trees, for some metres round her.
// - ROOM by the wider of two crowns, from pair to pair another: no rows; never one crown mostly in another's. The biggest first.
// - A LOWER STOREY in the cells where the roof has none, for want of a chance or of room: under its crowns the young of the kinds that bear shade, in its gaps of those that come first; by no trunk.
// The tree maker's patch of forest (trees/stands.ts) stands its trees by the same functions, on flat ground.
// Pure.
import { ANCIENT, CROWN_AT, DEAD, DIED, GROWN, HALF, isDead, OLD, RELIC, YOUNG } from '../trees/ageing.ts';
import type { Cover } from './cover.ts';

/** A land's way: how wide its stands are, in cells; of a hundred, how many are thickets and how many old; squares with a mother in one; how far her kin reach, m; how much of the roof, and of the
 * lower storey, is thickened so; of one, how many trees are of their stand's kind, how many their mother's; how many more of its cells than its cover has woods grow one; of one cell, how many
 * grow one under a crown, in a gap. */
export type Way = { stand: number; thickets: number; old: number; mothers: number; kin: readonly [number, number]; near: number; nearUnder: number; kinds: readonly [number, number]; more: number; under: number; gaps: number };
/** A closed wood's; a land's whose trees stand apart. */
export const WAYS: readonly [Way, Way] = [
  { stand: 8, thickets: 0.14, old: 0.36, mothers: 0.7, kin: [5, 12], near: 0.65, nearUnder: 0.9, kinds: [0.32, 0.3], more: 1.4, under: 3, gaps: 0.5 },
  { stand: 12, thickets: 0.1, old: 0.4, mothers: 0.55, kin: [5, 10], near: 0.8, nearUnder: 0.95, kinds: [0.15, 0.4], more: 1.8, under: 1.2, gaps: 0.08 },
];
/** The covers whose trees stand apart. */
export const APART_ON: readonly Cover[] = ['savanna', 'mediterranean', 'heath and moor', 'desert', 'tussock moor', 'beach', 'bog', 'marsh', 'green ribbon', 'fresh lava', 'old lava'];
/** A mothers' square's side, cells. */
export const SQUARE = 4;
/** A cell's side, m, as these see it (treePlaces.ts CELL; a little less towards a face's corners). */
export const SIDE = 5.6;
/** In a jungle, of one, how many trees are of their stand's kind, how many their mother's: its kinds are many, and stand mixed. */
export const KINDS_IN_JUNGLE = [0.08, 0.12] as const;
/** A thicket has so many more of its roof's trees. */
const THICK = 1.4;
/** Of the lower storey, so many half-grown; so many their mother's kind. */
const LOW = { half: 0.35, hers: 0.5 } as const;
/** How near two of one storey bear one another, at least and at most, in widths of the wider's crown; how near any trunk the lower storey grows, m; how far over its border a stand's trees are found. */
export const ROOM = { least: 0.4, most: 0.56, trunk: 1.6, stray: 9 } as const;
/** Of one tree of a thicket, a grown wood, an old one: the young, the half-grown, the grown; the rest old. How many more are ancient, or dead, there than on the whole. */
export const AT_STAGE = [[0.42, 0.5, 0.08], [0.06, 0.22, 0.66], [0.04, 0.12, 0.38]] as const;
export const ELDERS = { ancient: [0, 0.3, 2.4], dead: [0.6, 0.9, 2.5] } as const;
/** How many dead ones in one, of those broken or fallen, bear a young tree (the owner, 2026-12-16: "maybe a new baby tree can grow out of a dead one"): a wood's, a land's whose trees stand apart. */
export const NURSE = [0.4, 0.12] as const;
/** How many cells round its own a roof's tree looks for those that came before it, and a lower one for the crowns over it: what is drawn round a block so. */
export const ROOF_ROUND = 5, UNDER_ROUND = 3, LOW_ROUND = 2;
export const BORDER = ROOF_ROUND + UNDER_ROUND;
/** Which draws of a cell's number: a square's mother, a stand's site (of the cell at its corner); its own aside, its fate, the lower storey's chance. */
export const DRAWS = { mother: 11, site: 12, aside: 9, fate: 5, under: 6 } as const;
/** In the last of a cell's numbers (treePlaces.ts RAW), over its 1: of the lower storey; whether it grows under a crown; whether in a gap (of one of the roof's: what grows there if it finds no
 * room, its kind and its size over the third number's first 20 bits, 5 and 7 of them). */
export const LOWER = { is: 2, covered: 4, open: 8, kind: 20, size: 25 } as const;

export const byteOf = (h: number, at: number) => ((h >>> at) & 255) / 256;
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
/** What a mother's kin come to on the whole, so that they move the trees about and make no more of them. */
export const usualKin = ({ mothers, kin: [a, b] }: Way) => (mothers * Math.PI * (a * a + a * b + b * b)) / 9 / (SQUARE * SIDE) ** 2;

type Hash = (i: number, j: number, draw: number) => number;
/** How long since its stand was opened at a place of a face's cells: 0 a thicket, 1 grown, 2 old; `aside` its own number, some metres off either way. */
export function stageAt(w: Way, x: number, y: number, aside: number, hash: Hash): 0 | 1 | 2 {
  const far = ROOM.stray / SIDE, px = x + far * (byteOf(aside, 0) + byteOf(aside, 8) - 1), py = y + far * (byteOf(aside, 16) + byteOf(aside, 24) - 1);
  const [a, b] = [Math.floor(px / w.stand), Math.floor(py / w.stand)];
  let [near, site] = [Infinity, 0];
  for (let dj = -1; dj <= 1; dj++)
    for (let di = -1; di <= 1; di++) {
      const h = hash((a + di) * w.stand, (b + dj) * w.stand, DRAWS.site), d = Math.hypot((a + di + byteOf(h, 0)) * w.stand - px, (b + dj + byteOf(h, 8)) * w.stand - py);
      if (d < near) [near, site] = [d, h];
    }
  const t = byteOf(site, 16);
  return t < w.thickets ? 0 : t < 1 - w.old ? 1 : 2;
}
/** The mothers near a place: how much thicker her kin make it stand there (1 on the whole); the number her kind is drawn by, -1 where none is near. */
export function kinAt(w: Way, x: number, y: number, hash: Hash): { thick: number; who: number } {
  const [a, b] = [Math.floor(x / SQUARE), Math.floor(y / SQUARE)];
  let [thick, most, who] = [0, 0, -1];
  for (let dj = -1; dj <= 1; dj++)
    for (let di = -1; di <= 1; di++) {
      const h = hash((a + di) * SQUARE, (b + dj) * SQUARE, DRAWS.mother);
      if (byteOf(h, 0) >= w.mothers) continue;
      const r = lerp(w.kin[0], w.kin[1], byteOf(h, 8)) / SIDE, dx = (a + di + 0.25 + 0.5 * byteOf(h, 16)) * SQUARE - x, dy = (b + dj + 0.25 + 0.5 * byteOf(h, 24)) * SQUARE - y;
      const k = Math.max(0, 1 - (dx * dx + dy * dy) / (r * r)) ** 2;
      thick += k;
      // (Her kind by what is left of her number: its lower bits turned round.)
      if (k > most) [most, who] = [k, ((h ^ (h >>> 13)) & 1023) / 1024];
    }
  return { thick: thick / usualKin(w), who };
}
/** A tree's age in the roof: by its stand's, its own number, how near an edge; what has died or stood for an age there, by its own fate. */
export function ageAt(stage: 0 | 1 | 2, t: number, edge: number, fate: number, ancient: number, dead: number): number {
  const [y, h, g] = AT_STAGE[stage], e = stage ? 0.3 * edge : 0, oldest = ancient * ELDERS.ancient[stage];
  if (fate < oldest * DIED) return RELIC;
  if (fate < oldest) return ANCIENT;
  if (fate < oldest + dead * ELDERS.dead[stage]) return DEAD;
  return t < y + e ? YOUNG : t < y + h + e ? HALF : t < y + h + g + 0.5 * e ? GROWN : OLD;
}
/** Its place in the order they come in, the biggest first; `chance` its own, 0 to 1. */
const RANKS = [0.6, 0.4, 0.2, 0.1, 0, 0.2, 0] as const;
export const orderOf = (age: number, giant: boolean, chance: number) => (giant && age < ANCIENT ? 0.06 : RANKS[age]!) + 0.4 * chance;
/** How near two trees bear one another, m, by their own two numbers. */
export const roomOf = (a: number, b: number, reachA: number, reachB: number) => 2 * Math.max(reachA, reachB) * lerp(ROOM.least, ROOM.most, (((a ^ b) >>> 9) & 255) / 256);

/**
 * What a cell grows, by its number (`h`) and its place: the land's way, its stand's stage, the mothers near; how many of its cells its cover grows one in (`kept`) and whether its wood stands there
 * at all (`wood`, its chance); `groves`, the number its stand's kind is drawn by; `low`, whether it has a lower storey; `kindBy`, a kind by one number, each as often as its land has it; `waysOf`, a
 * kind's (trees/species.ts Ways: the shade it bears, whether it comes first, how much of it stands in the roof). The roof's kind (-1, none), the lower storey's, and where that may grow (LOWER; 0: none).
 */
export type Grows = {
  way: Way; stage: 0 | 1 | 2; kin: { thick: number; who: number }; kept: number; wood: number; groves: number; jungle: boolean; low: boolean;
  kindBy: (u: number) => number; waysOf: (kind: number) => readonly [number, number, number];
};
export function chosen(h: number, g: Grows, drawOf: (h: number, n: number) => number): { roof: number; low: number; lower: number } {
  const { way: w, stage, kin } = g, [h2, h3, h6, aside] = [drawOf(h, 2), drawOf(h, 3), drawOf(h, DRAWS.under), drawOf(h, DRAWS.aside)];
  const own = byteOf(h3, 0), second = byteOf(h6, 24);
  // One of the roof's, if it has the chance and its kind stands in it: of two that could be, in a thicket the one that comes first, in an old wood the one that bears shade.
  let roof = -1;
  if ((h2 & 65535) / 65536 < g.wood && (h2 >>> 16) / 65536 < g.kept * w.more * (1 - w.near + w.near * kin.thick) * (stage === 0 ? THICK : 1)) {
    const [a, b] = g.jungle ? KINDS_IN_JUNGLE : w.kinds;
    let most = -1;
    [own < a ? g.groves : own < a + b && kin.who >= 0 ? kin.who : byteOf(h3, 8), second].map(g.kindBy).forEach((k, n) => {
      const [shade, first, roofs] = g.waysOf(k), worth = byteOf(aside, 4) >= roofs ? -1 : stage === 0 ? first : stage === 2 ? shade : 1 - n;
      if (worth > most) [most, roof] = [worth, k];
    });
  }
  // One of the lower storey's: under a crown or in a gap, its own chance for each.
  const chance = (h6 & 65535) / 65536, thick = (1 - w.nearUnder + w.nearUnder * kin.thick) * g.kept * g.wood;
  if (!g.low || chance >= Math.max(w.under, w.gaps) * thick) return { roof, low: -1, lower: 0 };
  const [a, b] = [own < LOW.hers && kin.who >= 0 ? kin.who : byteOf(h3, 8), second].map(g.kindBy) as [number, number], by = w === WAYS[1] ? 1 : 0;
  const low = g.waysOf(b)[by] > g.waysOf(a)[by] ? b : a;
  const lower = (chance < w.under * (0.3 + 0.7 * g.waysOf(low)[0]) * thick ? LOWER.covered : 0) | (chance < w.gaps * thick ? LOWER.open : 0);
  return { roof, low, lower };
}
/** A lower one's age, and how big, of that age's. */
export const lowAge = (h2: number) => (byteOf(h2, 16) < LOW.half ? HALF : YOUNG);
export const lowSize = (h2: number, age: number) => (age === HALF ? 0.62 + 0.2 * byteOf(h2, 24) : 0.7 + 0.4 * byteOf(h2, 24));

/** A tree as the passes after see it: its cell's number, its place in their order, its age, how far its crown reaches, m; `lower`, of the lower storey's, where it may grow; what grows in its cell if
 * it finds no room in the roof. */
export type Would<T> = { hash: number; order: number; age: number; reach: number; lower: number; else: T | null };
/**
 * Which stand of what would grow in a lattice `W` cells wide (`grown`, a cell's, by its place in it; `off`, how far apart two are, m): of the roof's those none bigger crowds, then by those the
 * lower storey's, where no trunk crowds them: under a crown, or in a gap. A place's tree if it stands; asked for BORDER cells within its edges.
 */
export function storeys<T extends Would<T>>(W: number, grown: (k: number) => T | null, off: (a: T, b: T) => number): (k: number) => T | null {
  const round = (k: number, far: number, f: (g: T) => boolean, of: (k: number) => T | null) => {
    for (let y = -far; y <= far; y++)
      for (let x = -far; x <= far; x++) {
        const g = x || y ? of(k + y * W + x) : null;
        if (g && f(g)) return true;
      }
    return false;
  };
  const crowds = (c: T, g: T) => g.order < c.order && off(c, g) < roomOf(c.hash, g.hash, c.reach, g.reach);
  // (Once the roof stands: its tree, or what grows there in its place.)
  const was = new Map<number, T | null>();
  const roofed = (k: number): T | null => {
    let r = was.get(k);
    if (r === undefined) {
      const c = grown(k);
      was.set(k, (r = c && !c.lower && round(k, ROOF_ROUND, (g) => !g.lower && crowds(c, g), grown) ? c.else : c));
    }
    return r;
  };
  return (k) => {
    const c = roofed(k);
    if (!c?.lower) return c;
    let [covered, crowded] = [false, false];
    round(k, UNDER_ROUND, (g) => {
      if (g.lower) return false;
      const d = off(c, g);
      if (d < Math.max(ROOM.trunk, g.age === YOUNG || g.age === HALF ? 1.1 * g.reach : 0)) crowded = true;
      if (d < g.reach && !isDead(g.age)) covered = true;
      return crowded;
    }, roofed);
    return !crowded && c.lower & (covered ? LOWER.covered : LOWER.open) && !round(k, LOW_ROUND, (g) => !!g.lower && crowds(c, g), roofed) ? c : null;
  };
}

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
const two = (k: keyof Way) => `(apart ? ${f(WAYS[1][k] as number)} : ${f(WAYS[0][k] as number)})`;
/** GLSL: the same (after cellHash, drawOf: treePlacesGlsl.ts CELL_GLSL). `apart`: the second of WAYS. */
export const CROWN_AT_GLSL = `const float CROWN_AT[7] = float[7](${CROWN_AT.map(f).join(', ')});`;
/** GLSL: a lower one's age, and how big, by its cell's third draw (after byteOf). */
const LOW_GLSL = `
uint lowAge(uint h2) { return float((h2 >> 16) & 255u) / 256.0 < ${f(LOW.half)} ? ${HALF}u : ${YOUNG}u; }
float lowSize(uint h2, uint age) { float s = float(h2 >> 24) / 256.0; return age == ${HALF}u ? 0.62 + 0.2 * s : 0.7 + 0.4 * s; }`;
export const STANDS_GLSL = `${LOW_GLSL}
float byteOf(uint h, int at) { return float((h >> at) & 255u) / 256.0; }
// (A place by its cell and where in it: a cell's number is in the millions, where a float tells no more than an eighth of one. Worked out from the corner it is counted from.)
int stageAt(bool apart, ivec2 cell, vec2 in_, uint aside) {
  int S = apart ? ${WAYS[1].stand} : ${WAYS[0].stand};
  ivec2 from = cell / S;
  vec2 p = vec2(cell - from * S) + in_ + ${f(ROOM.stray / SIDE)} * (vec2(byteOf(aside, 0) + byteOf(aside, 8), byteOf(aside, 16) + byteOf(aside, 24)) - 1.0);
  ivec2 c = ivec2(floor(p / float(S)));
  float near = 1e9;
  uint site = 0u;
  for (int k = 0; k < 9 + u_zero; k++) {
    ivec2 d = c + ivec2(k % 3 - 1, k / 3 - 1);
    uint h = drawOf(cellHash((from + d) * S), ${DRAWS.site}u);
    float l = length((vec2(d) + vec2(byteOf(h, 0), byteOf(h, 8))) * float(S) - p);
    if (l < near) { near = l; site = h; }
  }
  float t = byteOf(site, 16);
  return t < ${two('thickets')} ? 0 : t < 1.0 - ${two('old')} ? 1 : 2;
}
// How much thicker the mothers near make it stand there; the number her kind is drawn by (-1: none near).
vec2 kinAt(bool apart, ivec2 cell, vec2 in_) {
  ivec2 c = cell / ${SQUARE};
  vec2 at = vec2(cell - c * ${SQUARE}) + in_;
  float thick = 0.0, most = 0.0, who = -1.0;
  for (int k = 0; k < 9 + u_zero; k++) {
    ivec2 d = ivec2(k % 3 - 1, k / 3 - 1);
    uint h = drawOf(cellHash((c + d) * ${SQUARE}), ${DRAWS.mother}u);
    if (byteOf(h, 0) >= ${two('mothers')}) continue;
    float r = mix(${f(WAYS[0].kin[0])}, apart ? ${f(WAYS[1].kin[1])} : ${f(WAYS[0].kin[1])}, byteOf(h, 8)) / ${f(SIDE)};
    vec2 to = (vec2(d) + 0.25 + 0.5 * vec2(byteOf(h, 16), byteOf(h, 24))) * ${f(SQUARE)} - at;
    float k_ = max(0.0, 1.0 - dot(to, to) / (r * r));
    k_ *= k_;
    thick += k_;
    if (k_ > most) { most = k_; who = float((h ^ (h >> 13)) & 1023u) / 1024.0; }
  }
  return vec2(thick / (apart ? ${f(usualKin(WAYS[1]))} : ${f(usualKin(WAYS[0]))}), who);
}
uint ageAt(int stage, float t, float edge, float fate, float ancient, float dead) {
  vec3 s = stage == 0 ? vec3(${AT_STAGE[0].map(f).join(', ')}) : stage == 1 ? vec3(${AT_STAGE[1].map(f).join(', ')}) : vec3(${AT_STAGE[2].map(f).join(', ')});
  float e = stage > 0 ? 0.3 * edge : 0.0, oldest = ancient * (stage == 0 ? ${f(ELDERS.ancient[0])} : stage == 1 ? ${f(ELDERS.ancient[1])} : ${f(ELDERS.ancient[2])});
  if (fate < oldest * ${f(DIED)}) return ${RELIC}u;
  if (fate < oldest) return ${ANCIENT}u;
  if (fate < oldest + dead * (stage == 0 ? ${f(ELDERS.dead[0])} : stage == 1 ? ${f(ELDERS.dead[1])} : ${f(ELDERS.dead[2])})) return ${DEAD}u;
  return t < s.x + e ? ${YOUNG}u : t < s.x + s.y + e ? ${HALF}u : t < s.x + s.y + s.z + 0.5 * e ? ${GROWN}u : ${OLD}u;
}`;
export const ORDER_GLSL = `${LOW_GLSL}
const float RANKS[7] = float[7](${RANKS.map(f).join(', ')});
float orderOf(int age, bool giant, float chance) { return (giant && age < ${ANCIENT} ? 0.06 : RANKS[age]) + 0.4 * chance; }
float roomOf(uint a, uint b, float ra, float rb) { return 2.0 * max(ra, rb) * mix(${f(ROOM.least)}, ${f(ROOM.most)}, float(((a ^ b) >> 9) & 255u) / 256.0); }`;
