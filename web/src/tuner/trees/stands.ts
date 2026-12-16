// How trees stand, the new rule (docs/seeded-trees-plan/07-how-they-stand.md, phase 3b; the owner, 2026-12-16: "We'll need to rethink how the trees are distributed"), tried in the
// tree maker's patch before the game's two copies (camera/treePlaces.ts, treePlacesGlsl.ts) are written again. What it keeps of today's: a lattice of cells, at most one
// tree to each, every draw from the cell's own numbers, nothing looked at further than some cells: one place a tree, whoever looks, worked out by the graphics card.
// What is new:
// - STANDS: the wood is of patches some `stand` m across, each its own: its main species, its second, and how long since it was opened: a thicket, a grown wood, an old one.
// - KIN: in a lattice of 20 m squares, some hold a mother tree: her kind stands thicker for some metres round her (a wood's one-species patches are 8 to 14 m across, hardly ever
//   over 30: Busing), in a savanna most trees do, in clumps 4 to 10 m wide. A density alone: a cell needs only know the mothers near it.
// - SOFT ROOM: how near two trees bear one another differs from pair to pair, so that they do not settle into rows; but never one's crown mostly inside the other's: leaves no one
//   sees, drawn twice (the owner, 2026-12-16: "they load one onto another fully"). Several trunks from one foot are one tree, grown so (growth.ts `stems`), never several trees on a spot.
// - A LOWER STOREY: a lattice of its own, laid once the roof stands: under a crown the young of kinds that bear shade, in a gap of those that come first, near their mothers.
// - ON DEAD WOOD: a stump or a fallen trunk bears a young tree now and then (the owner, the same day: "maybe a new baby tree can grow out of a dead one").
// - Each species its own way to stand (species.ts `ways`): shade it bears, whether it comes first on open ground.
// Pure.
import { COVERS, standOf, WOODED } from '../camera/cover.ts';
import { formsOf, has } from '../camera/forms.ts';
import { edgeBy, woodBy } from '../camera/land.ts';
import { lookAt } from '../camera/look.ts';
import { BURNS, burnOf, cellHash, drawOf, JUNGLE_BY, MOUNDS, moundNear, placeIn, sizeOf, standing } from '../camera/treePlaces.ts';
import { ANCIENT, CROWN_AT, DEAD, DIED, GROWN, HALF, isDead, OLD, RELIC, YOUNG } from './ageing.ts';
import { ACROSS, CELL, CROWN_OF, spotOf, VAST, type PatchAsk, type Stands } from './patch.ts';

type V3 = [number, number, number];
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
/** A number of a hash, 0 to 1, from its bit `at` on. */
const part = (h: number, at: number) => ((h >>> at) & 255) / 256;
/** Each lattice's own numbers: the roof's trees, the stands, the mothers, the lower storey. */
const ROOF = 0, STANDS = 1, MOTHERS = 3, LOWER = 4;
/** A mothers' square's side, in cells. */
const Q = 4;

/** How far over its border a stand's trees are found among the next one's, m, and a burn's; of a hundred trees a fire passed over, how many still stand, old (the owner, 2026-12-16, of a
 * burn's border drawn as with a ruler: a fire's edge is ragged, with trees left alive in it). */
const STRAY = { stand: 9, fire: 26, spared: 0.05 } as const;

/** Of a hundred trees of a thicket, a grown wood, an old one: the young, the half-grown, the grown; the rest old. */
const AT_STAGE = [[0.42, 0.5, 0.08], [0.06, 0.22, 0.66], [0.04, 0.12, 0.38]] as const;

