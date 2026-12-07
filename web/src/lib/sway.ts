// Plants in the wind (the owner's requests, 2026-12-06: "the wind on vegetation should be much better, more
// oscillations", then less springy and smooth: "real wind has more attack"; the graphics card's alone). Within the gusts
// (shared weather.ts `gustFactor`: those the sound blows) the wind comes as it does near the ground, in sweeps: a front
// that strikes all at once and dies away slowly, some weak, a few strong, crossing the view as fast as the wind blows.
// Each plant takes them at its own pace (grass in a tenth of a second, a tree in half a one): thrown over fast, held
// down by the wind that damps it, let up slowly, jolted all the while; as the wind drops it swings a little more freely.
// Over that its boughs toss, its leaves flutter, its crown is swept downwind. Under the sea the swell rocks what grows
// there, to and fro, slowly.
//
// A plant's mark leads its path (`rooted`): its foot and its top, two bare movetos, which draw nothing in SVG, its kind in
// the tenths of a px between them; its foot twice closes it. `Swaying` moves them, lib/glLand.ts's vertex shader bends
// them. Pure.
import { gustFactor } from '@stargate/shared';

export const SWAY_KINDS = ['grass', 'fern', 'reed', 'shrub', 'leaves', 'stalk', 'tree', 'conifer', 'palm', 'bare', 'kelp', 'float'] as const;
export type SwayKind = (typeof SWAY_KINDS)[number];

/** A plant as the wind sees it: its foot and its height, px. */
export type Plant = { kind: SwayKind; x: number; y: number; h: number };

type Build = {
  /** A usual height, m (how far off it is follows from how big it is drawn). */
  metres: number;
  /** Its own pace, swings a second; how soon they die down in still air (a share of the critical damping). */
  hz: number;
  damp: number;
  /** How often the wind's sweeps strike it, s apart on average. */
  sweeps: number;
  /** How far the strongest wind bends its top, radians; the wind that bends it two thirds as far, m/s. */
  bends: number;
  wind: number;
  /** How much the wind's jolts throw it about, against how far it bends it. */
  shakes: number;
  /** How far its boughs stir and its leaves flutter in the strongest wind, shares of its height; how fast its boughs do, times a second (its leaves three times as fast). */
  boughs: number;
  leaves: number;
  stir: number;
};

export const BUILDS: Record<SwayKind, Build> = {
  grass: { metres: 0.2, hz: 2.6, damp: 0.2, sweeps: 1.1, bends: 1.3, wind: 13, shakes: 0.3, boughs: 0, leaves: 0.035, stir: 1.9 },
  fern: { metres: 0.4, hz: 2, damp: 0.2, sweeps: 1.3, bends: 0.85, wind: 15, shakes: 0.3, boughs: 0.03, leaves: 0.014, stir: 1.6 },
  reed: { metres: 1.2, hz: 1.5, damp: 0.14, sweeps: 1.5, bends: 0.85, wind: 15, shakes: 0.32, boughs: 0, leaves: 0.008, stir: 1.8 },
  shrub: { metres: 0.7, hz: 1.9, damp: 0.2, sweeps: 1.4, bends: 0.34, wind: 17, shakes: 0.32, boughs: 0.04, leaves: 0.012, stir: 1.6 },
  leaves: { metres: 1.2, hz: 1.3, damp: 0.18, sweeps: 1.5, bends: 0.6, wind: 14, shakes: 0.34, boughs: 0.05, leaves: 0.007, stir: 1.3 },
  stalk: { metres: 2, hz: 1, damp: 0.14, sweeps: 1.7, bends: 0.6, wind: 16, shakes: 0.34, boughs: 0.016, leaves: 0.003, stir: 1.2 },
  tree: { metres: 11, hz: 0.55, damp: 0.16, sweeps: 2.4, bends: 0.19, wind: 18, shakes: 0.34, boughs: 0.02, leaves: 0.0032, stir: 1.4 },
  conifer: { metres: 14, hz: 0.48, damp: 0.14, sweeps: 2.6, bends: 0.17, wind: 19, shakes: 0.34, boughs: 0.012, leaves: 0.002, stir: 1.2 },
  palm: { metres: 9, hz: 0.6, damp: 0.14, sweeps: 2.1, bends: 0.4, wind: 16, shakes: 0.34, boughs: 0.042, leaves: 0.0026, stir: 1.1 },
  bare: { metres: 8, hz: 0.8, damp: 0.1, sweeps: 2, bends: 0.09, wind: 23, shakes: 0.3, boughs: 0.008, leaves: 0, stir: 1.6 },
  // (What the sea rocks: `wind` and `sweeps` unused.)
  kelp: { metres: 9, hz: 0.14, damp: 0.6, sweeps: 1, bends: 0.75, wind: 10, shakes: 0.06, boughs: 0.012, leaves: 0, stir: 0.22 },
  // A gas bladder on its tether.
  float: { metres: 5, hz: 0.34, damp: 0.3, sweeps: 2.4, bends: 0.75, wind: 12, shakes: 0.25, boughs: 0, leaves: 0, stir: 0.3 },
};

