// A patch of a land's wood as Play in 3D stands its trees (docs/SEEDED_TREES_PLAN.md, the tree maker's "A patch of forest"): camera/treePlaces.ts's rule, read from it,
// on flat ground: cells of some 5 m, each growing a tree or none by its own numbers and its land's pattern (a closed roof and its gaps, a savanna's clumps and
// mounds, a taiga's fires), one kind ruling a stand, the young at the edges, of two too near one another the first standing. Its kinds a world's own species, in
// place of the hand-made ones: the few main ones of a wood, told apart (`castOf`). What phase 4 is to bring into the game. Pure.
import { COVERS, standOf, WOODED, type Cover } from '../camera/cover.ts';
import { formsOf, has } from '../camera/forms.ts';
import { edgeBy, woodBy } from '../camera/land.ts';
import { lookAt } from '../camera/look.ts';
import { AGES, APART, BURNS, burnOf, cellHash, clumpOf, drawOf, evenOf, JUNGLE_BY, MOUNDS, moundNear, ONE_KIND, placeIn, shapeOf, sizeOf, standing, tallOf } from '../camera/treePlaces.ts';

import { ANCIENT, DEAD, DIED, GROWN, OLD, RELIC, YOUNG } from './ageing.ts';
import type { Ways } from './species.ts';

type V3 = [number, number, number];
/** One of the patch's species: how many of its trees are it, how far a grown one's crown reaches, m (the game stands a kind's trees apart by that, whatever their age);
 * its own way to stand (species.ts Ways), for the new rule (stands.ts). */
export type Cast = { share: number; reach: number } & Ways;
/** A patch asked for (`ancient`, `dead`: how many trees in one are so): its land, how many of the trees its land's rule grows stand (1 all: fewer where it burns, or is dim), the spot, the world (its mounds), its
 * species; `giants`: the last of them, one tree in sixty, over the others. */
export type PatchAsk = { cover: Cover; share: number; spot: number; world: number; cast: readonly Cast[]; giants: boolean; ancient: number; dead: number; /** By the new rule (stands.ts), or today's. */ rule: 'now' | 'new' };
/** A tree that stands: which of the cast, its age, where, m from the patch's middle, its size (1 its model's), its turn. */
export type Stands = { who: number; age: number; at: [number, number]; size: number; turn: number; /** It grows on the dead tree that stands there, if that one is broken or fallen. */ on?: boolean; /** Under others' crowns (stands.ts); how far its own crown reaches, m. */ under?: boolean; reach: number };

/** A cell's side, m (the planet's are 4 to 5.6); the patch's, in cells. */
export const CELL = 5;
export const ACROSS = 50;
/** How far into each other's crowns two trees may reach is by what is measured of ours: their crowns' reach, so much of the species' (treePlaces.ts CROWN). */
export const CROWN_OF = 0.87;

/** How much wider than a grown one's an ancient's crown is (species.ts genesAt). */
export const VAST = 1.7;
/** Another spot: a kilometre on, its cells with it. */
export const spotOf = (spot: number): [number, number] => [1000 + spot * 211, 5000 + spot * 97];

export function patchOf({ cover, share, spot, world, cast, giants, ancient, dead }: PatchAsk): Stands[] {
  const m = standOf(COVERS.map((c) => (c === cover ? 1 : 0)), 0, 0, 0);
  const open = Math.min(1, Math.max(0, (m[2] - 1) / 0.2)) * m[0];
  const thickets = has(formsOf(world).bits, 'thickets');
  const mixed = cover === 'jungle' ? 1 : ONE_KIND.mixed;
  const most = giants ? cast.length - 1 : cast.length, sum = cast.slice(0, most).reduce((s, c) => s + c.share, 0) || 1;
  const which = (u: number) => {
    let left = u * sum;
    for (let k = 0; k < most - 1; k++) if ((left -= cast[k]!.share) < 0) return k;
    return most - 1;
  };
  const [I, J] = spotOf(spot);
  const widest = Math.max(...cast.map((c) => c.reach)) * 1.2, round = Math.ceil((APART * (1 + (ancient ? VAST : 1)) * widest) / CELL) + 1;
  type Grown = Stands & { order: number; reach: number };
  const cells = new Map<number, Grown | null>();
  const W = ACROSS + 2 * round;
  const grownAt = (a: number, b: number): Grown | null => {
    const key = b * W + a, was = cells.get(key);
    if (was !== undefined) return was;
    const [i, j] = [I + a, J + b], h = cellHash(0, i, j), [h0, h2, h3] = [drawOf(h, 0), drawOf(h, 2), drawOf(h, 3)], [u, v] = placeIn(h0);
    const p: V3 = [(i + u) * CELL, 0, (j + v) * CELL];
    const tree = (): Grown | null => {
      if ((h2 & 65535) / 65536 >= standing(woodBy(p, m))) return null;
      let kept = share * WOODED[cover];
      if (cover === 'savanna') {
        const near = moundNear(0, i, j, u, v);
        if (!thickets && near < MOUNDS.bare) return null;
        kept *= clumpOf(lookAt(p, 'earth')) * (thickets && near < MOUNDS.thicket ? MOUNDS.more : 1);
      }
      if ((h2 >>> 16) / 65536 >= kept) return null;
      const burn = cover === 'taiga' ? burnOf(lookAt(p, 'fire')) : -1;
      const k = (h3 & 255) / 256 < mixed ? ((h3 >>> 8) & 255) / 256 : evenOf(lookAt(p, 'groves'));
      const giant = giants && (h3 >>> 24) / 256 < JUNGLE_BY.giants, who = giant ? cast.length - 1 : which(k);
      const edge = edgeBy(p, m);
      const [young, old] = burn >= 0 ? BURNS.ages[burn as 0 | 1 | 2] : [AGES.young + AGES.edge * edge, (AGES.old + AGES.open * open) * (1 - edge)];
      // (The game's three shapes: no half-grown ones here. The very old among the grown and the old, well within the wood; the dead anywhere but a young stand. An ancient one was there first: it keeps its room.)
      const fate = (drawOf(h, 4) >>> 8) / 2 ** 24, usual = giant ? GROWN : [YOUNG, GROWN, OLD][shapeOf(h0, young!, old!)]!;
      const age = burn === 0 ? usual : fate < ancient * DIED ? RELIC : fate < ancient ? ANCIENT : fate < ancient + dead ? DEAD : usual;
      const vast = age === ANCIENT || age === RELIC, size = (vast ? 0.9 + 0.25 * (sizeOf(h0) - 0.75) : sizeOf(h0)) * tallOf(0, 0, burn);
      return { who, age, size, at: [(a - round + u - ACROSS / 2) * CELL, (b - round + v - ACROSS / 2) * CELL], turn: (drawOf(h0, 1) & 1023) * (Math.PI / 512), order: drawOf(h, 1) * (vast ? 1e-6 : 1), reach: cast[who]!.reach * CROWN_OF * size * (age === ANCIENT ? VAST : 1) };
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
      let first = true;
      for (let dj = -round; first && dj <= round; dj++)
        for (let di = -round; first && di <= round; di++) {
          const o = di || dj ? grownAt(a + di, b + dj) : null;
          if (o && o.order < g.order && Math.hypot(o.at[0] - g.at[0], o.at[1] - g.at[1]) < APART * (o.reach + g.reach)) first = false;
        }
      if (first) out.push({ who: g.who, age: g.age, at: g.at, size: g.size, turn: g.turn, reach: g.reach });
    }
  return out;
}
