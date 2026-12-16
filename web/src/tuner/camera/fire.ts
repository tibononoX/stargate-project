// Fire (the biomes plan's phase 9, docs/biomes-plan/14): what its live volcanoes lay round them: flows of lava, each with its date, down their flanks; ash round their
// vents and downwind; a lake of lava in a crater; hot springs by their foot. Each volcano's from its own number alone (`seed`), worked out at any place by one rule, on the
// processor (`fireAt`) as on the card (FIRE_GLSL: A CHANGE TO ONE IS A CHANGE TO THE OTHER): the land's height (land.ts landOf, terrainGlsl.ts landAt), its covers (cover.ts), what
// grows (treePlaces.ts, thingPlaces.ts), what is painted (firePaint.ts). So a flow's edge is one line for all of them, sharp from any distance, and no map holds it.
// The volcanoes near a place are handed over with it (`firesRound`, `fireNumbers`), those that erupted lately alone: the map's worker lists them once (`liveFires`).
// Pure.
import type { V3 } from './globeMap.ts';
import { smallVolcanoes, type SmallFacts, type Volcano } from './volcanoes.ts';

/**
 * A live volcano as its map has it: the way to it (the map's frame), how wide its foot and its crater are (radians), whether it is active (else dormant), whether it throws
 * ash (a steep cone or a caldera: sticky lava), its own number (0 to 65,535), its hot springs (their place east and north of it, in its foot's widths, and how wide, m; 0: none).
 */
export type LiveFire = { at: V3; wide: number; crater: number; active: boolean; ashy: boolean; seed: number; spring: readonly [east: number, north: number, wide: number] };

const mix32 = (n: number) => {
  let h = Math.imul(n ^ (n >>> 15), 0x2c1b3c6d);
  h = Math.imul(h ^ (h >>> 12), 0x297a2d39);
  return (h ^ (h >>> 15)) >>> 0;
};
/** A volcano's draw `k` for its flow `i`, 0 to 1. GLSL fireDraw: the same. */
export const fireDraw = (seed: number, i: number, k: number) => (mix32((Math.imul(seed, 977) + i * 31 + k) | 0) & 0xffffff) / 16_777_216;

/**
 * Its flows: so many at most, one in each sector round it, each there by its own chance (`there`: an active one's, a dormant one's); from so far out
 * (`from`, of its foot's width, past its crater's rim) so long (`long`, of its width; no shorter nor longer than `longs`, m), half as wide as `wide` of its foot's
 * (`wides`, m, at its narrowest and widest), narrower by its vent (`vent`); swaying to each side (`sways`: so much of its length, so many times along it);
 * its edges ragged (of its width; m). Its date, years ago: an active volcano's first erupting now (`now`: its chance), or lately; the others over the last 12,000 years, as many in each
 * tenfold; a dormant one's 500 to 20,000.
 * So thick, m, its front as steep as `front` m across; rough with blocks, `blocks` m high.
 */
export const FLOW = {
  most: 6, there: [0.95, 0.7], from: [0.08, 0.5], long: [0.35, 0.6], longs: [1500, 22_000], wide: 0.045, wides: [90, 900], vent: 0.28,
  sways: [[0.09, 0.23], [0.02, 0.071]], ragged: 0.5, frayed: 12, now: 0.06, lately: 150, dates: [30, 400], slept: [500, 40], thick: [3.5, 6], front: 22, blocks: 0.45,
} as const;
/** Its ash: round its vent so far (of its foot's width; m at least and at most), and a plume downwind so long and so wide, of that. An active, steep one's alone. */
export const ASH = { wide: 0.22, wides: [500, 6000], long: 2.6, plume: 0.5 } as const;
/** A lake of lava in an erupting volcano's crater: so much of its crater's width. */
export const LAKE = 0.45;
/** Its hot springs' pools: so many, so wide (m, at least and as much more), within so much of their field; how deep, their rim how high, m. */
export const POOL = { many: 8, wide: [4, 18], within: 0.72, deep: 0.9, rim: 0.22 } as const;
/** How far past a volcano's foot anything of it lies, of its foot's width and m: none asked of it farther. */
export const REACH = { of: 1.35, more: 900 } as const;
/** So many volcanoes at once reach a place (a piece of the land, a tile of the woods), and so many round the eye, at most. */
export const MOST_FIRES = 10;
/** Years before there is none of a flow told: longer than any country needs to cover it. */
export const NO_LAVA = 1e9;