// ------------------------------------------------------------------------------------------ marks in the paths

const f = (n: number) => Math.round(n * 10) / 10;

/** A plant's path, marked so that the wind sways it: from its foot (x, y), `h` px high. */
export function rooted(kind: SwayKind, x: number, y: number, h: number, d: string): string {
  if (!d) return d;
  const foot = `M${f(x)},${f(y)}`;
  return `${foot}M${f(f(x) + (SWAY_KINDS.indexOf(kind) + 1) / 10)},${f(y - h)}${d}${foot}${foot}`;
}

/** The same for a plant drawn in several paths (its trunk, its leaves, its lights): they sway together. */
export const rootedAll = <T extends object>(kind: SwayKind, x: number, y: number, h: number, parts: T): T =>
  Object.fromEntries(Object.entries(parts).map(([k, d]) => [k, typeof d === 'string' && d.startsWith('M') ? rooted(kind, x, y, h, d) : d])) as T;

const MARK = /M(-?[\d.]+),(-?[\d.]+)M(-?[\d.]+),(-?[\d.]+)(?=M|$)/g;

/** A path's plants, each with its own part of it, in order; what belongs to none of them with null. */
export function plantsIn(d: string): { plant: Plant | null; d: string }[] {
  const out: { plant: Plant | null; d: string }[] = [];
  let from = 0;
  let plant: Plant | null = null;
  for (const m of d.matchAll(MARK)) {
    if (m.index > from) out.push({ plant, d: d.slice(from, m.index) });
    const [x, y, x1, y1] = [Number(m[1]), Number(m[2]), Number(m[3]), Number(m[4])];
    const kind = SWAY_KINDS[Math.round((x1 - x) * 10) - 1];
    plant = kind && y1 < y ? { kind, x, y, h: y - y1 } : null;
    from = m.index + m[0].length;
  }
  if (from < d.length) out.push({ plant, d: d.slice(from) });
  return out;
}

/** How much farther than in any gale a violent storm's squalls may move it (`thrown`). */
export const SQUALL_REACH = 1.5;
/** The farthest a plant is ever moved from where it stands still, px (by a gale). */
export const swayReach = (p: Plant) => {
  const b = BUILDS[p.kind];
  return p.h * (0.55 * b.bends + 2 * b.boughs + b.leaves + (b.boughs > 0 ? 0.1 : 0));
};

// ------------------------------------------------------------------------------------------ the wind on them

/**
 * The wind on the plants (PlanetScene, from shared weather.ts `windAt`): its seed, mean (m/s), gusts' intensity, its share
 * across the view (-1 left to 1 right; the rest blows away from the eye). `sea`: the swell instead, `mean` its strength,
 * 0 to 1.
 */
export type SwayWind = { seed: number; mean: number; intensity: number; across: number; sea?: boolean };

/**
 * What a plant has learnt to stand: in a violent world's storm (a mean wind past 22 m/s) a steady wind would hold everything flat and no gust would show (the
 * owner, 2026-12-07: "the gusts need to be more obvious"). What grows there gives in each squall and gets up again between two: a factor on the wind's speed.
 */
export const stands = (mean: number) => (mean <= 22 ? 1 : 22 / mean);
/** And how much farther than any gale its squalls throw them, 0 to 1. */
export const thrown = (mean: number) => Math.min(1, Math.max(0, (mean - 22) / 14));