export type StandRule = {
  /** A stand's width, m; how many of a hundred are thickets, how many old. */
  stand: number;
  thickets: number;
  old: number;
  /** How many squares in one hold a mother; how far her kin reach, m, at least and at most; how much of the roof's trees, and of those under it, are thickened so (0 none, 1 all). */
  mothers: number;
  kin: readonly [number, number];
  near: number;
  nearUnder: number;
  /** Of one: how many trees take their stand's main species, its second, their mother's; the rest any. */
  kinds: readonly [number, number, number];
  /** How many more of its cells than today's grow a tree: some go for want of room. */
  more: number;
  /** How near two of one storey bear one another, at least and at most, in widths of the wider's crown (under 0.4 most of a crown would stand in its neighbour's). */
  room: readonly [number, number];
  /** Of a hundred cells under a crown, how many grow a tree of a kind that bears shade wholly; of those open to the sky, how many one that comes first; how near any trunk, m. */
  under: number;
  gaps: number;
  trunks: number;
  /** How many dead ones in one bear a young tree. */
  nurse: number;
};
export const WOOD_RULE: StandRule = { stand: 45, thickets: 0.14, old: 0.36, mothers: 0.7, kin: [5, 12], near: 0.65, nearUnder: 0.95, kinds: [0.2, 0.12, 0.3], more: 1.4, room: [0.4, 0.56], under: 1.4, gaps: 0.3, trunks: 1.6, nurse: 0.4 };
export const SAVANNA_RULE: StandRule = { stand: 70, thickets: 0.1, old: 0.4, mothers: 0.55, kin: [5, 10], near: 0.9, nearUnder: 0.95, kinds: [0.1, 0.05, 0.4], more: 1.8, room: [0.4, 0.58], under: 0.6, gaps: 0.06, trunks: 1.4, nurse: 0.12 };