/** A live volcano near a place, on its gate's land's frame: its middle (m: R times the way there less the gate's way up, as land.ts `q` is), its east and its north; its sizes in m. */
export type Fire = {
  c: V3; east: V3; north: V3; wide: number; crater: number; active: boolean; ashy: boolean; seed: number; spring: readonly [number, number, number];
  /** What its number draws of it, worked out once (`drawnOf`): its flows, its ash (how wide, which way its plume goes, how old), its springs' pools. */
  flows: readonly Flow[]; ash: { far: number; way: number; years: number }; pools: readonly Pool[];
};
/** A flow: which way it goes from its vent (radians from east towards north), from so far out, so long, half as wide, m; its date, years ago; how thick at its middle, m; its two sways' phases; its place among them. */
export type Flow = { way: number; from: number; long: number; half: number; years: number; high: number; sways: readonly [number, number]; i: number };
/** A pool: so far east and north of its volcano, how wide, m. */
export type Pool = { east: number; north: number; wide: number };

/**
 * What fire made of a place: its youngest flow's date (years; NO_LAVA: none) and how far inside its edge, m; how thick its lava lies, m; how far inside molten rock (under 0: how far
 * from it, m); how much ash, 0 to 1, and how old; how far inside its springs' field, m; inside the nearest pool, m, and how wide that is.
 */
export type FireHere = { years: number; edge: number; thick: number; molten: number; ash: number; ashYears: number; field: number; pool: number; poolWide: number };
export const NO_FIRE: Readonly<FireHere> = { years: NO_LAVA, edge: 0, thick: 0, molten: -1e5, ash: 0, ashYears: NO_LAVA, field: -1e5, pool: -1e5, poolWide: 1 };
export const noFire = (): FireHere => ({ ...NO_FIRE });

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));
const { sin, cos, abs, hypot, PI } = Math;
/** A turn in so many steps, a pool's place in its field in steps of so much, m, its width's: as the card is handed them (`fireNumbers`), the same on both sides. */
const TURNS = 4096;
const STEP = 0.125;
const stepped = (v: number, by: number) => Math.round(v / by) * by;
/** What a live volcano's number draws of it, its sizes in m: its flows (FLOW), its ash (ASH), its springs' pools (POOL). */
export function drawnOf(v: Pick<Fire, 'seed' | 'wide' | 'crater' | 'active' | 'spring'>): Pick<Fire, 'flows' | 'ash' | 'pools'> {
  const flows: Flow[] = [];
  for (let i = 0; i < FLOW.most; i++) {
    const u = (k: number) => fireDraw(v.seed, i, k);
    if (u(0) > FLOW.there[v.active ? 0 : 1]) continue;
    const years = v.active ? (i === 0 ? (u(1) < FLOW.now ? 0 : 3 + FLOW.lately * u(1) ** 2) : FLOW.dates[0] * FLOW.dates[1] ** u(1)) : FLOW.slept[0] * FLOW.slept[1] ** u(1);
    const half = clamp(FLOW.wide * v.wide * (0.6 + 0.8 * u(5)), FLOW.wides[0], FLOW.wides[1]);
    flows.push({
      i, years, half,
      way: (2 * PI * (i + 0.15 + 0.7 * u(2))) / FLOW.most,
      from: Math.max(1.2 * v.crater, (FLOW.from[0] + FLOW.from[1] * u(3) ** 2) * v.wide),
      long: clamp((FLOW.long[0] + FLOW.long[1] * u(4)) * v.wide, FLOW.longs[0], FLOW.longs[1]),
      high: (FLOW.thick[0] + FLOW.thick[1] * u(0)) * clamp(half / 300, 0.5, 1.4),
      sways: [Math.floor(TURNS * u(1)) * ((2 * PI) / TURNS), Math.floor(TURNS * u(3)) * ((2 * PI) / TURNS)],
    });
  }
  const pools = !(v.spring[2] > 0) ? [] : Array.from({ length: POOL.many }, (_, i) => {
    const way = 2 * PI * fireDraw(v.seed, 20 + i, 0);
    const o = v.spring[2] * POOL.within * Math.sqrt(fireDraw(v.seed, 20 + i, 1));
    return { east: v.spring[0] + stepped(o * cos(way), STEP), north: v.spring[1] + stepped(o * sin(way), STEP), wide: stepped(POOL.wide[0] + POOL.wide[1] * fireDraw(v.seed, 20 + i, 2) ** 2, STEP) };
  });
  return { flows, pools, ash: { far: clamp(ASH.wide * v.wide, ASH.wides[0], ASH.wides[1]), way: 2 * PI * fireDraw(v.seed, 9, 0), years: Math.min(NO_LAVA, ...flows.map((f) => f.years)) } };
}
/** A ragged swell over the ground (m from the volcano), some `size` m across, -1 to 1: sines bent by one another, no bands. GLSL rag: the same. */
export const rag = (a: number, b: number, size: number, s: number) =>
  0.5 * sin(a / size + 1.9 * sin(b / (1.7 * size) + s) + s) + 0.5 * sin(b / (0.83 * size) + 1.7 * sin(a / (1.3 * size) - s) + 2.1 * s);

