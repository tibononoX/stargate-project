// A patch of a land's wood as Play in 3D stands its trees (docs/SEEDED_TREES_PLAN.md, the tree maker's "A patch of forest"; docs/seeded-trees-plan/07-how-they-stand.md), by the same code
// (camera/treeStands.ts), on flat ground: cells of some 5.6 m, each growing a tree or none by its own numbers and its land's pattern (a closed roof and its gaps, a savanna's mounds, a taiga's
// fires), in stands of one age, thicker round some of its trees, the young under the others. Its kinds the few main ones of a wood, told apart (`castOf`).
// And ON DEAD WOOD, here alone so far: a stump or a fallen trunk bears a young tree now and then (the owner, 2026-12-16: "maybe a new baby tree can grow out of a dead one"). Pure.
import { COVERS, standOf, WOODED, type Cover } from '../camera/cover.ts';
import { formsOf, has } from '../camera/forms.ts';
import { edgeBy, woodBy } from '../camera/land.ts';
import { lookAt } from '../camera/look.ts';
import { BURNS, burnOf, cellHash, clumpOf, CROWN_OF, drawOf, evenOf, JUNGLE_BY, MOUNDS, moundNear, placeIn, sizeOf, standing, tallOf } from '../camera/treePlaces.ts';
import { ageAt, APART_ON, BORDER, byteOf, chosen, DRAWS, kinAt, lowAge, lowSize, orderOf, SIDE, stageAt, storeys, WAYS, type Would } from '../camera/treeStands.ts';
import { ANCIENT, CROWN_AT, isDead, RELIC, YOUNG } from './ageing.ts';
import type { Ways } from './species.ts';

type V3 = [number, number, number];
/** One of the patch's species: how many of its trees are it, how far a grown one's crown reaches, m; its own way to stand (species.ts Ways). */
export type Cast = { share: number; reach: number } & Ways;
/** A patch asked for (`ancient`, `dead`: how many trees in one are so): its land, how many of the trees its land's rule grows stand (1 all: fewer where it burns, or is dim), the spot, the world (its mounds), its
 * species; `giants`: the last of them, one tree in sixty, over the others. */
export type PatchAsk = { cover: Cover; share: number; spot: number; world: number; cast: readonly Cast[]; giants: boolean; ancient: number; dead: number };
/** A tree that stands: which of the cast, its age, where, m from the patch's middle, its size (1 its model's), its turn; whether it grows on the dead tree just before it, if that one is broken or
 * fallen; whether it is of the lower storey; how far its own crown reaches, m. */
export type Stands = { who: number; age: number; at: [number, number]; size: number; turn: number; on?: boolean; under?: boolean; reach: number };

/** The patch's side, in cells. */
export const ACROSS = 45;
/** Its side, m. */
export const ACROSS_M = ACROSS * SIDE;
/** How many dead ones in one bear a young tree: a wood's, a savanna's. */
const NURSE = [0.4, 0.12] as const;
/** Another spot: a kilometre on, its cells with it. */
export const spotOf = (spot: number): [number, number] => [1000 + spot * 211, 5000 + spot * 97];