export function standsOf(ask: PatchAsk, rule: StandRule = ask.cover === 'savanna' ? SAVANNA_RULE : WOOD_RULE): Stands[] {
  const { cover, share, spot, world, cast, giants, ancient, dead } = ask;
  const m = standOf(COVERS.map((c) => (c === cover ? 1 : 0)), 0, 0, 0);
  const thorns = has(formsOf(world).bits, 'thickets'), open = cover === 'savanna', mixed = cover === 'jungle';
  const mains = giants ? cast.slice(0, -1) : cast;
  const [I, J] = spotOf(spot);
  const widest = Math.max(...cast.map((c) => c.reach)) * 1.2 * CROWN_OF, round = Math.ceil((rule.room[1] * 2 * (ancient ? VAST : CROWN_AT[OLD]) * widest) / CELL) + 1;
  /** Where a place of the lattice is, m from the patch's middle. */
  const at = (a: number, u: number) => (a + u - ACROSS / 2) * CELL;

  /** One of the species, by `u`, each as often as its share times `w`. */
  const draw = (u: number, w: (k: number) => number, but = -1) => {
    const odds = mains.map((c, k) => (k === but ? 0 : c.share * w(k))), sum = odds.reduce((a, b) => a + b, 0) || 1;
    let left = u * sum;
    for (let k = 0; k < odds.length; k++) if ((left -= odds[k]!) < 0) return k;
    return 0;
  };
  const any = () => 1, roofs = (k: number) => mains[k]!.roof, first = (k: number) => 0.2 + 1.6 * mains[k]!.first;

  // A stand: the nearest of the sites of a wide lattice, its border wandering with the groves' noise; what it is.
  const S = Math.max(2, Math.round(rule.stand / CELL));
  type Stand = { main: number; second: number; stage: 0 | 1 | 2 };
  const known = new Map<number, Stand>();
  const standAt = (x: number, z: number): Stand => {
    const wx = x / CELL + 5.2 * (lookAt([x, 0, z], 'close2') - 0.5), wz = z / CELL + 5.2 * (lookAt([x + 400, 0, z], 'close2') - 0.5);
    const [a, b] = [Math.floor(wx / S), Math.floor(wz / S)];
    let [site, far] = [0, Infinity];
    for (let dj = -1; dj <= 1; dj++)
      for (let di = -1; di <= 1; di++) {
        const h = cellHash(STANDS, a + di, b + dj), d = Math.hypot((a + di + part(h, 0)) * S - wx, (b + dj + part(h, 8)) * S - wz);
        if (d < far) [site, far] = [h, d];
      }
    const was = known.get(site);
    if (was) return was;
    const h = drawOf(site, 1), t = part(h, 0), stage = t < rule.thickets ? 0 : t < 1 - rule.old ? 1 : 2;
    // (Those that come first rule a young stand, those that bear shade an old one.)
    const suits = stage === 0 ? (k: number) => first(k) * mains[k]!.roof : stage === 2 ? (k: number) => (0.3 + 1.4 * mains[k]!.shade) * mains[k]!.roof : roofs;
    const main = draw(part(h, 8), suits), now: Stand = { main, second: draw(part(h, 16), suits, main), stage };
    known.set(site, now);
    return now;
  };

  // Its mothers: at most one to a square, in its middle half, her kin within less than a square of her: the squares round a place hold all that count.
  const kinAt = (x: number, z: number): { thick: number; who: number } => {
    const [cx, cz] = [x / CELL / Q, z / CELL / Q], [a, b] = [Math.floor(cx), Math.floor(cz)];
    let [thick, most, who] = [0, 0, -1];
    for (let dj = -1; dj <= 1; dj++)
      for (let di = -1; di <= 1; di++) {
        const h = cellHash(MOTHERS, a + di, b + dj);
        if (part(h, 0) >= rule.mothers) continue;
        const r = lerp(rule.kin[0], rule.kin[1], part(h, 8)), dx = (a + di + 0.25 + 0.5 * part(h, 16) - cx) * Q * CELL, dz = (b + dj + 0.25 + 0.5 * part(h, 24) - cz) * Q * CELL;
        const k = Math.max(0, 1 - (dx * dx + dz * dz) / r ** 2) ** 2;
        thick += k;
        if (k > most) [most, who] = [k, draw(part(drawOf(h, 1), 0), any)];
      }
    return { thick, who };
  };
  // (What the mothers' kernels come to on the whole, so that they move the trees about, and make no more of them.)
  const [k0, k1] = rule.kin, usual = (rule.mothers * Math.PI * (k0 ** 2 + k0 * k1 + k1 ** 2)) / 9 / (Q * CELL) ** 2;
  const thicker = (by: number, thick: number) => 1 - by + (by * thick) / usual;

  type Grown = Stands & { order: number; reach: number; h: number };
  /** Worked out once for each cell, the patch's and those round it. */
  const once = <T>(f: (a: number, b: number) => T) => {
    const was = new Map<number, T>();
    return (a: number, b: number): T => {
      const key = (b + 512) * 4096 + a + 512;
      let v = was.get(key);
      if (v === undefined) was.set(key, (v = f(a, b)));
      return v;
    };
  };
  const about = (far: number, a: number, b: number, f: (a: number, b: number, itself: boolean) => boolean) => {
    for (let dj = -far; dj <= far; dj++) for (let di = -far; di <= far; di++) if (f(a + di, b + dj, !di && !dj)) return;
  };
  /** How near two trees bear one another, m: their own pair's share of the wider's crown. */
  const roomOf = (a: Grown, b: Grown) => lerp(rule.room[0], rule.room[1], part(drawOf(Math.min(a.h, b.h), Math.max(a.h, b.h) & 1023), 8)) * 2 * Math.max(a.reach, b.reach);
  const between = (a: Stands, b: Stands) => Math.hypot(a.at[0] - b.at[0], a.at[1] - b.at[1]);

  // The roof: what each cell would grow...
  const wouldStand = once((a, b): Grown | null => {
    const [i, j] = [I + a, J + b], h = cellHash(ROOF, i, j), [h0, h2, h3] = [drawOf(h, 0), drawOf(h, 2), drawOf(h, 3)], [u, v] = placeIn(h0);
    const p: V3 = [(i + u) * CELL, 0, (j + v) * CELL];
    if (part(h2, 0) >= standing(woodBy(p, m))) return null;
    // (Read a little aside, each tree its own way, more often near than far: no line where two stands meet.)
    const h4 = drawOf(h, 9), aside = (far: number): V3 => [p[0] + far * (part(h4, 0) + part(h4, 8) - 1), 0, p[2] + far * (part(h4, 16) + part(h4, 24) - 1)];
    const by = aside(STRAY.stand), where = standAt(by[0], by[2]), kin = kinAt(p[0], p[2]);
    let keep = rule.more * share * WOODED[cover] * thicker(rule.near, kin.thick);
    if (open) {
      const near = moundNear(0, i, j, u, v);
      if (!thorns && near < MOUNDS.bare) return null;
      if (thorns && near < MOUNDS.thicket) keep *= MOUNDS.more;
    }
    const burnt = cover === 'taiga' ? burnOf(lookAt(aside(STRAY.fire), 'fire')) : -1, burn = burnt === 0 && part(drawOf(h, 10), 0) < STRAY.spared ? 2 : burnt, stage = burn >= 0 ? (burn as 0 | 1 | 2) : where.stage;
    if (part(h2, 16) >= keep * (stage === 0 ? 1.4 : 1)) return null;
    const giant = giants && part(h3, 24) < JUNGLE_BY.giants, x = part(h3, 0), [s0, s1, s2] = mixed ? [0.04, 0.04, 0.12] : rule.kinds;
    const who = giant ? cast.length - 1 : x < s0 ? where.main : x < s0 + s1 ? where.second : x < s0 + s1 + s2 && kin.who >= 0 && part(h4, 4) < mains[kin.who]!.roof ? kin.who : draw(part(h3, 8), roofs);
    // Its age by its stand's: a thicket's young, a few grown over them; an old one's old, some ancient; what stands dead, where there was time to die; more young at an edge.
    const t = part(h0, 24), of = AT_STAGE[stage]!, e = stage === 0 ? 0 : 0.3 * edgeBy(p, m);
    const fate = (drawOf(h, 5) >>> 8) / 2 ** 24, oldest = ancient * (stage === 2 ? 2.4 : stage === 1 ? 0.3 : 0);
    const alive = t < of[0] + e ? YOUNG : t < of[0] + of[1] + e ? HALF : t < of[0] + of[1] + of[2] + 0.5 * e ? GROWN : OLD;
    const age = fate < oldest * DIED ? RELIC : fate < oldest ? ANCIENT : fate < oldest + dead * (stage === 2 ? 1.5 : 0.6) ? DEAD : alive;
    const vast = age === ANCIENT || age === RELIC;
    const size = (vast ? 0.9 + 0.25 * (sizeOf(h0) - 0.75) : sizeOf(h0)) * (burn >= 0 ? BURNS.size[burn as 0 | 1 | 2] : 1);
    // (The biggest come first.)
    const rank = vast ? 0 : age === OLD ? (giant ? 0.05 : 0.1) : age === GROWN ? (giant ? 0.06 : 0.2) : age === YOUNG ? 0.6 : 0.4;
    return { who, age, size, under: false, at: [at(a, u), at(b, v)], turn: (drawOf(h0, 1) & 1023) * (Math.PI / 512), order: rank + 0.4 * (drawOf(h, 1) / 2 ** 32), reach: cast[who]!.reach * CROWN_OF * size * CROWN_AT[age]!, h };
  });
  // ...and what stands of it: none too near one that comes before it.
  const roofAt = once((a, b): Grown | null => {
    const g = wouldStand(a, b);
    let stands = g;
    if (g)
      about(round, a, b, (x, y, itself) => {
        const o = itself ? null : wouldStand(x, y);
        if (o && o.order < g.order && between(o, g) < roomOf(o, g)) stands = null;
        return !stands;
      });
    return stands;
  });

  // The lower storey, once the roof stands: under a crown one that bears shade, the likelier the better it does; under the sky one that comes first; neither by a trunk, nor in a low crown.
  const wouldGrow = once((a, b): Grown | null => {
    const [i, j] = [I + a, J + b], h = cellHash(LOWER, i, j), [h0, h2, h3] = [drawOf(h, 0), drawOf(h, 2), drawOf(h, 3)], [u, v] = placeIn(h0);
    const p: V3 = [(i + u) * CELL, 0, (j + v) * CELL], kin = kinAt(p[0], p[2]), thick = thicker(rule.nearUnder, kin.thick) * share * WOODED[cover];
    const chance = part(h2, 0) + part(h2, 8) / 256;
    if (chance >= Math.max(rule.under, rule.gaps) * thick) return null;
    if (open && !thorns && moundNear(0, i, j, u, v) < MOUNDS.bare) return null;
    const by = [at(a, u), at(b, v)] as [number, number];
    let [covered, crowded] = [false, false];
    about(round, a, b, (x, y) => {
      const o = roofAt(x, y);
      if (!o) return false;
      const d = Math.hypot(o.at[0] - by[0], o.at[1] - by[1]), low = o.age === YOUNG || o.age === HALF;
      if (d < Math.max(rule.trunks, low ? 1.1 * o.reach : 0)) crowded = true;
      if (d < o.reach && !isDead(o.age)) covered = true;
      return crowded;
    });
    if (crowded) return null;
    // (Half of them their mother's kind, if it does there.)
    const suits = covered ? (k: number) => mains[k]!.shade : (k: number) => mains[k]!.first, hers = kin.who >= 0 && part(h3, 0) < 0.5 && part(h3, 8) < suits(kin.who);
    const who = hers ? kin.who : draw(part(h3, 16), (k) => suits(k) ** 2 + 0.02);
    if (chance >= (covered ? rule.under * (0.3 + 0.7 * mains[who]!.shade) : rule.gaps) * thick) return null;
    const age = part(h2, 16) < 0.35 ? HALF : YOUNG, size = (age === HALF ? 0.62 : 0.7) + 0.4 * part(h2, 24) * (age === HALF ? 0.5 : 1);
    return { who, age, size, under: true, at: by, turn: (drawOf(h0, 1) & 1023) * (Math.PI / 512), order: drawOf(h, 1), reach: mains[who]!.reach * CROWN_OF * size * CROWN_AT[age]!, h };
  });

  const out: Stands[] = [], put = ({ who, age, at: where, size, turn, under, reach }: Grown) => out.push({ who, age, at: where, size, turn, under, reach });
  const low = Math.ceil((rule.room[1] * 2 * CROWN_AT[HALF] * 0.82 * widest) / CELL) + 1;
  for (let b = 0; b < ACROSS; b++)
    for (let a = 0; a < ACROSS; a++) {
      const roof = roofAt(a, b), g = wouldGrow(a, b);
      if (roof) put(roof);
      // (On a dead one, sometimes, a young tree: seedlings take root on rotten wood, where it is damp most of all.)
      if (roof && isDead(roof.age) && part(drawOf(roof.h, 7), 0) < rule.nurse) {
        const n = drawOf(roof.h, 8), who = draw(part(n, 0), (k) => mains[k]!.shade ** 2 + 0.05), size = 0.32 + 0.22 * part(n, 8);
        out.push({ who, age: YOUNG, at: roof.at, size, turn: 6.28 * part(n, 16), under: true, on: true, reach: mains[who]!.reach * CROWN_OF * size * CROWN_AT[YOUNG] });
      }
      if (!g) continue;
      let stands = true;
      about(low, a, b, (x, y, itself) => {
        const o = itself ? null : wouldGrow(x, y);
        if (o && o.order < g.order && between(o, g) < roomOf(o, g)) stands = false;
        return !stands;
      });
      if (stands) put(g);
    }
  return out;
}