/** What the fires `near` made of the place q (land.ts Land `q`, or its like from another middle), by pieces `px` m apart (their edges no sharper, none of their blocks finer). */
export function fireAt(q: V3, near: readonly Fire[], px = 0, out: FireHere = noFire()): FireHere {
  Object.assign(out, NO_FIRE);
  for (const v of near) {
    const [x, y, z] = [q[0] - v.c[0], q[1] - v.c[1], q[2] - v.c[2]];
    const a = x * v.east[0] + y * v.east[1] + z * v.east[2];
    const b = x * v.north[0] + y * v.north[1] + z * v.north[2];
    const r = hypot(a, b);
    if (r > REACH.of * v.wide + REACH.more || (r > 1000 && x * x + y * y + z * z > 1.1 * r * r)) continue;
    // (Nothing of it near: none of its noise worked out, its foot as wide as a country where it is a caldera's.)
    let by = r < NEAR_BY.vent * Math.max(v.crater, v.ashy ? v.ash.far : 0) || (v.spring[2] > 0 && hypot(a - v.spring[0], b - v.spring[1]) < 1.3 * v.spring[2] + NEAR_BY.field);
    for (let k = 0; !by && k < v.flows.length; k++) {
      const { way, from, long, half } = v.flows[k]!;
      const along = a * cos(way) + b * sin(way) - from;
      by = along > -half - NEAR_BY.flow && along < long + half + NEAR_BY.flow && abs(b * cos(way) - a * sin(way)) < NEAR_BY.sway * long + 1.6 * half + NEAR_BY.flow;
    }
    if (!by) continue;
    const at = v.seed % 89;
    const [wide, fray] = [rag(a, b, 230, at) * 0.6 + rag(a, b, 87, at + 4.1) * 0.4, rag(a, b, 41, at + 1.3) * 0.6 + rag(a, b, 13, at + 2.9) * 0.4];
    for (const { way, from, long, half, years, high: most, sways } of v.flows) {
      const along = a * cos(way) + b * sin(way) - from;
      if (along < -half || along > long + half) continue;
      const t = clamp(along / long, 0, 1);
      const off = b * cos(way) - a * sin(way) - long * t * (FLOW.sways[0][0] * sin(along / (FLOW.sways[0][1] * long) + sways[0]) + FLOW.sways[1][0] * sin(along / (FLOW.sways[1][1] * long) + sways[1]));
      const w = half * (FLOW.vent + (1 - FLOW.vent) * smooth(0, 0.75, t)) * (1 + FLOW.ragged * wide);
      // (Its front round, its vent's end too.)
      const k = Math.max((along - (long - 1.5 * w)) / (1.5 * w), -along / w, 0);
      const e = w * Math.sqrt(Math.max(0, 1 - k * k)) - abs(off) + FLOW.frayed * fray;
      if (years === 0) out.molten = Math.max(out.molten, e);
      if (e <= 0) continue;
      const front = Math.max(FLOW.front, 2 * px);
      const high = most * smooth(0, front, e);
      out.thick = Math.max(out.thick, high + FLOW.blocks * smooth(0, 10, e) * (1 - smooth(1.5, 5, px)) * (0.6 * rag(a, b, 3.1, sways[0]) + 0.4 * rag(a, b, 1.3, sways[0] + 4)));
      if (years < out.years) [out.years, out.edge] = [years, e];
    }
    if (v.active && v.ash.years === 0 && v.crater > 0) {
      const e = LAKE * v.crater * (1 + 0.12 * wide) - r;
      out.molten = Math.max(out.molten, e);
      if (e > 0) [out.years, out.edge] = [0, e];
    }
    if (v.active && v.ashy) {
      const far = v.ash.far * (1 + 0.25 * wide);
      const { way } = v.ash;
      const down = a * cos(way) + b * sin(way);
      const plume = hypot(Math.max(0, down) / ASH.long, (b * cos(way) - a * sin(way)) / ASH.plume, Math.min(0, down) * 3) / far;
      const ash = 1 - smooth(0.75, 1, Math.min(r / far, plume) + 0.06 * fray);
      if (ash > out.ash) [out.ash, out.ashYears] = [ash, v.ash.years];
    }
    if (v.spring[2] > 0) {
      const [sa, sb] = [a - v.spring[0], b - v.spring[1]];
      const e = v.spring[2] * (1 + 0.14 * rag(a, b, 37, at)) - hypot(sa, sb);
      if (e > out.field) {
        out.field = e;
        if (e > -30)
          for (const [i, pool] of v.pools.entries()) {
            const w = pool.wide;
            const p = w * (1 + 0.13 * rag(sa, sb, 0.55 * w, i)) - hypot(a - pool.east, b - pool.north);
            if (p > out.pool) [out.pool, out.poolWide] = [p, w];
          }
      }
    }
  }
  return out;
}
/** Whether a volcano erupts now: its first flow molten (`fireAt`). */
export const erupting = (v: Pick<Fire, 'flows'>) => v.flows.some((f) => f.years === 0);
/** How near anything of a volcano is before its noise is worked out: so many of its crater's or its ash's widths; so far outside its springs' field, its flows' edges, m; how far a flow sways, of its length. */
export const NEAR_BY = { vent: 4.2, field: 130, flow: 130, sway: 0.115 } as const;
/** How much of its relief a springs' field lets be, its small hills gone under its sinter (those under some `SMOOTHED` m: their noises' footprint, relief.ts heldRelief's px); and what its pools are dug and their rims raised, m (none seen by pieces over 8 m apart, nor in how its big forms slope). */
export const SMOOTHED = 160;
export const levelled = (h: FireHere) => 1 - smooth(-110, 10, h.field);
export const pooled = (h: FireHere, px = 0) => (h.pool < -2 || px > 8 ? 0 : POOL.rim * smooth(-2, -0.3, h.pool) * (1 - smooth(-0.3, 0.4, h.pool)) - POOL.deep * smooth(0, Math.max(1.5, 0.6 * h.poolWide), h.pool));