export function patchOf({ cover, share, spot, world, cast, giants, ancient, dead }: PatchAsk): Stands[] {
  const m = standOf(COVERS.map((c) => (c === cover ? 1 : 0)), 0, 0, 0);
  const thickets = has(formsOf(world).bits, 'thickets'), apart = APART_ON.includes(cover) ? 1 : 0, way = WAYS[apart]!;
  const mains = giants ? cast.length - 1 : cast.length, sum = cast.slice(0, mains).reduce((s, c) => s + c.share, 0) || 1;
  const which = (u: number) => {
    let left = u * sum;
    for (let k = 0; k < mains - 1; k++) if ((left -= cast[k]!.share) < 0) return k;
    return mains - 1;
  };
  const waysOf = (k: number) => [cast[k]!.shade, cast[k]!.first, cast[k]!.roof] as const;
  const [I, J] = spotOf(spot), W = ACROSS + 2 * BORDER, hash = (i: number, j: number, draw: number) => drawOf(cellHash(0, i, j), draw);
  interface Grown extends Would<Grown> { stands: Stands }
  const grownIn = (a: number, b: number): Grown | null => {
    const [i, j] = [I + a, J + b], h = cellHash(0, i, j), [h0, h2, h3, h6, aside] = [0, 2, 3, DRAWS.under, DRAWS.aside].map((n) => drawOf(h, n)) as [number, number, number, number, number];
    const [u, v] = placeIn(h0), p: V3 = [(i + u) * SIDE, 0, (j + v) * SIDE];
    let kept = share * WOODED[cover];
    if (cover === 'savanna') {
      const near = moundNear(0, i, j, u, v);
      if (!thickets && near < MOUNDS.bare) return null;
      kept *= clumpOf(lookAt(p, 'earth')) * (thickets && near < MOUNDS.thicket ? MOUNDS.more : 1);
    }
    const burn = cover === 'taiga' ? burnOf(lookAt(p, 'fire')) : -1;
    const stage = burn >= 0 ? (burn === 0 && byteOf(h6, 16) < BURNS.spared ? 2 : (burn as 0 | 1 | 2)) : stageAt(way, i + u, j + v, aside, hash);
    const giant = giants && (h3 >>> 24) / 256 < JUNGLE_BY.giants;
    const grows = chosen(h, { way, stage, kin: kinAt(way, i + u, j + v, hash), kept, wood: standing(woodBy(p, m)), groves: evenOf(lookAt(p, 'groves')), jungle: cover === 'jungle', low: true, kindBy: (n) => (giant ? mains : which(n)), waysOf }, drawOf);
    const chance = drawOf(h, 1) / 2 ** 32, at = [a - BORDER + u - ACROSS / 2, b - BORDER + v - ACROSS / 2].map((x) => x * SIDE) as [number, number];
    const tree = (who: number, lower: number, or: Grown | null): Grown => {
      const age = lower ? lowAge(h2) : ageAt(stage, (h0 >>> 24) / 256, edgeBy(p, m), (drawOf(h, DRAWS.fate) >>> 8) / 2 ** 24, ancient, dead);
      const size = (lower ? lowSize(h2, age) : age === ANCIENT || age === RELIC ? 0.9 + 0.25 * (sizeOf(h0) - sizeOf(0)) : sizeOf(h0)) * tallOf(0, 0, burn), reach = cast[who]!.reach * CROWN_OF * CROWN_AT[age]! * size;
      return { hash: h, order: lower ? chance : orderOf(age, giant, chance), age, reach, lower, else: or, stands: { who, age, at, size, turn: (drawOf(h0, 1) & 1023) * (Math.PI / 512), under: !!lower, reach } };
    };
    const low = grows.lower ? tree(grows.low, grows.lower, null) : null;
    return grows.roof < 0 ? low : tree(grows.roof, 0, low);
  };
  const was = new Map<number, Grown | null>();
  const grown = (k: number) => {
    let g = was.get(k);
    if (g === undefined) was.set(k, (g = grownIn(k % W, Math.floor(k / W))));
    return g;
  };
  const stood = storeys(W, grown, (a, b) => Math.hypot(a.stands.at[0] - b.stands.at[0], a.stands.at[1] - b.stands.at[1]));
  const out: Stands[] = [];
  for (let b = BORDER; b < ACROSS + BORDER; b++)
    for (let a = BORDER; a < ACROSS + BORDER; a++) {
      const g = stood(b * W + a);
      if (!g) continue;
      out.push(g.stands);
      // (On a dead one, sometimes, a young tree: seedlings take root on rotten wood, where it is damp most of all. Its own kind's, or another's that bears shade better.)
      if (!isDead(g.age) || byteOf(drawOf(g.hash, 7), 0) >= NURSE[apart]!) continue;
      const n = drawOf(g.hash, 8), other = which(byteOf(n, 0)), who = cast[other]!.shade > cast[g.stands.who]!.shade ? other : g.stands.who, size = 0.32 + 0.22 * byteOf(n, 8);
      out.push({ who, age: YOUNG, at: g.stands.at, size, turn: 6.28 * byteOf(n, 16), under: true, on: true, reach: cast[who]!.reach * CROWN_OF * size * CROWN_AT[YOUNG]! });
    }
  return out;
}
