// How trees stand, the new rule (docs/seeded-trees-plan/07-how-they-stand.md, phase 3b; the owner, 2026-12-16: "We'll need to rethink how the trees are distributed"), tried in the
// tree maker's patch before the game's two copies (camera/treePlaces.ts, treePlacesGlsl.ts) are written again. What it keeps of today's: a lattice of cells, at most one
// tree to each, every draw from the cell's own numbers, nothing looked at further than some cells: one place a tree, whoever looks, worked out by the graphics card.
// What is new:
// - STANDS: the wood is of patches some `STAND` m across, each its own: its main species, its second, and how long since it was opened: a thicket of young ones, a grown wood, an old one.
// - CLUMPS: some corners of the lattice draw the trees of the cells that meet there close to them, of one kind: two to four trunks from one place.
// - A LOWER STOREY: of two too near one another the second no longer goes: if its kind bears shade it lives on under the first; else it is gone, or stands dead.
// - SOFT ROOM: how near two trees bear one another differs from pair to pair, so that they do not settle into rows.
// - Each species its own way to stand (species.ts `ways`): shade it bears, whether it comes first on open ground, how often it grows many from one foot.
// Pure.
import { COVERS, standOf, WOODED } from '../camera/cover.ts';
import { formsOf, has } from '../camera/forms.ts';
import { edgeBy, woodBy } from '../camera/land.ts';
import { lookAt } from '../camera/look.ts';
import { BURNS, burnOf, cellHash, drawOf, JUNGLE_BY, MOUNDS, moundNear, placeIn, sizeOf, standing } from '../camera/treePlaces.ts';
import { ANCIENT, CROWN_AT, DEAD, DIED, GROWN, HALF, OLD, RELIC, YOUNG } from './ageing.ts';
import { ACROSS, CELL, CROWN_OF, spotOf, VAST, type PatchAsk, type Stands } from './patch.ts';

type V3 = [number, number, number];
const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
/** A number of a hash, 0 to 1, from its bit `at` on. */
const part = (h: number, at: number) => ((h >>> at) & 255) / 256;

/** Of a hundred trees of a thicket, a grown wood, an old one: the young, the half-grown, the grown; the rest old. */
const AT_STAGE = [[0.42, 0.5, 0.08], [0.06, 0.22, 0.66], [0.04, 0.12, 0.38]] as const;

export type StandRule = {
  /** A stand's width, m; how many of a hundred are thickets, how many old. */
  stand: number;
  thickets: number;
  old: number;
  /** How many corners in one gather a clump; how near its trunks come to it (a share of the way). */
  clumps: number;
  pull: number;
  /** The nearest and the farthest two trees bear one another, in shares of their crowns' reach (today's: APART, always). */
  room: readonly [number, number];
  /** How many of those with no room live on under the others, if they bear shade wholly; how near any trunk, m. */
  under: number;
  trunks: number;
  /** How many open cells of a gap grow a young tree. */
  gaps: number;
};
export const WOOD_RULE: StandRule = { stand: 48, thickets: 0.16, old: 0.34, clumps: 0.12, pull: 0.72, room: [0.22, 0.62], under: 0.85, trunks: 1.4, gaps: 0.35 };
export const SAVANNA_RULE: StandRule = { stand: 70, thickets: 0.1, old: 0.4, clumps: 0.3, pull: 0.7, room: [0.2, 0.75], under: 0.4, trunks: 0.9, gaps: 0 };