// ------------------------------------------------------------------------------------------------ how life comes back

/**
 * How long the country takes to cover a flow (years): `quick` where it is hot and wet (S130: under 150), twice as long every `cooler` °C under `hot`, `dry` times as
 * long more as its rain goes from the second to the first of `wets` times its dry edge. Of that time: bare until `bare`, its first comers until 1. Ash, half of it
 * (`ash`): soil already, if thin.
 */
export const RETURNS = { quick: 150, hot: 24, cooler: 6, dry: 6, wets: [0.3, 1.2], bare: 0.18, ash: 0.5 } as const;
export const returnYears = (warm: number, wets: number) => RETURNS.quick * 2 ** Math.max(0, (RETURNS.hot - warm) / RETURNS.cooler) * (1 + RETURNS.dry * (1 - smooth(RETURNS.wets[0], RETURNS.wets[1], wets)));
/** The covers fire makes, in their rows' order (biomeKit.ts). */
export const FIRE_COVERS = ['fresh lava', 'old lava'] as const;
export type FireCover = (typeof FIRE_COVERS)[number];
/**
 * How much of a place each is, 0 to 1, whatever else it would be: bare lava, lava its first plants are on, bare ash (its own first plants those of an old flow); the choosing field
 * moving the dates by half either way, so that no line runs across a flow. On a world where nothing grows, bare for ever.
 */
export function fireShares(h: FireHere, warm: number, wets: number, field: number, noPlants: number, out: [number, number, number] = [0, 0, 0]): [number, number, number] {
  out[0] = out[1] = out[2] = 0;
  const lava = h.years < NO_LAVA && h.edge > 0;
  if (!lava && h.ash <= 0) return out;
  const back = returnYears(warm, wets) * (1 + 0.5 * field);
  const stage = noPlants > 0.5 ? 0 : h.years / back;
  if (lava) {
    if (stage < RETURNS.bare) out[0] = 1;
    else if (stage < 1) out[1] = 1;
  }
  const ashes = noPlants > 0.5 ? 0 : h.ashYears / (RETURNS.ash * back);
  if (h.ash > 0.5 && !(lava && h.years <= h.ashYears)) {
    if (ashes < RETURNS.bare) [out[0], out[1], out[2]] = [0, 0, 1];
    else if (ashes < 1 && !out[0]) [out[1], out[2]] = [1, 0];
  }
  return out;
}
/** A hot springs' trees: from so far outside its field (m), dead ones alone, so many of those that would stand, to so far inside it; none nearer a pool than so much (under 0: outside it, m). They
 * drank its water and kept its silica (docs/flora/18). */
export const SPRING_TREES = { from: -14, dead: 0.14, to: 30, pool: -4 } as const;
/** An old flow's trees by how warm its year is, °C: bush trees, red flowered, over `hot`; pines over `pines`, so many, the rest birches; birches alone in the cold (docs/flora/18). */
export const LAVA_TREES = { hot: 15, pines: 4, some: 0.4 } as const;

// ------------------------------------------------------------------------------------------------ which volcanoes

