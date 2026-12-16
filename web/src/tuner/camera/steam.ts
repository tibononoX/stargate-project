// What rises where fire is (the biomes plan's phase 9, docs/biomes-plan/14): steam over its hot springs' pools, a geyser's column on its own clock, the smoke of an erupting
// volcano's crater. Each puff's place, size and strength at a moment, from its source's own number and the time alone: none kept, the same for every player. Pure; drawn by glSteam.ts.
import { fireDraw, LAKE, type Fire } from './fire.ts';

/** A source of it on the chart: where its ground is, how wide, m; what it is; its own number. */
export type Vent = { x: number; y: number; z: number; wide: number; kind: 'pool' | 'geyser' | 'crater'; seed: number };
/** A puff: where its middle is (the chart's, m), how wide (its radius), how thick (0 to 1), its own turn (0 to 1), how dark (0 steam, 1 smoke), how much the molten rock under it lights it. */
export type Puff = { x: number; y: number; z: number; r: number; thick: number; own: number; dark: number; lit: number };

/**
 * Each kind's puffs: so many a source, each so long in the air (s), rising so fast (m/s), as wide at first and at last (of its source's width; a geyser's of its own), going so far down
 * the wind (of it), so thick at most; seen from as far as `far`, m.
 */
export const RISES = {
  pool: { many: 11, lasts: 16, rises: 0.95, from: 0.42, to: 1.1, drifts: 0.3, thick: 0.5, far: 900 },
  geyser: { many: 34, lasts: 9, rises: 0, from: 0.12, to: 1, drifts: 0.5, thick: 0.85, far: 3000 },
  crater: { many: 30, lasts: 150, rises: 0, from: 0.5, to: 2.6, drifts: 0.8, thick: 0.78, far: 60_000 },
} as const;
/** A geyser: one field in `share` has one, erupting every `every` to so much more (s), for `lasts` (s), so high (m, at least and as much more), so wide, m. */
export const GEYSER = { share: 0.55, every: [240, 480], lasts: 70, high: [11, 22], wide: 5 } as const;
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/** Whether a volcano's springs have a geyser. */
export const hasGeyser = (v: Pick<Fire, 'seed' | 'spring'>) => v.spring[2] > 0 && fireDraw(v.seed, 40, 0) < GEYSER.share;
/** How strongly it erupts at a moment (ms of the server's clock), 0 to 1, and how high it goes then, m. Every player's the same. */
export function geyserAt(seed: number, ms: number): { strength: number; high: number } {
  const every = GEYSER.every[0] + GEYSER.every[1] * fireDraw(seed, 40, 1);
  const t = (((ms / 1000 + every * fireDraw(seed, 40, 2)) % every) + every) % every;
  const strength = smooth(0, 5, t) * (1 - smooth(0.6 * GEYSER.lasts, GEYSER.lasts, t));
  return { strength, high: GEYSER.high[0] + GEYSER.high[1] * fireDraw(seed, 40, 3) };
}
/** A volcano's vents (`at`: a place so far east and north of it on the chart, its ground's height there; none where its ground is too steep for a pool). */
export function ventsOf(v: Fire, erupts: boolean, at: (east: number, north: number, pool: boolean) => { x: number; y: number; z: number } | null): Vent[] {
  const out: Vent[] = [];
  // (The first of them on level ground the geyser's.)
  v.pools.forEach((p, i) => {
    const on = at(p.east, p.north, true);
    if (on) out.push({ ...on, wide: p.wide, kind: hasGeyser(v) && !out.length ? 'geyser' : 'pool', seed: v.seed * 16 + i });
  });
  if (erupts && v.crater > 0) {
    const on = at(0, 0, false);
    if (on) out.push({ ...on, wide: Math.min(400, Math.max(30, LAKE * v.crater)), kind: 'crater', seed: v.seed * 16 + 15 });
  }
  return out;
}
/** Its puffs at a moment (ms of the server's clock), the wind's way and speed over the ground (m/s): pushed into `out`. `seed` of its volcano: a geyser's clock. */
export function puffsOf(vent: Vent, ms: number, wind: readonly [number, number], out: Puff[]): void {
  const of = RISES[vent.kind];
  const t = ms / 1000;
  const erupting = vent.kind === 'geyser' ? geyserAt((vent.seed / 16) | 0, ms) : null;
  // (Between two eruptions a geyser's pool steams as the others do.)
  if (erupting && erupting.strength <= 0.02) return puffsOf({ ...vent, kind: 'pool' }, ms, wind, out);
  for (let i = 0; i < of.many; i++) {
    const turn = t / of.lasts + i / of.many;
    const age = turn - Math.floor(turn);
    const own = fireDraw(vent.seed, i, Math.floor(turn) % 4096);
    const own2 = fireDraw(vent.seed, i + 64, Math.floor(turn) % 4096);
    const way = 2 * Math.PI * own;
    const fade = smooth(0, 0.14, age) * (1 - smooth(0.45, 1, age));
    const size = vent.kind === 'geyser' ? GEYSER.wide : vent.wide;
    const r = size * (of.from + (of.to - of.from) * age ** 0.7) * (0.8 + 0.4 * own2);
    const off = vent.kind === 'geyser' ? 0.25 * age * size : 0.45 * vent.wide * Math.sqrt(own2);
    const past = age * of.lasts * of.drifts;
    const up = vent.kind === 'geyser' ? erupting!.high * erupting!.strength * (1 - (1 - age) ** 2.2) : vent.kind === 'crater' ? vent.wide * (0.2 + 7 * age ** 0.8) : of.rises * age * of.lasts + 0.5 * r;
    out.push({
      x: vent.x + off * Math.cos(way) + wind[0] * past * (vent.kind === 'crater' ? 1.6 : 1),
      y: vent.y + up,
      z: vent.z + off * Math.sin(way) + wind[1] * past * (vent.kind === 'crater' ? 1.6 : 1),
      r,
      thick: of.thick * fade * (erupting ? erupting.strength : 1),
      own,
      dark: vent.kind === 'crater' ? 1 : 0,
      lit: vent.kind === 'crater' ? (1 - smooth(0, 0.35, age)) : 0,
    });
  }
}