/** How hard a wind of `speed` m/s pulls at a plant, 0 to 1. */
const pull = (b: Build, speed: number) => 1 - Math.exp(-((Math.max(0, speed) / b.wind) ** 2));
/** How far a steady wind of `speed` m/s bends its top, radians. */
export const bendIn = (kind: SwayKind, speed: number) => BUILDS[kind].bends * pull(BUILDS[kind], speed);

/** A damped spring `dt` s later: exact, however long. `w`: its own pace (radians a second), `z` its damping. */
export function spring(at: number, speed: number, rest: number, w: number, z: number, dt: number): [number, number] {
  const y = at - rest;
  const wd = w * Math.sqrt(1 - z * z);
  const b = (speed + z * w * y) / wd;
  const e = Math.exp(-z * w * dt);
  const c = Math.cos(wd * dt);
  const s = Math.sin(wd * dt);
  const now = e * (y * c + b * s);
  return [rest + now, -z * w * now + e * wd * (b * c - y * s)];
}

/** A number of its own for each pair of whole ones, 0 to 1. */
const own = (a: number, b: number) => {
  let h = Math.imul(a, 374761393) ^ Math.imul(b, 668265263);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};

/** How fast a sweep strikes, and how fast it dies away (shares of the time between two). */
const ATTACK = 0.05;
const RELEASE = 2.4;

/**
 * The wind's sweeps at a moment `t` (counted in the time between two) along a line of it `row` (counted in their
 * widths): each strikes at once and dies away, most weak, a few strong; a quarter on average, 1.7 at the most. Their
 * fronts are uneven: each line of the wind has its own.
 */
export function sweepsAt(t: number, row: number): number {
  const j = Math.floor(row);
  const on = (line: number) => {
    const x = t + own(line, 7);
    const i = Math.floor(x);
    const u = x - i;
    const strong = (k: number) => 1.7 * own(k, 3 * line + 1) ** 1.6;
    return strong(i) * Math.min(1, u / ATTACK) * Math.exp(-RELEASE * u) + strong(i - 1) * Math.exp(-RELEASE * (1 + u));
  };
  const v = row - j;
  const q = v * v * (3 - 2 * v);
  return on(j) * (1 - q) + on(j + 1) * q;
}

/** A plant as it moves: how far its top is bent (radians, right positive) and how fast it swings, the wind's pull on it, where its boughs are in their stir. */
export type Swayed = { plant: Plant; build: Build; w: number; metre: number; angle: number; speed: number; pulled: number; turn: number };

/** The gusts are kept this far back, every so often (ms): a far plant feels them later. */
const PAST = 60_000;
const EVERY = 250;
/** The wind changes on the plants at least this often, s. */
const STEP = 0.034;
/** How much the wind damps what it bends, and how fast it throws it over and lets it up again (against its own pace). */
const HOLDS = 0.42;
const THROWS = 1.8;
const LETS = 0.75;

/** The numbers the vertex shader reads of each plant (lib/glLand.ts): its foot, its height, its crown swept downwind; its bend, its boughs' and leaves' stir (px), where they are in it. */
export const SWAY_TEXELS = 8;

/** The plants of a scene, moved by the wind: each kept once, however many of its shapes are drawn (its trunk, its leaves, its lights). */
export class Swaying {
  private all = new Map<string, Swayed>();
  private gusts: { seed: number; intensity: number; last: number; past: number[] } | null = null;
  /** When they were last moved (ms). */
  private at = -1;
  private side = 0;
  /** How far a crown is swept downwind at the most, a share of its width. */
  private swept = 0.26;
  private random: () => number;

  constructor(random: () => number = Math.random) {
    this.random = random;
  }

  /** The plant's state, its own from now on. */
  add(plant: Plant): Swayed {
    const key = `${plant.kind}|${plant.x}|${plant.y}|${plant.h}`;
    let s = this.all.get(key);
    if (!s) {
      const build = BUILDS[plant.kind];
      // (No two at quite the same pace.)
      s = { plant, build, w: 2 * Math.PI * build.hz * (0.8 + 0.4 * this.random()), metre: plant.h / build.metres, angle: NaN, speed: 0, pulled: 0, turn: 2 * Math.PI * this.random() };
      this.all.set(key, s);
    }
    return s;
  }