export function standsOf(ask: PatchAsk, rule: StandRule = ask.cover === 'savanna' ? SAVANNA_RULE : WOOD_RULE): Stands[] {
  const { cover, share, spot, world, cast, giants, ancient, dead } = ask;
  const m = standOf(COVERS.map((c) => (c === cover ? 1 : 0)), 0, 0, 0);
  const thorns = has(formsOf(world).bits, 'thickets'), open = cover === 'savanna';
  const mains = giants ? cast.slice(0, -1) : cast;
  const [I, J] = spotOf(spot);
  const widest = Math.max(...cast.map((c) => c.reach)) * 1.2, round = Math.ceil((rule.room[1] * (1 + (ancient ? VAST : 1)) * widest) / CELL) + 1;

  // A stand: the nearest of the sites of a wide lattice, its border wandering with the groves' noise; what it is.
  const S = Math.max(2, Math.round(rule.stand / CELL));
  type Stand = { main: number; second: number; stage: 0 | 1 | 2 };
  /** One of the species, by `u`, each as often as its share times `w`. */
  const draw = (u: number, w: (k: number) => number, but = -1) => {
    const odds = mains.map((c, k) => (k === but ? 0 : c.share * w(k))), sum = odds.reduce((a, b) => a + b, 0) || 1;
    let left = u * sum;
    for (let k = 0; k < odds.length; k++) if ((left -= odds[k]!) < 0) return k;
    return 0;
  };
  const kept = new Map<string, Stand>();
  const standAt = (x: number, z: number): Stand => {
    const p: V3 = [x, 0, z], wx = x / CELL + 2.6 * (lookAt(p, 'close2') - 0.5) * 2, wz = z / CELL + 2.6 * (lookAt([x + 400, 0, z], 'close2') - 0.5) * 2;
    const [a, b] = [Math.floor(wx / S), Math.floor(wz / S)];
    let [best, far, site] = [0, Infinity, [0, 0] as [number, number]];
    for (let dj = -1; dj <= 1; dj++)
      for (let di = -1; di <= 1; di++) {
        const h = cellHash(1, a + di, b + dj), d = Math.hypot((a + di + part(h, 0)) * S - wx, (b + dj + part(h, 8)) * S - wz);
        if (d < far) [best, far, site] = [h, d, [a + di, b + dj]];
      }
    const key = site.join(), was = kept.get(key);
    if (was) return was;
    const h = drawOf(best, 1), t = part(h, 0), stage = t < rule.thickets ? 0 : t < 1 - rule.old ? 1 : 2;
    // (Those that come first rule a young stand, those that bear shade an old one.)
    const suits = (k: number) => (stage === 0 ? 0.25 + 1.5 * mains[k]!.first : stage === 2 ? 0.3 + 1.4 * mains[k]!.shade : 1);
    const main = draw(part(h, 8), suits), now: Stand = { main, second: draw(part(h, 16), suits, main), stage };
    kept.set(key, now);
    return now;
  };

  type Grown = Stands & { order: number; reach: number; clump: number; h: number };
  const cells = new Map<number, Grown | null>(), W = ACROSS + 2 * round;
  const grownAt = (a: number, b: number): Grown | null => {
    const key = b * W + a, was = cells.get(key);
    if (was !== undefined) return was;
    const [i, j] = [I + a, J + b], h = cellHash(0, i, j), [h0, h2, h3, h4] = [drawOf(h, 0), drawOf(h, 2), drawOf(h, 3), drawOf(h, 4)];
    let [u, v] = placeIn(h0);
    const tree = (): Grown | null => {
      // Its clump, if one of its cell's corners gathers: the one whose number is least; the corner's numbers are then its kind's and its fate's.
      let [least, corner, cu, cv] = [1, 0, 0, 0];
      for (let k = 0; k < 4; k++) {
        const [x, y] = [k & 1, k >> 1], c = cellHash(2, i + x, j + y), n = (c >>> 8) / 2 ** 24;
        if (n < least) [least, corner, cu, cv] = [n, c, x, y];
      }
      const where = standAt((i + 0.5) * CELL, (j + 0.5) * CELL), hc = drawOf(corner, 1);
      const pick = (n: number) => (part(n, 0) < (cover === 'jungle' ? 0.25 : 0.62) ? where.main : part(n, 0) < (cover === 'jungle' ? 0.4 : 0.82) ? where.second : draw(part(n, 8), () => 1));
      let who = pick(h3);
      const clumped = least < rule.clumps * (0.4 + 1.2 * mains[pick(hc)]!.many);
      if (clumped) {
        who = pick(hc);
        const pull = rule.pull * (0.85 + 0.3 * part(h4, 0));
        [u, v] = [lerp(u, cu, pull), lerp(v, cv, pull)];
      }
      const p: V3 = [(i + u) * CELL, 0, (j + v) * CELL];
      let stage: number = where.stage, gap = false;
      const wood = standing(woodBy(p, m));
      if (part(h2, 0) >= wood) {
        // (A gap: young ones of those that come first, here and there.)
        if (part(h4, 8) >= rule.gaps) return null;
        [stage, gap] = [0, true];
        if (!clumped) who = draw(part(h3, 16), (k) => 0.2 + 1.6 * mains[k]!.first);
      }
      let keep = share * WOODED[cover];
      if (open) {
        const near = moundNear(0, i, j, u, v);
        if (!thorns && near < MOUNDS.bare) return null;
        // (A clump stands or not as one: whole, or not at all.)
        keep *= (thorns && near < MOUNDS.thicket ? MOUNDS.more : 1) * (clumped ? 1.9 : 0.8);
      }
      if ((clumped ? part(hc, 16) : part(h2, 16)) >= keep * (stage === 0 ? 1.4 : 1)) return null;
      const burn = cover === 'taiga' ? burnOf(lookAt(p, 'fire')) : -1;
      if (burn >= 0) stage = burn;
      const giant = giants && !clumped && part(h3, 24) < JUNGLE_BY.giants;
      if (giant) who = cast.length - 1;
      const c = cast[who]!, edge = edgeBy(p, m), t = part(clumped ? drawOf(corner, 2) : h0, 24);
      // Its age by its stand's: a thicket's young, a few grown over them; an old one's old, some ancient; what stands dead, where there was time to die.
      const fate = c.olds ? (drawOf(h, 5) >>> 8) / 2 ** 24 : 1, oldest = stage === 2 ? 2.4 : stage === 1 ? 0.3 : 0;
      // (Of a hundred: how many young, then half-grown, then grown, the rest old; more young at an edge.)
      const of = AT_STAGE[stage]!, e = stage === 0 ? 0 : 0.3 * edge, usual = giant ? GROWN : t < of[0] + e ? YOUNG : t < of[0] + of[1] + e ? HALF : t < of[0] + of[1] + of[2] + 0.5 * e ? GROWN : OLD;
      const drawnAs = giant || clumped ? usual : fate < ancient * oldest * DIED ? RELIC : fate < ancient * oldest ? ANCIENT : fate < ancient * oldest + dead * (stage === 2 ? 1.5 : 0.6) ? DEAD : usual;
      // (Those rarer species without a half-grown model: a small grown one.)
      const age = drawnAs === HALF && !c.olds ? GROWN : drawnAs, small = drawnAs === HALF && !c.olds ? 0.7 : 1;
      const vast = age === ANCIENT || age === RELIC, size = small * (vast ? 0.9 + 0.25 * (sizeOf(h0) - 0.75) : sizeOf(h0) * (clumped ? 0.85 : 1)) * (burn >= 0 ? BURNS.size[burn as 0 | 1 | 2] : 1) * (gap ? 0.8 : 1);
      // (What each takes of room: the young a little, the ancient most; the biggest come first.)
      const reach = c.reach * CROWN_OF * size * CROWN_AT[age]!;
      const rank = vast ? 0 : giant ? 0.05 : age === OLD ? 0.1 : age === GROWN && small === 1 ? 0.2 : age === YOUNG ? 0.6 : 0.4;
      return { who, age, size, under: false, at: [(a - round + u - ACROSS / 2) * CELL, (b - round + v - ACROSS / 2) * CELL], turn: (drawOf(h0, 1) & 1023) * (Math.PI / 512), order: rank + 0.4 * (drawOf(h, 1) / 2 ** 32), reach, clump: clumped ? corner : 0, h };
    };
    const g = tree();
    cells.set(key, g);
    return g;
  };

  const out: Stands[] = [];
  for (let b = round; b < ACROSS + round; b++)
    for (let a = round; a < ACROSS + round; a++) {
      const g = grownAt(a, b);
      if (!g) continue;
      let [over, crowded] = [false, false];
      for (let dj = -round; !crowded && dj <= round; dj++)
        for (let di = -round; !crowded && di <= round; di++) {
          const o = di || dj ? grownAt(a + di, b + dj) : null;
          if (!o || o.order >= g.order) continue;
          const d = Math.hypot(o.at[0] - g.at[0], o.at[1] - g.at[1]);
          // (Of one clump: as near as trunks may.)
          if (g.clump && o.clump === g.clump) {
            if (d < 0.45) crowded = true;
            continue;
          }
          if (d < rule.trunks) crowded = true;
          const mood = part(drawOf(Math.min(g.h, o.h), Math.max(g.h, o.h) & 1023), 8);
          if (d < lerp(rule.room[0], rule.room[1], mood) * (o.reach + g.reach)) over = true;
        }
      if (crowded) continue;
      if (!over) {
        out.push({ who: g.who, age: g.age, at: g.at, size: g.size, turn: g.turn, under: false });
        continue;
      }
      // Under others: one that bears shade, of its stand's or another's kind, young and slow; none under the darkest.
      const n = drawOf(g.h, 6), who = draw(part(n, 0), (k) => cast[k]!.shade ** 2 + 0.02);
      if (part(n, 8) >= rule.under * cast[who]!.shade * share) continue;
      out.push({ who, age: cast[who]!.olds && part(n, 24) < 0.4 ? HALF : YOUNG, at: g.at, size: 0.7 + 0.5 * part(n, 16), turn: g.turn, under: true });
    }
  return out;
}