const unit = (v: V3): V3 => {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
};
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** A place's east and north on the map's frame (any two ways across, the same each time). */
export const acrossAt = (at: V3): [east: V3, north: V3] => {
  const east = unit(cross(abs(at[1]) > 0.95 ? [1, 0, 0] : [0, 1, 0], at));
  return [east, cross(at, east)];
};
/** Where its springs may lie: so far from it, of its foot's width; so wide, m; by its own chance, `share` of them. */
export const SPRING_AT = { from: 0.8, more: 0.35, wide: [110, 150], share: 0.6, tries: 12 } as const;
/**
 * A map's live volcanoes, worked out once by its worker: its big ones and its arcs' and rifts' small ones, active or dormant, on land (`highAt`, the map's height a way off, m over
 * its sea); their springs where the land by their foot lies the flattest, over the sea; none on a world without `water`.
 */
export function liveFires(big: readonly Volcano[], small: SmallFacts | null, radiusKm: number, highAt: (d: V3) => number, water = true): LiveFire[] {
  const all = big.filter((v) => v.state !== 'extinct' && v.kind !== 'impact' && v.kind !== 'basin' && v.kind !== 'seamount');
  if (small) for (const v of smallVolcanoes(small, [0, 1, 0], Math.PI, 0.5, new Map(), true)) if (v.state !== 'extinct') all.push(v);
  return all.flatMap((v) => {
    const at = unit(v.at);
    // (Over its sea, or built up out of it.)
    if (highAt(at) + 0.5 * v.high <= 0) return [];
    const seed = mix32(Math.round(at[0] * 1e6) ^ Math.imul(Math.round(at[1] * 1e6), 7919) ^ Math.imul(Math.round(at[2] * 1e6), 104_729)) & 65_535;
    const [east, north] = acrossAt(at);
    const wideM = v.wide * radiusKm * 1000;
    let spring: [number, number, number] = [0, 0, 0];
    if (water && fireDraw(seed, 10, 0) < SPRING_AT.share) {
      let least = Infinity;
      for (let i = 0; i < SPRING_AT.tries; i++) {
        const way = (2 * PI * (i + fireDraw(seed, 11, i))) / SPRING_AT.tries;
        const off = v.wide * (SPRING_AT.from + SPRING_AT.more * fireDraw(seed, 12, i));
        const to = (o: number, w: number): V3 => unit([0, 1, 2].map((k) => at[k]! + o * (cos(w) * east[k]! + sin(w) * north[k]!)) as unknown as V3);
        const highs = [to(off, way), to(off * 1.12, way), to(off * 0.88, way), to(off, way + 0.12), to(off, way - 0.12)].map(highAt);
        const tilt = Math.max(...highs) - Math.min(...highs) + (highs[0]! < 8 ? 1e6 : 0);
        if (tilt < least) [least, spring] = [tilt, [(off / v.wide) * wideM * cos(way), (off / v.wide) * wideM * sin(way), SPRING_AT.wide[0] + SPRING_AT.wide[1] * fireDraw(seed, 10, 1)]];
      }
      if (least >= 1e6) spring = [0, 0, 0];
    }
    return [{ at, wide: v.wide, crater: v.crater, active: v.state === 'active', ashy: v.kind === 'strato' || v.kind === 'caldera' || v.kind === 'swell', seed, spring }];
  });
}
/** A live volcano on the gate's land's frame (`turned`: from the map's; `pointOf`: relief.ts's), its middle told as land.ts tells its places (`q`: relief.ts pointOf). */
export function fireOn(v: LiveFire, radius: number, turned: (d: V3) => V3, pointOf: (d: V3, radius: number) => V3): Fire {
  const [east, north] = acrossAt(v.at);
  const at = turned(v.at);
  const sizes = { wide: v.wide * radius, crater: v.crater * radius, active: v.active, ashy: v.ashy, seed: v.seed, spring: v.spring };
  return { c: pointOf(at, radius), east: turned(east), north: turned(north), ...sizes, ...drawnOf(sizes) };
}
/** How far the point q is from anything of a volcano, m, at the least (0 and under: it may be in it): its vent and its ash, its springs, each of its flows in the box it sways in (NEAR_BY). */
export function nearOf(v: Fire, q: V3): number {
  const [x, y, z] = [q[0] - v.c[0], q[1] - v.c[1], q[2] - v.c[2]];
  const a = x * v.east[0] + y * v.east[1] + z * v.east[2];
  const b = x * v.north[0] + y * v.north[1] + z * v.north[2];
  let near = hypot(a, b) - NEAR_BY.vent * Math.max(v.crater, v.ashy ? v.ash.far : 0);
  if (v.spring[2] > 0) near = Math.min(near, hypot(a - v.spring[0], b - v.spring[1]) - 1.3 * v.spring[2] - NEAR_BY.field);
  for (const { way, from, long, half } of v.flows) {
    const along = a * cos(way) + b * sin(way) - from;
    const past = Math.max(-half - NEAR_BY.flow - along, along - (long + half + NEAR_BY.flow), 0);
    near = Math.min(near, hypot(past, Math.max(0, abs(b * cos(way) - a * sin(way)) - (NEAR_BY.sway * long + 1.6 * half + NEAR_BY.flow))));
  }
  // (Round the planet's far side too, where its map's plane would have it near.)
  return Math.max(near, hypot(x, y, z) - (REACH.of * v.wide + REACH.more));
}
/** Those of which anything lies within `reach` m of q, the nearest first, `most` at most. */
export function firesNear(all: readonly Fire[], q: V3, reach: number, most = MOST_FIRES): Fire[] {
  const near: [number, Fire][] = [];
  for (const v of all) {
    if (hypot(q[0] - v.c[0], q[1] - v.c[1], q[2] - v.c[2]) > REACH.of * v.wide + REACH.more + reach) continue;
    const off = nearOf(v, q);
    if (off < reach) near.push([off, v]);
  }
  return near.sort((a, b) => a[0] - b[0]).slice(0, most).map(([, v]) => v);
}
/** A volcano's numbers as the card has them (`u_fires`), four at a time: its own, its flows' (two each), its pools' (a half each). */
const HEAD = 5;
export const EACH_FIRE = HEAD + 2 * FLOW.most + POOL.many / 2;
/**
 * Its middle from q, its width (under 0: dormant); its east, its number's share of a turn; its north, its crater (under 0: no ash); its springs, how many flows; its ash. Then each flow's, then each
 * pool's.
 */