  /** Forgets the plants that are no longer drawn. */
  keep(used: Set<Swayed>) {
    for (const [key, s] of this.all) if (!used.has(s)) this.all.delete(key);
  }

  /** The gusts' factor `delay` ms ago (within the minute kept: what is farther feels an older one). */
  private gust(wind: SwayWind, ms: number, delay: number): number {
    let g = this.gusts;
    const last = Math.floor(ms / EVERY);
    const count = PAST / EVERY;
    if (!g || g.seed !== wind.seed || Math.abs(g.intensity - wind.intensity) > 0.02 || last < g.last || last - g.last > count)
      this.gusts = g = { seed: wind.seed, intensity: wind.intensity, last, past: Array.from({ length: count + 2 }, (_, k) => gustFactor(wind.seed, (last + 1 - k) * EVERY, wind.intensity)) };
    while (g.last < last) {
      g.last++;
      g.past.unshift(gustFactor(wind.seed, (g.last + 1) * EVERY, wind.intensity));
      g.past.pop();
    }
    const back = (((delay % PAST) + PAST) % PAST) / EVERY + (last + 1) - ms / EVERY;
    const k = Math.floor(back);
    const a = g.past[k] ?? 1;
    return a + (back - k) * ((g.past[k + 1] ?? a) - a);
  }

  /** Moves them all to `now` (ms, the page's clock), in the wind at the server's time `ms`. */
  step(now: number, ms: number, wind: SwayWind | null) {
    const dt = this.at < 0 ? 0 : Math.min(0.5, Math.max(0, (now - this.at) / 1000));
    this.at = now;
    const mean = wind?.mean ?? 0;
    const across = wind?.across ?? 0;
    const ahead = Math.sqrt(Math.max(0, 1 - across * across));
    // (A wind straight away from the eye leans them little to either side.)
    const side = across < 0 ? -1 : 1;
    const lean = side * (0.4 + 0.6 * Math.abs(across));
    this.side = side;
    this.swept = 0.26 + 0.3 * (wind?.sea ? 0 : thrown(mean));
    const steps = Math.max(1, Math.ceil(dt / STEP));
    const h = dt / steps;
    for (let n = 1; n <= steps; n++) {
      const at = ms - (steps - n) * h * 1000;
      for (const s of this.all.values()) {
        const { plant, build, w } = s;
        // Where it stands, m: along the wind, and across it.
        const x = plant.x / s.metre;
        const z = 1000 / s.metre;
        const along = x * across + z * ahead;
        const beside = z * across - x * ahead;
        let rest = 0;
        let pulled = 0;
        if (wind?.sea) {
          // The swell: every nine or ten seconds, a wave of it passing over; a slow drift of the water with it.
          const swell = Math.sin((2 * Math.PI * (at / 1000)) / 9.4 - 0.35 * x + 0.2 * z) + 0.4 * Math.sin((2 * Math.PI * (at / 1000)) / 6.1 - 0.5 * x);
          pulled = mean;
          rest = build.bends * (plant.kind === 'kelp' ? 1 : 0.45) * mean * (0.2 * side + 0.5 * swell);
        } else if (wind && mean > 0.7) {
          // When the wind that reaches it now crossed the eye; the sweeps in it (as wide as a few of the plants are high).
          const left = at / 1000 - along / Math.max(2.5, mean);
          const wide = 1.2 + 1.5 * build.metres ** 0.6;
          const sweeps = sweepsAt(left / build.sweeps, beside / wide) + 0.6 * sweepsAt(left / (0.37 * build.sweeps) + 50, beside / (0.6 * wide) + 9);
          const rough = Math.min(1.3, wind.intensity / 0.3);
          const speed = stands(mean) * mean * this.gust(wind, at, (along / Math.max(2.5, mean)) * 1000) * Math.max(0.5, 1 + rough * (1.35 * sweeps - 0.6));
          pulled = pull(build, speed);
          // (What has a crown to catch it; the grass lies flat already.)
          rest = lean * build.bends * pulled * (1 + (build.boughs > 0 ? 0.45 * thrown(mean) * pulled ** 3 : 0));
        }
        if (Number.isNaN(s.angle)) {
          // First seen already in the wind.
          s.angle = rest * (1 + build.shakes * (this.random() - 0.5));
          s.pulled = pulled;
        }
        if (h > 0) {
          // Jolts, now and then, mostly downwind.
          if (rest !== 0 && this.random() < Math.min(0.6, 1.6 * build.hz * h)) {
            const jolt = -Math.log(1 - this.random()) * 0.8 * build.shakes * rest * w;
            s.speed += this.random() < 0.7 ? jolt : -jolt;
          }
          // Thrown over fast, let up slowly; the harder the wind holds it, the less it swings.
          const over = rest * (rest - s.angle) > 0;
          [s.angle, s.speed] = spring(s.angle, s.speed, rest, w * (wind?.sea ? 1 : over ? THROWS : LETS), Math.min(0.9, build.damp + (wind?.sea ? 0 : HOLDS * Math.sqrt(pulled))), h);
          s.pulled += (pulled - s.pulled) * (1 - Math.exp(-h / (pulled > s.pulled ? 0.07 : 0.55)));
          // Its boughs toss unevenly, faster as it blows harder.
          s.turn = (s.turn + 2 * Math.PI * build.stir * (0.35 + 0.9 * s.pulled) * (0.4 + 1.2 * this.random()) * h) % (2 * Math.PI);
        }
      }
    }
  }