export function fireNumbers(near: readonly Fire[], q: V3, out = new Float32Array(4 * EACH_FIRE * MOST_FIRES)): Float32Array {
  near.forEach((v, n) => {
    const o = 4 * EACH_FIRE * n;
    out.set([v.c[0] - q[0], v.c[1] - q[1], v.c[2] - q[2], v.active ? v.wide : -v.wide, ...v.east, v.seed % 89, ...v.north, v.ashy ? v.crater + 1 : -v.crater - 1, ...v.spring, v.flows.length, v.ash.far, Math.cos(v.ash.way), Math.sin(v.ash.way), v.ash.years], o);
    v.flows.forEach((f, k) => out.set([f.from, f.long, f.half, f.years, Math.cos(f.way), Math.sin(f.way), f.high, Math.round((f.sways[0] * TURNS) / (2 * PI)) * TURNS + Math.round((f.sways[1] * TURNS) / (2 * PI))], o + 4 * (HEAD + 2 * k)));
    v.pools.forEach((p, k) => out.set([(Math.round((p.east - v.spring[0]) / STEP) + TURNS / 2) * TURNS + Math.round((p.north - v.spring[1]) / STEP) + TURNS / 2, p.wide], o + 4 * (HEAD + 2 * FLOW.most) + 2 * k));
  });
  return out;
}
/** Whether a place, the way `d` on the map, is clear of all its live volcanoes left, by `CLEAR_BY` m: where a gate may stand (place.ts; TERRAIN_RULES 0: never in lava). */
export const CLEAR_BY = 60;
const asWays = (d: V3): V3 => d;
export function offFires(all: readonly LiveFire[], d: V3, radius: number): boolean {
  const point = (w: V3): V3 => [w[0] * radius, (w[1] - 1) * radius, w[2] * radius];
  const near = all.filter((v) => Math.acos(Math.min(1, dot(v.at, d))) * radius < REACH.of * v.wide * radius + REACH.more).map((v) => fireOn(v, radius, asWays, point));
  if (!near.length) return true;
  const [east, north] = acrossAt(d);
  const q = point(d);
  return [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].every(([a, b]) => {
    const h = fireAt([0, 1, 2].map((k) => q[k]! + CLEAR_BY * (a! * east[k]! + b! * north[k]!)) as unknown as V3, near, 10);
    return h.years === NO_LAVA && h.ash < 0.3 && h.field < 0;
  });
}

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
/**
 * GLSL: the same (needs u_zero). `u_fires`, `u_fireCount`: fireNumbers', their middles from where q is told from. Its place's left in fire_* (FireHere's names).
 */
export const FIRE_GLSL = `
#ifndef FIRE_GLSL_
#define FIRE_GLSL_
uniform vec4 u_fires[${EACH_FIRE * MOST_FIRES}];
uniform highp int u_fireCount;
// Which of them reach what is drawn here, a bit each (glTerrain.ts): the rest not asked.
int fireMask_ = -1;
#define FIRES_ (u_fireCount > 0 && fireMask_ != 0)
float fireYears_ = ${f(NO_LAVA)};
float fireEdge_ = 0.0;
float fireThick_ = 0.0;
float fireMolten_ = -1e5;
float fireAsh_ = 0.0;
float fireAshYears_ = ${f(NO_LAVA)};
float fireField_ = -1e5;
float firePool_ = -1e5;
float firePoolWide_ = 1.0;
// Where it is from the nearest of them, its east and its north, m.
vec2 firePlace_ = vec2(0.0);
uint fireMix(uint n) {
  uint h = (n ^ (n >> 15)) * 0x2c1b3c6du;
  h = (h ^ (h >> 12)) * 0x297a2d39u;
  return h ^ (h >> 15);
}
float rag(vec2 p, float size, float s) {
  return 0.5 * sin(p.x / size + 1.9 * sin(p.y / (1.7 * size) + s) + s) + 0.5 * sin(p.y / (0.83 * size) + 1.7 * sin(p.x / (1.3 * size) - s) + 2.1 * s);
}
void fireAt(vec3 q, float px) {
  fireYears_ = ${f(NO_LAVA)};
  fireEdge_ = fireThick_ = fireAsh_ = 0.0;
  fireMolten_ = fireField_ = firePool_ = -1e5;
  fireAshYears_ = ${f(NO_LAVA)};
  float nearest_ = 1e30;
  for (int n = 0; n < u_fireCount; n++) {
    if ((fireMask_ & (1 << n)) == 0) continue;
    int o = ${EACH_FIRE} * n;
    vec4 A = u_fires[o];
    vec3 to = q - A.xyz;
    float foot = abs(A.w);
    vec4 B = u_fires[o + 1];
    vec4 C = u_fires[o + 2];
    vec2 p = vec2(dot(to, B.xyz), dot(to, C.xyz));
    float r = length(p);
    if (r > ${f(REACH.of)} * foot + ${f(REACH.more)} || (r > 1000.0 && dot(to, to) > 1.1 * r * r)) continue;
    bool live_ = A.w > 0.0;
    vec4 D = u_fires[o + 3];
    vec4 ash_ = u_fires[o + 4];
    float crater = abs(C.w) - 1.0;
    // (Nothing of it near: none of its noise worked out: fireAt.)
    bool by_ = r < ${f(NEAR_BY.vent)} * max(crater, C.w > 0.0 ? ash_.x : 0.0) || D.z > 0.0 && length(p - D.xy) < 1.3 * D.z + ${f(NEAR_BY.field)};
    for (int i = 0; !by_ && i < int(D.w); i++) {
      vec4 H = u_fires[o + ${HEAD} + 2 * i];
      vec4 F = u_fires[o + ${HEAD + 1} + 2 * i];
      float along = dot(p, F.xy) - H.x;
      by_ = along > -H.z - ${f(NEAR_BY.flow)} && along < H.y + H.z + ${f(NEAR_BY.flow)} && abs(p.y * F.x - p.x * F.y) < ${f(NEAR_BY.sway)} * H.y + 1.6 * H.z + ${f(NEAR_BY.flow)};
    }
    if (!by_) continue;
    if (r < nearest_) {
      nearest_ = r;
      firePlace_ = p;
    }
    float at = B.w;
    float wide = rag(p, 230.0, at) * 0.6 + rag(p, 87.0, at + 4.1) * 0.4;
    float fray = rag(p, 41.0, at + 1.3) * 0.6 + rag(p, 13.0, at + 2.9) * 0.4;
    for (int i = 0; i < int(D.w); i++) {
      vec4 H = u_fires[o + ${HEAD} + 2 * i];
      vec4 F = u_fires[o + ${HEAD + 1} + 2 * i];
      float along = dot(p, F.xy) - H.x;
      float long_ = H.y;
      float half_ = H.z;
      if (along < -half_ || along > long_ + half_) continue;
      float years = H.w;
      float first_ = floor(F.w / ${f(TURNS)});
      vec2 sways = vec2(first_, F.w - ${f(TURNS)} * first_) * ${f((2 * Math.PI) / TURNS)};
      float t = clamp(along / long_, 0.0, 1.0);
      float off = p.y * F.x - p.x * F.y - long_ * t * (${f(FLOW.sways[0][0])} * sin(along / (${f(FLOW.sways[0][1])} * long_) + sways.x) + ${f(FLOW.sways[1][0])} * sin(along / (${f(FLOW.sways[1][1])} * long_) + sways.y));
      float w = half_ * (${f(FLOW.vent)} + ${f(1 - FLOW.vent)} * smoothstep(0.0, 0.75, t)) * (1.0 + ${f(FLOW.ragged)} * wide);
      float k = max(max((along - (long_ - 1.5 * w)) / (1.5 * w), -along / w), 0.0);
      float e = w * sqrt(max(0.0, 1.0 - k * k)) - abs(off) + ${f(FLOW.frayed)} * fray;
      if (years == 0.0) fireMolten_ = max(fireMolten_, e);
      if (e <= 0.0) continue;
      float high = F.z * smoothstep(0.0, max(${f(FLOW.front)}, 2.0 * px), e);
      fireThick_ = max(fireThick_, high + ${f(FLOW.blocks)} * smoothstep(0.0, 10.0, e) * (1.0 - smoothstep(1.5, 5.0, px)) * (0.6 * rag(p, 3.1, sways.x) + 0.4 * rag(p, 1.3, sways.x + 4.0)));
      if (years < fireYears_) {
        fireYears_ = years;
        fireEdge_ = e;
      }
    }
    if (live_ && ash_.w == 0.0 && crater > 0.0) {
      float e = ${f(LAKE)} * crater * (1.0 + 0.12 * wide) - r;
      fireMolten_ = max(fireMolten_, e);
      if (e > 0.0) {
        fireYears_ = 0.0;
        fireEdge_ = e;
      }
    }
    if (live_ && C.w > 0.0) {
      float far = ash_.x * (1.0 + 0.25 * wide);
      vec2 to2 = ash_.yz;
      float down = dot(p, to2);
      float plume = length(vec3(max(0.0, down) / ${f(ASH.long)}, (p.y * to2.x - p.x * to2.y) / ${f(ASH.plume)}, min(0.0, down) * 3.0)) / far;
      float ash = 1.0 - smoothstep(0.75, 1.0, min(r / far, plume) + 0.06 * fray);
      if (ash > fireAsh_) {
        fireAsh_ = ash;
        fireAshYears_ = ash_.w;
      }
    }
    if (D.z > 0.0) {
      vec2 s = p - D.xy;
      float e = D.z * (1.0 + 0.14 * rag(p, 37.0, at)) - length(s);
      if (e > fireField_) {
        fireField_ = e;
        for (int i = 0; e > -30.0 && i < ${POOL.many}; i++) {
          vec4 two_ = u_fires[o + ${HEAD + 2 * FLOW.most} + (i >> 1)];
          vec2 one_ = (i & 1) == 0 ? two_.xy : two_.zw;
          float w = one_.y;
          float east_ = floor(one_.x / ${f(TURNS)});
          float off = length(s - (vec2(east_, one_.x - ${f(TURNS)} * east_) - ${f(TURNS / 2)}) * ${f(STEP)});
          if (w * 1.14 - off < firePool_) continue;
          float in_ = w * (1.0 + 0.13 * rag(s, 0.55 * w, float(i))) - off;
          if (in_ > firePool_) {
            firePool_ = in_;
            firePoolWide_ = w;
          }
        }
      }
    }
  }
}
float levelled() { return 1.0 - smoothstep(-110.0, 10.0, fireField_); }
float pooled(float px) { return firePool_ < -2.0 || px > 8.0 ? 0.0 : ${f(POOL.rim)} * smoothstep(-2.0, -0.3, firePool_) * (1.0 - smoothstep(-0.3, 0.4, firePool_)) - ${f(POOL.deep)} * smoothstep(0.0, max(1.5, 0.6 * firePoolWide_), firePool_); }
// Bare lava, lava its first plants are on, bare ash (fireShares), by its climate, the choosing field and whether nothing grows there.
vec3 fireShares(float warm, float wets, float field, float noPlants) {
  bool lava = fireYears_ < ${f(NO_LAVA)} && fireEdge_ > 0.0;
  if (!lava && fireAsh_ <= 0.0) return vec3(0.0);
  float back = ${f(RETURNS.quick)} * exp2(max(0.0, (${f(RETURNS.hot)} - warm) / ${f(RETURNS.cooler)})) * (1.0 + ${f(RETURNS.dry)} * (1.0 - smoothstep(${f(RETURNS.wets[0])}, ${f(RETURNS.wets[1])}, wets))) * (1.0 + 0.5 * field);
  float stage = noPlants > 0.5 ? 0.0 : fireYears_ / back;
  vec3 o = lava ? (stage < ${f(RETURNS.bare)} ? vec3(1.0, 0.0, 0.0) : stage < 1.0 ? vec3(0.0, 1.0, 0.0) : vec3(0.0)) : vec3(0.0);
  float ashes = noPlants > 0.5 ? 0.0 : fireAshYears_ / (${f(RETURNS.ash)} * back);
  if (fireAsh_ > 0.5 && !(lava && fireYears_ <= fireAshYears_)) {
    if (ashes < ${f(RETURNS.bare)}) o = vec3(0.0, 0.0, 1.0);
    else if (ashes < 1.0 && o.x == 0.0) o = vec3(0.0, 1.0, 0.0);
  }
  return o;
}
#endif
`;