  /** How far a plant's boughs and leaves stir now, px. */
  private stir(s: Swayed): [number, number] {
    const { build, plant } = s;
    // (Leaves flutter in a light breeze already.)
    return [build.boughs * plant.h * s.pulled, Math.min(2.2, build.leaves * plant.h * Math.min(1, 0.15 * Math.min(1, s.pulled / 0.02) + s.pulled))];
  }

  /** How fast the fastest of these moves now, px a second: how often they need drawing. */
  pace(plants: readonly Swayed[]): number {
    let most = 0;
    for (const s of plants) {
      const [boughs, leaves] = this.stir(s);
      const turns = 2 * Math.PI * s.build.stir;
      most = Math.max(most, 0.5 * Math.abs(s.speed) * s.plant.h, boughs * turns, 3 * leaves * turns);
    }
    return most;
  }

  /** These plants as the vertex shader reads them. */
  write(plants: readonly Swayed[], out: Float32Array) {
    plants.forEach((s, i) => {
      const [boughs, leaves] = this.stir(s);
      out.set([s.plant.x, s.plant.y, s.plant.h, s.build.boughs > 0 && s.plant.kind !== 'kelp' ? this.swept * this.side * s.pulled : 0, Number.isNaN(s.angle) ? 0 : s.angle, boughs, leaves, s.turn], i * SWAY_TEXELS);
    });
  }
}

/** How a point of the scene is moved with its plant (lib/glLand.ts VS_LAND's `swayed`, the same): for tests. */
export function swayedPoint(x: number, y: number, t: ArrayLike<number>): [number, number] {
  const [fx, fy, h, comb, bend, boughs, leaves, turn] = Array.from(t) as [number, number, number, number, number, number, number, number];
  const rx = x - fx;
  const ry = fy - y;
  const up = Math.min(1.4, Math.max(0, ry / h));
  const a = bend * up;
  // Its stem an arc, as long as it was; what it bears turned with it.
  const sx = Math.abs(bend) < 0.001 ? 0.5 * bend * up * up : (1 - Math.cos(a)) / bend;
  const sy = Math.abs(bend) < 0.001 ? up : Math.sin(a) / bend;
  const out = rx + comb * Math.abs(rx) * up;
  const own = 9 * (rx / h) + 7 * (ry / h) + 0.7 * fx;
  const wide = up * (0.3 + Math.min(1, Math.abs(rx) / (0.3 * h)));
  const leaf = 0.37 * x + 0.29 * y;
  const light = leaves * Math.min(1, 2 * up);
  return [
    fx + h * sx + out * Math.cos(a) + boughs * wide * Math.sin(turn + own) + light * Math.sin(3 * turn + leaf),
    fy - (h * sy + (ry - h * up) - out * Math.sin(a) + 0.6 * boughs * wide * Math.cos(turn + 1.7 * own) + 0.6 * light * Math.cos(3 * turn + 1.3 * leaf)),
  ];
}
