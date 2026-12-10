// The land behind the gate (the owner's request of 2026-12-04: "more realistic, varied results", the old seeded
// hills and their colours gone; docs/REBUILD_PLAN.md "The land behind the gate, redone"): ranges one behind the
// other, from tens of kilometres away to the near hills, each shaped by a landform (from the biome and the
// bedrock), zoned by height from the climate (forest, meadow, rock, snow), split into faces the sun lights from
// where it is, veiled by the air by its distance. All from the seed, on streams of its own. Shapes name palette
// slots (`r<range><cover><face>`); the scene lights them (PlanetScene.tsx `slotColors`). Pure, tested.
import { isSeasonal, landCover, lapseRate, planetBody, rockOf, seasonOf, seededRandom, variantOf, youngRanges, type Biome, type Cover, type Environment, type LandCover, type Rgb, type Rock, type Season, type Variant } from '@stargate/shared';
import type { HillPoint } from './landscape.ts';
import type { LitSlot, Shape } from './scene.ts';
import { circle, ellipse, f } from './shapes.ts';

export type Landform =
  | 'alpine'
  | 'crags'
  | 'worn'
  | 'mesa'
  | 'domes'
  | 'karst'
  | 'volcano'
  | 'columns'
  | 'dunes'
  | 'hills'
  | 'downs'
  | 'flats'
  | 'plateau'
  | 'icecap'
  | 'isles'
  | 'craters'
  | 'shards'
  | 'pillars'
  | 'headland';

/** Where a range stands: the far land, one or two ranges between, the near hills. */
type Place = 'far' | 'back' | 'mid' | 'near';

/** How trees show on a skyline, near enough to see them. */
type Crowns = 'round' | 'pointed' | 'mixed' | 'flat' | 'umbrella' | 'tall' | 'stalks' | 'fronds' | 'fans' | 'lanterns' | 'spikes' | 'stilts';

/** A cover's letter in a slot's name. */
const LETTER: Record<Cover, 'f' | 'g' | 's' | 'r' | 'w'> = { forest: 'f', grass: 'g', soil: 's', rock: 'r', snow: 'w' };
export const RANGES_MAX = 4;
export type RangeSlot = `r${0 | 1 | 2 | 3}${'f' | 'g' | 's' | 'r' | 'w'}${'a' | 'b'}` | `r${0 | 1 | 2 | 3}k`;

export type Range = {
  form: Landform;
  place: Place;
  /** How far it is, km. */
  distance: number;
  /** How much air is between it and the eye, 0 to 1, from its distance: how much the air veils it. */
  air: number;
  /** How steep its faces are, degrees: rock lit crisply on one side and shaded on the other, soft land less. */
  steep: number;
  /** The height of its highest point above the gate's plain, km. */
  elevation: number;
  /** Its skyline, px, left to right. */
  skyline: [number, number][];
  /** What covers it, from its foot up (each from a height, km). */
  zones: { cover: Cover; from: number }[];
  shapes: Shape[];
};

export type Terrain = {
  /** Eye level, px: where the sky meets a flat world (the sun rises there; mountains stand above it). */
  horizon: number;
  /** Far to near. */
  ranges: Range[];
  /** The shapes of every range behind the near hills, then of the near hills (or none: a beach's sea). */
  far: Shape[];
  near: Shape[];
  /** The near hills' skyline (a beach's: the sea's horizon), in % of the box, for what stands on it. */
  nearRidge: HillPoint[];
  /** The ranges' colours, unlit. */
  palette: Partial<Record<LitSlot, Rgb>>;
  /** Where smoke and steam rise from the land: drawn by the graphics card (lib/plumes.ts), the wind's. */
  plumes: PlumeSource[];
  cover: LandCover;
};

/**
 * Where a plume rises (a live volcano's crater: ash and gas; a hot spring or a geyser: steam); lib/plumes.ts makes
 * it from the weather, drawn on the graphics card after the shapes of its range.
 */
export type PlumeSource = {
  kind: 'ash' | 'steam';
  /** The vent's middle and its width, px. */
  x: number;
  y: number;
  w: number;
  /** The range it rises from (its index in `ranges`), how far that is (km), and a kilometre there in px. */
  range: number;
  distance: number;
  perKm: number;
  /** How hard it blows, 0 to 1: a volcano's quiet degassing to an eruption's column; a spring's wisp to a geyser. */
  power: number;
  /** Its own number (its billows). */
  seed: number;
};

export type TerrainInput = {
  seed: number;
  environment: Environment;
  /** The landscape box. */
  width: number;
  height: number;
  /** What the player sees of it (everything scales on narrow screens, as the old hills did). */
  viewportWidth: number;
  /** Mean surface temperature year round, °C (the season shifts the snow line from it). */
  temperature: number;
  /** The surface gravity, Earth's 1 (shared system.ts): the far mountains rise higher under a low one. Absent: the planet's. */
  gravity?: number;
};

// ------------------------------------------------------------------------------------------ noise

const clamp01 = (v: number) => Math.max(0, Math.min(1, v));
const smoothstep = (a: number, b: number, v: number) => {
  const t = clamp01((v - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const between = (random: () => number, [a, b]: readonly [number, number]) => a + (b - a) * random();

/** Smooth gradient noise along a line, about -1 to 1, from a table drawn from `random`. */
export function gradientNoise(random: () => number): (x: number) => number {
  const g = Float64Array.from({ length: 256 }, () => random() * 2 - 1);
  return (x) => {
    const i = Math.floor(x);
    const t = x - i;
    const a = g[i & 255]! * t;
    const b = g[(i + 1) & 255]! * (t - 1);
    const s = t * t * t * (t * (t * 6 - 15) + 10);
    return 2 * (a + (b - a) * s);
  };
}

/** Octaves of the noise, each twice as fine and `gain` as strong: -1 to 1 (about). */
function fbm(n: (x: number) => number, x: number, octaves: number, gain = 0.5): number {
  let sum = 0;
  let amp = 1;
  let norm = 0;
  let fx = x;
  for (let o = 0; o < octaves; o++) {
    sum += amp * n(fx + o * 17.31);
    norm += amp;
    amp *= gain;
    fx *= 2.03;
  }
  return sum / norm;
}

// ------------------------------------------------------------------------------------------ landforms

/** A landform's height along the land (u: in full screen widths), any scale: each range is fitted to its own. */
type Profile = { h: (u: number) => number; vent?: { u: number; w: number } };

/** `span`: how many screen widths show. */
function landform(form: Landform, random: () => number, span: number): Profile {
  const n = gradientNoise(random);
  const phase = random() * 100;
  switch (form) {
    case 'alpine':
    case 'crags': {
      // Ridged noise (a multifractal): sharp crests, rough slopes between, a massif rising and falling under them.
      const crags = form === 'crags';
      const freq = crags ? between(random, [4.5, 7]) : between(random, [2, 3.6]);
      const massif = gradientNoise(random);
      return {
        h: (u) => {
          let x = u * freq + phase;
          let sum = 0;
          let amp = 1;
          let norm = 0;
          let weight = 1;
          for (let o = 0; o < 5; o++) {
            let v = 1 - Math.abs(n(x + o * 31.7));
            v *= v * weight;
            weight = clamp01(v * 1.8);
            sum += v * amp;
            norm += amp;
            amp *= crags ? 0.62 : 0.5;
            x *= 2.07;
          }
          return (sum / norm) * (0.45 + 0.55 * smoothstep(-0.6, 0.6, massif(u * 1.1 + phase)));
        },
      };
    }
    case 'worn': {
      // Old mountains, worn round.
      const freq = between(random, [1.6, 2.6]);
      return { h: (u) => fbm(n, u * freq + phase, 4, 0.42) };
    }
    case 'hills': {
      const freq = between(random, [1.3, 2.4]);
      return { h: (u) => fbm(n, u * freq + phase, 4, 0.45) };
    }
    case 'downs': {
      const freq = between(random, [0.8, 1.5]);
      return { h: (u) => fbm(n, u * freq + phase, 3, 0.35) };
    }
    case 'flats': {
      const freq = between(random, [1.5, 3]);
      return { h: (u) => fbm(n, u * freq + phase, 3, 0.5) };
    }
    case 'plateau': {
      const freq = between(random, [0.9, 1.6]);
      const th = between(random, [-0.15, 0.15]);
      return { h: (u) => { const v = fbm(n, u * freq + phase, 2, 0.4); return 0.85 * smoothstep(th - 0.14, th + 0.14, v) + 0.15 * (v + 1) / 2 + 0.03 * n(u * 9 + phase); } };
    }
    case 'mesa': {
      // Flat tops on cliffs (the hard beds), talus slopes at their feet; some with a second step.
      const freq = between(random, [1.4, 2.6]);
      const th = between(random, [-0.08, 0.22]);
      const second = random() < 0.4 ? th + between(random, [0.16, 0.26]) : Infinity;
      return {
        h: (u) => {
          const v = fbm(n, u * freq + phase, 2, 0.4);
          const cliff = smoothstep(th - 0.012, th + 0.012, v);
          const talus = smoothstep(th - 0.2, th, v);
          const upper = Number.isFinite(second) ? smoothstep(second - 0.01, second + 0.01, v) : 0;
          return 0.05 * (v + 1) / 2 + 0.25 * talus + 0.7 * cliff + 0.4 * upper + 0.012 * n(u * 40 + phase) * cliff;
        },
      };
    }
    case 'domes': {
      // Granite domes and inselbergs: smooth, steep-sided, rounded by sheets peeling off them, on a plain.
      const domes = Array.from({ length: 2 + Math.floor(random() * 4) }, () => ({ c: between(random, [-0.05, span + 0.05]), w: between(random, [0.05, 0.14]), h: between(random, [0.45, 1]) }));
      return {
        h: (u) =>
          Math.max(
            0.12 * (n(u * 3 + phase) + 1) / 2,
            ...domes.map((d) => {
              const t = Math.abs(u - d.c) / d.w;
              return t < 1 ? d.h * Math.pow(1 - Math.pow(t, 2.4), 0.55) : 0;
            }),
          ),
      };
    }
    case 'karst': {
      // Limestone towers: steep, round-topped, standing close together.
      const centre = between(random, [0.2, 0.8]) * span;
      const spread = between(random, [0.3, 0.7]) * span;
      const towers = Array.from({ length: 8 + Math.floor(random() * 9) }, () => ({ c: centre + (random() - 0.5) * spread, w: between(random, [0.01, 0.024]), h: between(random, [0.4, 1]) }));
      return {
        h: (u) =>
          Math.max(
            0.16 * (fbm(n, u * 3 + phase, 2) + 1) / 2,
            ...towers.map((t) => {
              const s = Math.abs(u - t.c) / t.w;
              return s < 1 ? t.h * Math.pow(1 - Math.pow(s, 3.5), 0.4) : 0;
            }),
          ),
      };
    }
    case 'volcano': {
      // A cone with concave flanks and a crater, sometimes a smaller one beside it.
      const c = between(random, [0.2, 0.8]) * span;
      const w = between(random, [0.17, 0.3]);
      const crater = between(random, [0.07, 0.11]);
      const side = random() < 0.5 ? -1 : 1;
      const second = random() < 0.4 ? { c: c + side * between(random, [0.3, 0.5]), w: between(random, [0.06, 0.1]), h: between(random, [0.2, 0.4]) } : null;
      return {
        h: (u) => {
          const t = Math.abs(u - c) / w;
          let h = t < 1 ? Math.pow(1 - Math.max(t, crater), 1.5) - (t < crater ? 0.05 * (1 - (t / crater) ** 2) : 0) + 0.025 * n(u * 14 + phase) * (1 - t) : 0;
          if (second) {
            const s = Math.abs(u - second.c) / second.w;
            if (s < 1) h = Math.max(h, second.h * Math.pow(1 - s, 1.3));
          }
          return Math.max(h, 0.04 * (n(u * 4 + phase) + 1) / 2);
        },
        vent: { u: c, w: w * crater },
      };
    }
    case 'columns': {
      // A basalt escarpment: a flat top on a cliff of columns, scree at its foot.
      const a = between(random, [0.05, 0.5]) * span;
      const b = a + between(random, [0.25, 0.55]) * span;
      return {
        h: (u) => {
          const cliff = smoothstep(a - 0.012, a, u) * (1 - smoothstep(b, b + 0.012, u));
          const talus = smoothstep(a - 0.09, a, u) * (1 - smoothstep(b, b + 0.09, u));
          return 0.05 * (n(u * 5 + phase) + 1) / 2 + 0.25 * talus + 0.7 * cliff + 0.015 * n(u * 30 + phase) * cliff;
        },
      };
    }
    case 'dunes': {
      // Waves of sand: a long gentle side up the wind, a short steep slip face down it; big dunes with smaller ones
      // on and between them, their size changing along the field.
      const wave = between(random, [0.06, 0.12]);
      const lee = between(random, [0.18, 0.3]);
      const dir = random() < 0.5 ? 1 : -1;
      const big = gradientNoise(random);
      const dune = (p: number) => {
        const w = p - Math.floor(p);
        return w < 1 - lee ? Math.pow(Math.sin(((w / (1 - lee)) * Math.PI) / 2), 1.5) : Math.pow(Math.cos((((w - (1 - lee)) / lee) * Math.PI) / 2), 0.8);
      };
      return {
        h: (u) => {
          const p = (dir * u) / wave + 1.6 * fbm(n, u * 2.2 + phase, 2);
          const size = smoothstep(-0.7, 0.7, big(u * 1.6 + phase));
          return (0.25 + 0.75 * size) * dune(p) + 0.3 * (1 - 0.5 * size) * dune((dir * u) / (wave * 0.43) + 3.1 * n(u * 3.7 + phase + 9));
        },
      };
    }
    case 'icecap': {
      // Broad smooth rises of ice, a few rock peaks (nunataks) through it.
      const freq = between(random, [0.6, 1.1]);
      const nun = gradientNoise(random);
      const peaks = random() < 0.6;
      return { h: (u) => 0.85 * (fbm(n, u * freq + phase, 3, 0.35) + 1) / 2 + (peaks ? Math.max(0, 1 - Math.abs(nun(u * 5 + phase)) - 0.82) * 2.4 : 0) };
    }
    case 'isles': {
      // Islands and headlands on the sea's horizon: humps whose feet the sea hides.
      const isles = Array.from({ length: 1 + Math.floor(random() * 4) }, () => ({ c: between(random, [0, span]), w: between(random, [0.03, 0.15]), h: between(random, [0.3, 1]) }));
      return {
        h: (u) =>
          Math.max(
            0,
            ...isles.map((i) => {
              const t = Math.abs(u - i.c) / i.w;
              return t < 1 ? i.h * Math.pow(1 - t * t, 0.6) * (0.88 + 0.12 * n(u * 20 + phase)) : 0;
            }),
          ),
      };
    }
    case 'craters': {
      // An airless world's land: a far crater wall, the raised rims of nearer craters.
      const rims = Array.from({ length: 2 + Math.floor(random() * 3) }, () => ({ c: between(random, [0, span]), r: between(random, [0.04, 0.16]), h: between(random, [0.3, 0.8]) }));
      return {
        h: (u) => {
          let h = 0.25 * (fbm(n, u * 1.2 + phase, 3) + 1) / 2 + 0.35 * smoothstep(-0.3, 0.4, n(u * 0.7 + phase + 5));
          for (const r of rims) {
            const d = Math.abs(u - r.c);
            h += r.h * Math.exp(-(((d - r.r) / (r.r * 0.3)) ** 2)) - (d < r.r ? 0.25 * r.h * (1 - (d / r.r) ** 2) : 0);
          }
          return Math.max(0, h);
        },
      };
    }
    case 'pillars': {
      // A stone forest: hoodoos and pillars left standing by the wind, straight-sided under their cap stones.
      const centre = between(random, [0.25, 0.75]) * span;
      const spread = between(random, [0.4, 0.9]) * span;
      const pillars = Array.from({ length: 10 + Math.floor(random() * 12) }, () => ({ c: centre + (random() - 0.5) * spread, w: between(random, [0.004, 0.012]), h: between(random, [0.3, 1]) }));
      return {
        h: (u) =>
          Math.max(
            0.14 * (fbm(n, u * 3 + phase, 2) + 1) / 2,
            ...pillars.map((p) => {
              const t = Math.abs(u - p.c) / p.w;
              // A cap a little wider than the neck under it.
              return t < 1 ? p.h * (t < 0.7 ? 1 - 0.04 * t : 0.97 - (t - 0.7) * 0.4) : t < 1.5 ? p.h * 0.18 * (1.5 - t) : 0;
            }),
          ),
      };
    }
    case 'headland': {
      // A cliffed coast: high ground on one side, ending in a sheer cliff over the sea; a stack or two off it.
      const left = random() < 0.5;
      const edge = between(random, [0.2, 0.45]) * span;
      const stacks = Array.from({ length: Math.floor(random() * 3) }, (_, i) => ({ c: edge + (left ? 1 : -1) * (0.03 + i * between(random, [0.03, 0.08])), w: between(random, [0.006, 0.015]), h: between(random, [0.35, 0.8]) }));
      return {
        h: (u) => {
          const inland = left ? edge - u : u - (span - edge);
          const land = smoothstep(-0.006, 0.006, inland) * (0.8 + 0.2 * (fbm(n, u * 4 + phase, 3) + 1) / 2) * (0.85 + 0.15 * smoothstep(0, 0.2, inland));
          const stack = Math.max(0, ...stacks.map((st) => (Math.abs(u - (left ? st.c : span - st.c)) < st.w ? st.h : 0)));
          return Math.max(land, stack);
        },
      };
    }
    case 'shards': {
      // Crystal spires, straight-edged.
      const spires = Array.from({ length: 6 + Math.floor(random() * 9) }, () => ({ c: between(random, [-0.02, span + 0.02]), w: between(random, [0.012, 0.035]), h: between(random, [0.35, 1]) }));
      return {
        h: (u) =>
          Math.max(
            0.15 * (fbm(n, u * 2 + phase, 2) + 1) / 2,
            ...spires.map((s) => {
              const t = Math.abs(u - s.c) / s.w;
              return t < 1 ? s.h * Math.pow(1 - t, 0.9) : 0;
            }),
          ),
      };
    }
  }
}

/** Rock that stands bare: cliffs, crests, domes (their faces crisp in the light). */
const ROCKY: Landform[] = ['alpine', 'crags', 'mesa', 'domes', 'karst', 'volcano', 'columns', 'craters', 'shards', 'pillars', 'headland'];

/**
 * Each landform's height in the far land: its highest point above the horizon and how far its skyline falls below
 * that (shares of the screen's height), and how high it really stands (km), which sets how far away it is.
 */
const FAR: Record<Landform, { top: [number, number]; relief: [number, number]; km: [number, number] }> = {
  alpine: { top: [0.11, 0.19], relief: [0.07, 0.13], km: [3, 5.5] },
  crags: { top: [0.09, 0.15], relief: [0.06, 0.1], km: [2, 4] },
  worn: { top: [0.06, 0.11], relief: [0.04, 0.07], km: [1, 2.5] },
  mesa: { top: [0.05, 0.1], relief: [0.045, 0.09], km: [0.3, 0.9] },
  domes: { top: [0.05, 0.11], relief: [0.045, 0.1], km: [0.3, 0.8] },
  karst: { top: [0.07, 0.14], relief: [0.06, 0.12], km: [0.2, 0.5] },
  volcano: { top: [0.1, 0.19], relief: [0.09, 0.17], km: [2, 5] },
  columns: { top: [0.04, 0.08], relief: [0.035, 0.07], km: [0.15, 0.4] },
  dunes: { top: [0.02, 0.04], relief: [0.012, 0.025], km: [0.08, 0.25] },
  hills: { top: [0.05, 0.09], relief: [0.03, 0.06], km: [0.3, 0.9] },
  downs: { top: [0.035, 0.07], relief: [0.02, 0.04], km: [0.2, 0.6] },
  flats: { top: [0.012, 0.025], relief: [0.006, 0.012], km: [0.02, 0.08] },
  plateau: { top: [0.045, 0.08], relief: [0.035, 0.06], km: [0.5, 1.5] },
  icecap: { top: [0.05, 0.1], relief: [0.035, 0.07], km: [1, 3] },
  isles: { top: [0.012, 0.04], relief: [0, 0], km: [0.05, 0.4] },
  craters: { top: [0.03, 0.06], relief: [0.025, 0.05], km: [0.4, 1.5] },
  shards: { top: [0.08, 0.15], relief: [0.07, 0.13], km: [0.2, 1] },
  pillars: { top: [0.06, 0.12], relief: [0.05, 0.1], km: [0.05, 0.2] },
  headland: { top: [0.03, 0.07], relief: [0, 0], km: [0.05, 0.25] },
};

/** The nearer ranges' heights (top, relief) and distances (km), by place. */
const NEARER: Record<Exclude<Place, 'far'>, { top: [number, number]; relief: [number, number]; km: [number, number] }> = {
  back: { top: [0.05, 0.095], relief: [0.025, 0.055], km: [6, 12] },
  mid: { top: [0.035, 0.075], relief: [0.02, 0.045], km: [2, 4.5] },
  near: { top: [0.015, 0.055], relief: [0.015, 0.04], km: [0.35, 0.7] },
};

/** Gentler landforms rise and fall less: their share of a place's relief. */
const GENTLE: Partial<Record<Landform, number>> = { downs: 0.7, flats: 0.3, dunes: 0.6, plateau: 0.8, icecap: 0.8 };

type Plan = {
  form: Landform;
  place: Place;
  cover?: Cover;
  /** Lava running down its gullies and pooled at its foot (a lava world). */
  lava?: boolean;
  /** Pools of still water lying on it, the sky in them (thaw lakes, bog pools). */
  pools?: boolean;
};

/**
 * What a biome's land is made of, far to near, from its variant, its bedrock and the seed; `young`: its ranges still rising
 * where plates meet (shared geology.ts `youngRanges`), sharp peaks and crags; else old and worn (docs/TERRAIN_RULES.md 2.7).
 * An airless world's far land is its craters (2.9).
 */
function recipe(biome: Biome, variant: Variant, rock: Rock, airless: boolean, young: boolean, random: () => number): Plan[] {
  const chance = (p: number) => random() < p;
  const pick = <T,>(list: T[]) => list[Math.floor(random() * list.length)]!;
  // The landform the bedrock makes where it stands bare.
  const bare = ({ granite: 'domes', basalt: 'columns', sandstone: 'mesa', limestone: 'karst', slate: 'crags', quartz: 'mesa' } as const)[rock];
  const peaks: Landform = !young ? 'worn' : rock === 'slate' ? 'crags' : 'alpine';
  const far = (form: Landform | null, extra: Partial<Plan> = {}): Plan[] => (form ? [{ form, place: 'far', ...extra }] : []);
  const back = (form: Landform, extra: Partial<Plan> = {}): Plan[] => (chance(0.4) ? [{ form, place: 'back', ...extra }] : []);
  const mid = (form: Landform, extra: Partial<Plan> = {}): Plan => ({ form, place: 'mid', ...extra });
  const near = (form: Landform, extra: Partial<Plan> = {}): Plan => ({ form, place: 'near', ...extra });
  switch (variant) {
    case 'canyon':
      // Canyon country: mesas and buttes of banded rock, a stone forest, the flat desert floor.
      return [...far(rock === 'slate' ? 'crags' : 'mesa'), { form: 'mesa', place: 'back' }, mid(chance(0.5) ? 'pillars' : 'mesa'), near('flats')];
    case 'cloud':
      // A cloud forest: steep forested mountains in the mist.
      return [...far(chance(0.6) ? 'alpine' : 'worn'), { form: 'worn', place: 'back' }, mid('hills'), near('hills')];
    case 'pack':
      // A frozen sea: icebergs on the white horizon, pressure ridges across the ice.
      return [...far('isles', { cover: 'snow' }), mid('flats', { cover: 'soil' }), near('flats', { cover: 'soil' })];
    case 'cliffs':
      return [...far('headland'), ...(chance(0.5) ? far('isles') : [])].slice(0, 1);
    case 'lava':
      // A lava world: volcanoes, rivers of lava down every slope, black rock between.
      return [far('volcano')[0]!, ...(chance(0.6) ? [{ form: 'volcano' as const, place: 'back' as const, lava: true }] : []), mid(chance(0.5) ? 'domes' : 'hills', { lava: true }), near('hills', { lava: true })];
    case 'pillars':
      // (Stone pillars are carved by wind and water: none on an airless world, its craters instead.)
      if (airless) break;
      return [...far(bare === 'karst' ? 'crags' : bare), mid('pillars'), near('hills')];
    case 'glass':
      // A plain of volcanic glass, crystals far off.
      return [...far(chance(0.6) ? 'shards' : 'mesa'), mid('flats'), near('flats')];
    case 'pines':
      // Stone pine woods on the hills, limestone crags far off.
      return [...far(rock === 'limestone' ? 'crags' : chance(0.5) ? 'worn' : peaks), mid('hills', { cover: 'forest' }), near('hills', { cover: 'forest' })];
    default:
      break;
  }
  switch (biome) {
    case 'forest':
      return [...far(chance(0.75) ? (rock === 'limestone' && chance(0.4) ? 'karst' : chance(0.75) ? peaks : 'worn') : null), ...back('hills'), mid('hills'), near('hills')];
    case 'taiga':
      return [...far(chance(0.75) ? (chance(0.7) ? peaks : 'worn') : null), ...back('hills'), mid('hills'), near('hills')];
    case 'jungle':
      return [...far(rock === 'limestone' && chance(0.75) ? 'karst' : rock === 'basalt' && chance(0.5) ? 'volcano' : chance(0.5) ? 'worn' : 'hills'), ...back('hills'), mid('hills'), near('hills')];
    case 'plains':
      return [...far(chance(0.65) ? pick<Landform>([peaks, 'plateau', 'worn']) : null), mid('downs'), near('downs')];
    case 'savanna':
      return [...far(rock === 'sandstone' ? 'mesa' : rock === 'granite' ? 'domes' : pick<Landform>(['plateau', 'domes', 'mesa'])), ...back('downs'), mid('downs'), near(chance(0.5) ? 'flats' : 'downs')];
    case 'mediterranean':
      return [...far(rock === 'limestone' ? (chance(0.6) ? 'crags' : 'karst') : rock === 'granite' ? 'domes' : chance(0.6) ? peaks : 'worn'), ...back('hills'), mid('hills'), near('hills')];
    case 'desert': {
      const land: Landform = rock === 'granite' ? 'domes' : rock === 'basalt' ? 'columns' : rock === 'slate' ? 'crags' : 'mesa';
      return [...far(chance(0.85) ? land : null), mid('dunes'), near(chance(0.75) ? 'dunes' : 'flats')];
    }
    case 'ice':
      return [...far(peaks), ...back('icecap'), mid('icecap'), near('icecap')];
    case 'tundra': {
      // (The same land all year: its spring only lays thaw lakes on it.)
      const pools = variant === 'lakes';
      return [...far(chance(0.75) ? (chance(0.6) ? 'worn' : peaks) : 'plateau'), mid('downs', { pools }), near('downs', { pools })];
    }
    case 'swamp':
      return [...far(chance(0.45) ? 'hills' : null), mid('flats'), near('flats')];
    case 'volcanic':
      return [far('volcano')[0]!, ...(chance(0.4) ? [{ form: 'columns' as const, place: 'back' as const }] : []), mid(chance(0.5) ? 'domes' : 'hills'), near('hills')];
    case 'rocky':
      return [far(airless ? 'craters' : chance(0.75) ? (bare === 'karst' ? 'crags' : bare) : peaks)[0]!, ...back('hills'), mid(airless ? 'craters' : 'hills'), near('hills')];
    case 'crystal':
      return [far(chance(0.65) ? 'shards' : 'mesa')[0]!, mid(chance(0.5) ? 'shards' : 'hills'), near('hills')];
    case 'beach':
      return chance(0.7) ? far('isles') : [];
    case 'fungal':
      return [...far(chance(0.6) ? pick<Landform>(['domes', 'worn']) : null), mid('hills'), near('hills')];
    case 'frond':
      return [...far(chance(0.6) ? (bare === 'karst' ? 'karst' : bare) : null), mid('hills'), near('hills')];
    case 'lantern':
      return variant === 'grove'
        ? [...far(chance(0.5) ? 'domes' : 'worn'), mid('hills', { cover: 'forest' }), near('hills', { cover: 'forest' })]
        : [...far(chance(0.35) ? (rock === 'slate' ? 'crags' : 'domes') : null), mid('flats'), near('flats')];
    case 'heath':
      // Moors: old rounded hills with granite tors; a bog, flat and wet.
      return variant === 'bog'
        ? [...far(chance(0.7) ? 'worn' : null), mid('flats', { pools: true }), near('flats', { pools: true })]
        : [...far(chance(0.7) ? 'worn' : 'domes'), ...back('downs'), mid('downs'), near('downs')];
    case 'saltflat':
      // A dry lake's floor to the horizon, the mountains round its basin far off.
      return [...far(chance(0.85) ? pick<Landform>([peaks, 'mesa', 'worn']) : null), mid('flats', { cover: 'soil' }), near('flats', { cover: 'soil' })];
    case 'geothermal':
      return [...far(chance(0.6) ? 'volcano' : chance(0.5) ? peaks : 'worn'), ...back('hills'), mid('downs'), near('flats')];
    case 'floaters':
      return [...far(chance(0.6) ? pick<Landform>(['domes', 'worn', 'karst']) : null), mid('downs'), near('downs')];
    case 'spires':
      return variant === 'towers'
        ? [far('shards')[0]!, mid('flats'), near('flats')]
        : [...far(chance(0.6) ? 'mesa' : null), mid('shards'), near('flats')];
    case 'undersea':
      // The sea floor: seamounts and reef walls far off in the blue, banks of sand waves, the flat floor at the gate.
      return [...far(pick<Landform>(['domes', 'volcano', 'mesa', 'worn'])), ...back('dunes'), mid('dunes', { cover: 'soil' }), near('flats', { cover: 'soil' })];
    case 'cavern':
    case 'icecave':
      // A hall in the rock (or in a glacier's ice): mounds of flowstone and fallen blocks in the dark beyond, the cave's floor rising to them
      // (its columns, floor to vault, are the scene's: lib/scene.ts).
      return [far('domes')[0]!, { form: 'worn', place: 'back' }, mid('domes', { cover: 'soil' }), near('flats', { cover: 'soil' })];
  }
}

/** How trees show on a biome's skylines, and how close together (1 a closed canopy). */
function treesOf(biome: Biome, variant: Variant): { crowns: Crowns; density: number } | null {
  switch (variant) {
    case 'mangrove':
      return { crowns: 'stilts', density: 0.85 };
    case 'pines':
      return { crowns: 'umbrella', density: 0.8 };
    case 'lichen':
      return { crowns: 'stalks', density: 0.25 };
    case 'fans':
      return { crowns: 'fans', density: 0.75 };
    case 'grove':
      return { crowns: 'lanterns', density: 0.8 };
    // Kelp forests and sea fans on the sea floor's rises.
    case 'kelp':
      return { crowns: 'fronds', density: 0.85 };
    case 'coral':
      return { crowns: 'fans', density: 0.45 };
    case 'abyss':
      return null;
    case 'cloud':
      return { crowns: 'tall', density: 1 };
    default:
      break;
  }
  switch (biome) {
    case 'forest':
      return { crowns: 'mixed', density: 1 };
    case 'taiga':
      return { crowns: 'pointed', density: 1 };
    case 'jungle':
      return { crowns: 'tall', density: 1 };
    case 'swamp':
      return { crowns: 'round', density: 0.7 };
    case 'plains':
      return { crowns: 'round', density: 0.18 };
    case 'savanna':
      return { crowns: 'flat', density: 0.1 };
    case 'mediterranean':
      return { crowns: 'umbrella', density: 0.35 };
    case 'beach':
      return { crowns: 'round', density: 0.6 };
    case 'fungal':
      return { crowns: 'stalks', density: 0.9 };
    case 'frond':
      return { crowns: 'fronds', density: 0.9 };
    case 'heath':
      return { crowns: 'pointed', density: 0.06 };
    case 'geothermal':
      return { crowns: 'pointed', density: 0.25 };
    case 'floaters':
      return { crowns: 'round', density: 0.12 };
    case 'spires':
      return { crowns: 'spikes', density: 0.3 };
    default:
      return null;
  }
}

/**
 * The heights (km above the gate's plain) where snow starts and trees stop, from the planet's mean temperature
 * year round: `lapse` °C less a kilometre up (shared geology.ts `lapseRate`: Earth's 6.5, gentler under a low gravity), summers warmer far from the equator. Trees need summers of about 10 °C;
 * snow stays where summers freeze, and comes down in the cold seasons: to the valleys in winter, part of the way
 * in spring and autumn. No snow without water (or methane) in the air.
 */
export function heightLines(env: Environment, temperature: number, season: Season | null = null, lapse = 6.5): { snow: number; tree: number } {
  // Under the sea and underground, no snow, nor a tree line.
  if (env.biome === 'undersea' || env.biome === 'cavern' || env.biome === 'icecave') return { snow: Infinity, tree: Infinity };
  const air = env.atmosphere;
  const wet = air.pressure > 0.003 && air.gases.h2o + air.gases.ch4 > 0.0003;
  const warm = 0.22 * Math.abs(env.day.latitude);
  const summer = temperature + warm;
  const now = season === 'winter' ? temperature - 16 : season === 'spring' || season === 'autumn' ? temperature + warm * 0.5 - 2 : summer;
  const cools = Math.max(0.5, lapse);
  return { snow: wet ? Math.max(0, now / cools + 0.3) : Infinity, tree: Math.max(0, (summer - 9) / cools) };
}

/** What covers a range from its foot up: its biome's cover, then meadow, bare rock and snow higher up. */
function zonesOf(form: Landform, cover: Cover, top: number, lines: { snow: number; tree: number }): { cover: Cover; from: number }[] {
  // A cliffed headland: bare rock faces, grass on top.
  if (form === 'headland') return [{ cover: 'rock', from: -Infinity }, { cover: cover === 'forest' ? 'grass' : cover === 'rock' ? 'soil' : cover, from: top * 0.84 }];
  const living = cover === 'forest' || cover === 'grass';
  let base: Cover = cover === 'forest' && lines.tree <= 0.02 ? 'grass' : cover;
  if (cover === 'snow') base = 'snow';
  const out: { cover: Cover; from: number }[] = [{ cover: base, from: -Infinity }];
  if (base === 'forest') out.push({ cover: 'grass', from: lines.tree });
  // Where the rock shows: steep landforms bare from part of the way up (above the trees when the slopes are green),
  // smooth ones only above the meadows, worn ones near their tops.
  const share: Partial<Record<Landform, number>> = { alpine: 0.6, crags: 0.5, mesa: 0.3, domes: 0.2, columns: 0.3, volcano: 0.45, shards: 0, craters: 0, worn: 0.75, pillars: 0.15, headland: -1 };
  const steep = share[form];
  if (base !== 'snow' && base !== 'rock') {
    const meadow = living ? lines.tree + 0.35 : Infinity;
    const rockFrom = steep !== undefined ? Math.min(meadow, top * steep) : meadow;
    if (rockFrom < top) out.push({ cover: 'rock', from: rockFrom });
  } else if (base === 'rock' && ROCKY.includes(form) && form !== 'shards') {
    // Bare land: scree and cinders at the foot, rock above.
    out[0] = { cover: 'soil', from: -Infinity };
    out.push({ cover: 'rock', from: top * 0.18 });
  }
  // Zones in order of height, each above the last; snow over all of them from its line up (to the valleys in winter).
  const zones = out.sort((a, b) => a.from - b.from).filter((z, i, all) => i === 0 || z.from > all[i - 1]!.from);
  if (base !== 'snow' && lines.snow < top) return [...zones.filter((z) => z.from < lines.snow || z.from === -Infinity), { cover: 'snow', from: lines.snow > 0 ? lines.snow : -Infinity }];
  return zones;
}

// ------------------------------------------------------------------------------------------ faces

type Extreme = { i: number; peak: boolean };

/** The skyline's main peaks and cols, alternating (sample indices), each rising or falling `min` px from the last. */
export function extremes(ys: number[], min: number): Extreme[] {
  const out: Extreme[] = [];
  let trend = 0;
  let hi = 0;
  let lo = 0;
  let ext = 0;
  for (let i = 1; i < ys.length; i++) {
    const y = ys[i]!;
    if (trend === 0) {
      if (y < ys[hi]!) hi = i;
      if (y > ys[lo]!) lo = i;
      if (ys[lo]! - ys[hi]! > min) {
        if (hi < lo) {
          out.push({ i: hi, peak: true });
          trend = -1;
          ext = lo;
        } else {
          out.push({ i: lo, peak: false });
          trend = 1;
          ext = hi;
        }
      }
    } else if (trend === 1) {
      if (y < ys[ext]!) ext = i;
      else if (y - ys[ext]! > min) {
        out.push({ i: ext, peak: true });
        trend = -1;
        ext = i;
      }
    } else if (y > ys[ext]!) ext = i;
    else if (ys[ext]! - y > min) {
      out.push({ i: ext, peak: false });
      trend = 1;
      ext = i;
    }
  }
  if (trend !== 0) out.push({ i: ext, peak: trend === 1 });
  return out;
}

/** Where the skyline, walked from `from` towards `to`, first comes down to `y` (its x). */
function crossing(xs: number[], ys: number[], from: number, to: number, y: number): number {
  const step = to > from ? 1 : -1;
  for (let j = from; j !== to; j += step) if (ys[j]! >= y) return xs[j]!;
  return xs[to]!;
}

/**
 * The faces turned to the right (the skyline going down to the right from each peak to the next col), each bounded
 * by a spur down from its peak and a gully down from its col: one path, every face drawn clockwise. And the gullies
 * and spurs, for the marks drawn along them. A mountain's faces go down to its foot; a soft landform's (`reach`:
 * how far below its col, in drops from its peak) end where its spur and gully meet, a slope's worth down.
 */
function rightFaces(xs: number[], ys: number[], base: number, ex: Extreme[], random: () => number, jag: number, reach = Infinity): { d: string; gullies: [number, number][][]; spurs: [number, number][][] } {
  const last = xs.length - 1;
  const gullyOf = new Map<number, [number, number][]>();
  const gully = (ic: number): [number, number][] => {
    const known = gullyOf.get(ic);
    if (known) return known;
    const line: [number, number][] = [];
    const edge = ic === last ? 2 : ic === 0 ? -2 : 0;
    for (let s = 0; s <= 6; s++) {
      const t = s / 6;
      line.push([xs[ic]! + edge + (edge ? 0 : jag * 0.6 * (random() - 0.5) * t), ys[ic]! + t * (base - ys[ic]!)]);
    }
    gullyOf.set(ic, line);
    return line;
  };
  const xAlong = (line: [number, number][], y: number) => {
    for (let j = 1; j < line.length; j++) {
      const [x0, y0] = line[j - 1]!;
      const [x1, y1] = line[j]!;
      if (y <= y1) return x0 + ((x1 - x0) * (y - y0)) / (y1 - y0 || 1);
    }
    return line[line.length - 1]![0];
  };
  const polys: string[] = [];
  const spurs: [number, number][][] = [];
  // Faces: from a peak (or the left edge, going down from it) to the next col (or the right edge).
  const tops: { ip: number; il: number; ic: number }[] = [];
  ex.forEach((e, j) => {
    if (e.peak) tops.push({ ip: e.i, il: j > 0 ? ex[j - 1]!.i : 0, ic: j + 1 < ex.length ? ex[j + 1]!.i : last });
  });
  if (ex.length > 0 && !ex[0]!.peak) tops.unshift({ ip: 0, il: 0, ic: ex[0]!.i });
  for (const { ip, il, ic } of tops) {
    if (ic <= ip) continue;
    if (Number.isFinite(reach)) {
      // A face ending under its slope: from the peak along the skyline to the col, down the gully to a point under
      // the slope, back up the spur to the peak (ragged on rock, never at its ends).
      const drop = Math.max(4, ys[ic]! - ys[ip]!);
      const col: [number, number] = [xs[ic]!, ys[ic]!];
      const peak: [number, number] = [xs[ip]!, ys[ip]!];
      const bottom: [number, number] = [peak[0] + (col[0] - peak[0]) * (0.15 + 0.4 * random()), Math.min(base, col[1] + reach * drop * (0.8 + 0.4 * random()))];
      const pts: [number, number][] = [];
      for (let j = ip; j <= ic; j++) pts.push([xs[j]!, ys[j]!]);
      const edge = (from: [number, number], to: [number, number], steps: number, into: [number, number][]) => {
        for (let s = 1; s < steps; s++) {
          const t = s / steps;
          into.push([from[0] + (to[0] - from[0]) * t + jag * 2 * t * (1 - t) * (random() - 0.5), from[1] + (to[1] - from[1]) * t]);
        }
      };
      const down: [number, number][] = [col];
      edge(col, bottom, 4, down);
      down.push(bottom);
      gullyOf.set(ic, down);
      pts.push(...down.slice(1));
      edge(bottom, peak, 5, pts);
      polys.push(`M${pts.map(([x, y]) => `${f(x)},${f(y)}`).join('L')}Z`);
      continue;
    }
    const g = gully(ic);
    const spur: [number, number][] = [];
    const skew = -0.15 + random() * 0.6;
    for (let s = 0; s <= 8; s++) {
      const t = s / 8;
      const y = ys[ip]! + t * (base - ys[ip]!);
      if (ip === 0) {
        spur.push([xs[0]! - 2, y]);
        continue;
      }
      let x = xs[ip]! + skew * t * (xs[ic]! - xs[ip]!) * 0.7 + jag * (random() - 0.5) * Math.min(1, t * 3);
      const right = y < ys[ic]! ? crossing(xs, ys, ip, ic, y) : xAlong(g, y);
      const left = y < ys[il]! && il < ip ? crossing(xs, ys, ip, il, y) : -Infinity;
      x = Math.min(right - 1, Math.max(left + 1, x));
      spur.push([x, y]);
    }
    spurs.push(spur);
    const pts: [number, number][] = [];
    for (let j = ip; j <= ic; j++) pts.push([xs[j]!, ys[j]!]);
    pts.push(...g.slice(1), ...spur.slice().reverse().slice(0, -1));
    polys.push(`M${pts.map(([x, y]) => `${f(x)},${f(y)}`).join('L')}Z`);
  }
  return { d: polys.join(''), gullies: [...gullyOf.values()].filter((l) => l[0]![0] > xs[0]! && l[0]![0] < xs[last]!), spurs };
}

// ------------------------------------------------------------------------------------------ trees on skylines

/** One tree as seen from far, standing at (x, y), `s` its crown's half-width. Clockwise. */
function crown(kind: Crowns, x: number, y: number, s: number, random: () => number): string {
  switch (kind) {
    case 'pointed':
      return `M${f(x - 0.42 * s)},${f(y)}L${f(x)},${f(y - 2.3 * s)}L${f(x + 0.42 * s)},${f(y)}Z`;
    case 'flat': {
      // An acacia's flat spread on a bare trunk.
      const top = y - 1.3 * s;
      return `M${f(x - 0.08 * s)},${f(y)}L${f(x - 0.08 * s)},${f(top)}L${f(x - 1.3 * s)},${f(top)}A${f(1.3 * s)},${f(0.42 * s)} 0 0,1 ${f(x + 1.3 * s)},${f(top)}L${f(x + 0.08 * s)},${f(top)}L${f(x + 0.08 * s)},${f(y)}Z`;
    }
    case 'umbrella': {
      // A stone pine's dome high on its trunk, or a cypress.
      if (random() < 0.35) return crown('pointed', x, y, s * 0.7, random);
      const top = y - 1.1 * s;
      return `M${f(x - 0.1 * s)},${f(y)}L${f(x - 0.1 * s)},${f(top)}L${f(x - s)},${f(top)}A${f(s)},${f(0.55 * s)} 0 0,1 ${f(x + s)},${f(top)}L${f(x + 0.1 * s)},${f(top)}L${f(x + 0.1 * s)},${f(y)}Z`;
    }
    case 'stalks': {
      // A fungal column with its cap.
      const top = y - 2.2 * s;
      return `M${f(x - 0.3 * s)},${f(y)}L${f(x - 0.22 * s)},${f(top)}L${f(x - 0.6 * s)},${f(top)}A${f(0.6 * s)},${f(0.45 * s)} 0 0,1 ${f(x + 0.6 * s)},${f(top)}L${f(x + 0.22 * s)},${f(top)}L${f(x + 0.3 * s)},${f(y)}Z`;
    }
    case 'fronds': {
      const lean = (random() - 0.5) * s;
      return `M${f(x - 0.25 * s)},${f(y)}Q${f(x - 0.2 * s + lean * 0.5)},${f(y - 1.6 * s)} ${f(x + lean)},${f(y - 2.8 * s)}Q${f(x + 0.35 * s + lean * 0.5)},${f(y - 1.4 * s)} ${f(x + 0.25 * s)},${f(y)}Z`;
    }
    case 'tall':
      return crown('round', x, y, random() < 0.08 ? s * 1.9 : s, random);
    case 'fans': {
      // A sea fan grown on land: a flat spread on a short stem.
      const top = y - 0.5 * s;
      return `M${f(x - 0.1 * s)},${f(y)}L${f(x - 0.1 * s)},${f(top)}L${f(x - 1.1 * s)},${f(top - 0.6 * s)}A${f(1.2 * s)},${f(1.3 * s)} 0 0,1 ${f(x + 1.1 * s)},${f(top - 0.6 * s)}L${f(x + 0.1 * s)},${f(top)}L${f(x + 0.1 * s)},${f(y)}Z`;
    }
    case 'lanterns': {
      // A lantern tree: a round head on a crooked trunk (its lanterns glow in the scene's own plants).
      const lean = (random() - 0.5) * s * 0.6;
      const top = y - 1.6 * s;
      return `M${f(x - 0.1 * s)},${f(y)}L${f(x + lean - 0.1 * s)},${f(top)}L${f(x + lean - 0.9 * s)},${f(top)}A${f(0.9 * s)},${f(0.8 * s)} 0 0,1 ${f(x + lean + 0.9 * s)},${f(top)}L${f(x + lean + 0.1 * s)},${f(top)}L${f(x + 0.1 * s)},${f(y)}Z`;
    }
    case 'spikes':
      // The spire builders' young towers: thin, tall, a little bent.
      return `M${f(x - 0.22 * s)},${f(y)}Q${f(x - 0.1 * s)},${f(y - 2 * s)} ${f(x + (random() - 0.5) * s * 0.6)},${f(y - 3.4 * s)}Q${f(x + 0.12 * s)},${f(y - 1.8 * s)} ${f(x + 0.22 * s)},${f(y)}Z`;
    case 'stilts': {
      // A mangrove: a dome on arching stilt roots.
      const top = y - 0.8 * s;
      return `M${f(x - 0.9 * s)},${f(y)}Q${f(x - 0.6 * s)},${f(top)} ${f(x - 0.2 * s)},${f(top)}L${f(x - s)},${f(top)}A${f(s)},${f(0.85 * s)} 0 0,1 ${f(x + s)},${f(top)}L${f(x + 0.2 * s)},${f(top)}Q${f(x + 0.6 * s)},${f(top)} ${f(x + 0.9 * s)},${f(y)}L${f(x + 0.7 * s)},${f(y)}Q${f(x + 0.4 * s)},${f(top + 0.3 * s)} ${f(x)},${f(top + 0.2 * s)}Q${f(x - 0.4 * s)},${f(top + 0.3 * s)} ${f(x - 0.7 * s)},${f(y)}Z`;
    }
    case 'mixed':
      return crown(random() < 0.4 ? 'pointed' : 'round', x, y, s, random);
    case 'round':
    default:
      return `M${f(x - s)},${f(y)}A${f(s)},${f(s * 0.9)} 0 0,1 ${f(x + s)},${f(y)}Z`;
  }
}

// ------------------------------------------------------------------------------------------ texture

/**
 * A tile that repeats over a cover seen from a few hundred metres to a few kilometres (`s`: a crown's half-width,
 * px): a canopy's crowns, bushes on grass, cracks and ledges in rock, ripples in sand. Shapes crossing its edges
 * are drawn again on the other side, so it tiles without a seam. None on snow.
 */
export function textureTile(cover: Cover, crowns: Crowns | null, s: number, random: () => number): { d: string; w: number; h: number; opacity: number } | null {
  if (cover === 'snow') return null;
  const w = Math.round(s * 30);
  const h = Math.round(s * 15);
  const out: string[] = [];
  const wrap = (x: number, y: number, reach: number, make: (x: number, y: number) => string) => {
    for (const dx of [0, -w, w]) for (const dy of [0, -h, h]) if (x + dx > -reach && x + dx < w + reach && y + dy > -reach && y + dy < h + reach) out.push(make(x + dx, y + dy));
  };
  const count = (per: number) => Math.round((w * h) / (s * s * per));
  if (cover === 'forest') {
    // Crowns in their own shade: the canopy's texture.
    for (let i = 0; i < count(3.4); i++) {
      const r = s * (0.5 + random() * 0.55);
      const pointed = crowns === 'pointed' || (crowns === 'mixed' && random() < 0.4);
      wrap(random() * w, random() * h, 3 * r, (x, y) => (pointed ? `M${f(x - r * 0.55)},${f(y + r)}L${f(x)},${f(y - r * 1.4)}L${f(x + r * 0.55)},${f(y + r)}Z` : circle(x, y, r)));
    }
    return { d: out.join(''), w, h, opacity: 0.5 };
  }
  if (cover === 'grass') {
    // Bushes and the odd tree, their shadows.
    for (let i = 0; i < count(26); i++) {
      const r = s * (0.35 + random() * 0.5);
      wrap(random() * w, random() * h, 2 * r, (x, y) => ellipse(x, y, r, r * 0.6));
    }
    return { d: out.join(''), w, h, opacity: 0.4 };
  }
  if (cover === 'rock') {
    // Ledges and cracks, longer than tall.
    for (let i = 0; i < count(10); i++) {
      const r = s * (0.4 + random() * 0.9);
      wrap(random() * w, random() * h, 2 * r, (x, y) => ellipse(x, y, r, Math.max(0.35, r * 0.16)));
    }
    return { d: out.join(''), w, h, opacity: 0.35 };
  }
  // Ripples and darker patches on sand and soil.
  for (let i = 0; i < count(14); i++) {
    const r = s * (0.6 + random() * 1.2);
    wrap(random() * w, random() * h, 2 * r, (x, y) => `M${f(x - r)},${f(y)}Q${f(x)},${f(y - r * 0.35)} ${f(x + r)},${f(y)}Q${f(x)},${f(y - r * 0.18)} ${f(x - r)},${f(y)}Z`);
  }
  return { d: out.join(''), w, h, opacity: 0.22 };
}

// ------------------------------------------------------------------------------------------ light

const RAD = Math.PI / 180;

/**
 * How much light each kind of face gets, times what flat ground gets (the sky's light on the land): the faces turned
 * left (a) and right (b), `steep` degrees, each turned 60° from facing the eye. The view faces the equator, so the
 * sun is mostly ahead: steep slopes facing us get less than flat ground (backlit ranges at noon), the side towards
 * the sun more, most of all with the sun low (alpenglow on one side, shade on the other); gentle land is lit almost
 * as flat ground is. `cover`: how much of the sun is hidden (overcast, eclipse); with none of it shining, every face
 * is lit alike by the sky.
 */
export function faceLight(sun: { altitude: number; across: number; ahead: number }, cover: number, steep: number): { a: number; b: number } {
  const direct = 0.6 * clamp01((sun.altitude + 1) / 6) * clamp01(1 - cover);
  if (direct <= 0) return { a: 1, b: 1 };
  const up = Math.sin(Math.max(0, sun.altitude) * RAD);
  const flat = Math.max(0.18, up);
  const sin = Math.sin(steep * RAD);
  const cos = Math.cos(steep * RAD);
  const face = (side: number) => {
    const lambert = Math.max(0, side * sin * 0.866 * sun.across + cos * up - sin * 0.5 * sun.ahead) / flat;
    return 1 - direct + direct * Math.min(1.9, lambert);
  };
  return { a: face(-1), b: face(1) };
}

/**
 * A face's light lit by a close pair's two suns, channel by channel, times what flat ground gets: each sun's
 * `faceLight` weighted by the light it gives flat ground now, in its own colour (`second.light`: atmosphere.ts
 * skyLook's `pair`), so a face turned from one sun to the other is in the one's shade and the other's light, its
 * shade lit in the other's colour. Without a second sun, the one sun's face light on every channel.
 */
export function pairFaceLight(
  sun: { body: { altitude: number; across: number; ahead: number }; hidden: number },
  second: { body: { altitude: number; across: number; ahead: number }; hidden: number; light: { first: readonly number[]; second: readonly number[] } } | null,
  steep: number,
): { a: readonly [number, number, number]; b: readonly [number, number, number] } {
  const one = faceLight(sun.body, sun.hidden, steep);
  if (!second) return { a: [one.a, one.a, one.a], b: [one.b, one.b, one.b] };
  const two = faceLight(second.body, second.hidden, steep);
  const mix = (k1: number, k2: number) =>
    ([0, 1, 2] as const).map((c) => {
      const l1 = second.light.first[c] ?? 0;
      const l2 = second.light.second[c] ?? 0;
      return l1 + l2 > 1e-12 ? (l1 * k1 + l2 * k2) / (l1 + l2) : k1;
    }) as unknown as readonly [number, number, number];
  return { a: mix(one.a, two.a), b: mix(one.b, two.b) };
}

/** How steep each landform's faces are, degrees. */
const STEEP: Record<Landform, number> = {
  alpine: 40, crags: 45, worn: 22, mesa: 50, domes: 35, karst: 55, volcano: 30, columns: 55, dunes: 20,
  hills: 11, downs: 8, flats: 4, plateau: 10, icecap: 8, isles: 14, craters: 22, shards: 50, pillars: 60, headland: 60,
};

// ------------------------------------------------------------------------------------------ the land

/**
 * The near ground's far edge, in % of the box: a gentle line, about where the old one was (52–53 %). A beach's is where
 * its sea comes to (the owner's request, 2026-12-06: the ocean improved): lower, so that more of it shows, its shore a
 * shallow bay or a point, nearer on one side than on the other; `height`: the box's (`seaHeight`).
 */
export function groundEdge(seed: number, viewportWidth: number, biome?: Biome, height = 1080): HillPoint[] {
  const random = seededRandom(seed, 41);
  const n = gradientNoise(random);
  const phase = random() * 50;
  const scale = viewportWidth > 650 ? 1 : viewportWidth / 638;
  const out: HillPoint[] = [];
  if (biome === 'beach') {
    const leans = (random() < 0.5 ? -1 : 1) * between(random, [0.5, 1.5]);
    const bows = between(random, [-0.9, 0.9]);
    const tall = seaHeight(height) / height;
    for (let x = 0; x <= 100; x += 2) {
      const across = x / 50 - 1;
      out.push({ x, y: (56.4 + leans * across + bows * (across * across - 0.4) + 0.55 * n(x / 13 + phase)) * scale * tall });
    }
    return out;
  }
  for (let x = 0; x <= 100; x += 2) out.push({ x, y: (52.5 + 0.4 * n(x / 9 + phase)) * scale });
  return out;
}

/**
 * The height a beach is laid out for, px: on a taller screen the gate stays as big, near the top, and the horizon and the
 * shore with it (lower down, the sand in front of the gate hid all of the shore and most of the sea).
 */
export const seaHeight = (height: number) => Math.min(height, 1100);

/** Pixels per radian of the land's view (before the narrow screens' scale). */
export const LAND_FOCAL = 1000;

/** The horizon's y (eye level), px, as `buildTerrain` draws it (its stream's first number). */
export function horizonOf(seed: number, height: number, viewportWidth: number): number {
  const k = viewportWidth > 650 ? 1 : viewportWidth / 638;
  return (0.415 + 0.03 * seededRandom(seed, 40)()) * height * k;
}

export function buildTerrain(input: TerrainInput): Terrain {
  const { seed, environment: env, height: H } = input;
  const k = input.viewportWidth > 650 ? 1 : input.viewportWidth / 638;
  const visible = Math.min(input.width, input.viewportWidth);
  const random = seededRandom(seed, 40);
  const horizon = (0.415 + 0.03 * random()) * (env.biome === 'beach' ? seaHeight(H) : H) * k;
  // Pixels per radian: what a kilometre at a given distance looks like.
  const focal = LAND_FOCAL * k;
  const cover = landCover(env, seed);
  const variant = variantOf(env, seed);
  const body = planetBody(env, seed);
  const gravity = input.gravity ?? body.gravity;
  const lines = heightLines(env, input.temperature, seasonOf(env, seed), lapseRate(env, gravity));
  const ground = groundEdge(seed, input.viewportWidth, env.biome, H);
  const base = (Math.max(...ground.map((p) => p.y)) / 100) * H + 24 * k;
  const airless = env.atmosphere.pressure < 0.01;
  const plans = recipe(env.biome, variant, rockOf(env, seed), airless, youngRanges(seed, body.regime), random).slice(-RANGES_MAX);
  const trees = treesOf(env.biome, variant);
  const span = (visible + 20 * k) / (1920 * k);
  const toU = (x: number) => x / (1920 * k);
  const air = env.atmosphere;
  // Mist in the valleys: water in thick air, or haze.
  const wetMist = clamp01((air.gases.h2o - 0.006) / 0.02) * Math.min(1, air.pressure) * 0.8 + air.haze * 0.4;
  // A cloud forest and a bog live in the mist.
  const mist = variant === 'cloud' || variant === 'bog' ? Math.max(0.6, wetMist * 1.5) : wetMist;

  // Tops and reliefs first, nearest first: each range stands higher than the one in front of it, to show over it.
  const sized = plans.map((plan) => {
    const table = plan.place === 'far' ? FAR[plan.form] : NEARER[plan.place];
    const top = between(random, table.top);
    const gentle = plan.place === 'far' ? 1 : (GENTLE[plan.form] ?? 1);
    // Islands and headlands stand on the sea: their skyline goes down to it.
    const relief = plan.form === 'isles' || plan.form === 'headland' ? top : Math.min(top + 0.02, between(random, table.relief) * gentle);
    const km = between(random, table.km);
    // Mountains stand as high as their rock can bear: 1 over g (shared geology.ts `peakHeight`: Mars' Olympus Mons 2.6 times
    // Earth's highest), in km for the far land (its `km` is its height, which sets how far off it is and where its snow is);
    // on the screen as much as it holds (taller, never past the sky's middle), the nearer hills less so.
    // (A heavy world's lower in km and on the screen alike, down to half: else it would only come nearer, as high.)
    const g = Math.max(0.1, gravity);
    const stands = g >= 1 ? Math.max(0.5, 1 / g) : Math.min(3, 1 / g);
    const lift = (g >= 1 ? stands : Math.min(1.8, g ** -0.6)) ** (plan.place === 'far' ? 1 : 0.5);
    return { plan, top: top * lift, relief: relief * lift, km: plan.place === 'far' ? km * stands : km };
  });
  for (let i = sized.length - 2; i >= 0; i--) {
    const nearer = sized[i + 1]!;
    const s = sized[i]!;
    if (s.plan.form !== 'isles' && s.plan.form !== 'headland' && s.top < nearer.top + 0.018) s.top = nearer.top + 0.018 + random() * 0.01;
  }

  const palette: Partial<Record<LitSlot, Rgb>> = {};
  const ranges: Range[] = [];
  const plumes: PlumeSource[] = [];
  // The far land lies well beyond the farthest of the nearer ranges.
  const farther = Math.max(0, ...sized.filter((s) => s.plan.place !== 'far').map((s) => s.km));
  sized.forEach(({ plan, top, relief, km }, index) => {
    const slot = index;
    const r = seededRandom(seed, 50 + index);
    const shapeRandom = seededRandom(seed, 60 + index);
    // A seasonal land's textures from a stream of their own: its snow comes and goes with the seasons, and what else
    // its shapes draw (the trees on its skyline) stays where it is.
    const textureRandom = isSeasonal(env.biome) ? seededRandom(seed, 180 + index) : shapeRandom;
    const topPx = top * H * k;
    // Its distance: the nearer places have theirs; the far land is as far as its height says, beyond the rest.
    const distance = plan.place === 'far' ? Math.max(farther * 1.8 + 4, Math.min(120, (km * focal) / Math.max(1, topPx))) : km;
    const smooth = !ROCKY.includes(plan.form);
    const dx = (smooth ? 6 : 4) * k;
    const profile = landform(plan.form, r, span);
    const xs: number[] = [];
    for (let x = -10 * k; x <= visible + 10 * k; x += dx) xs.push(x);
    const hs = xs.map((x) => profile.h(toU(x)));
    const lo = Math.min(...hs);
    const hi = Math.max(...hs);
    const ys = hs.map((h) => horizon - (top - relief * (1 - (h - lo) / (hi - lo || 1))) * H * k);
    const skyline = xs.map((x, j) => [x, ys[j]!] as [number, number]);
    const isles = plan.form === 'isles' || plan.form === 'headland';
    const foot = isles ? horizon + 3 * k : base;
    const elevationAt = (y: number) => ((horizon - y) / focal) * distance;
    const yAt = (km: number) => horizon - (km / distance) * focal;
    const highest = elevationAt(Math.min(...ys));
    const rangeCover: Cover = plan.cover ?? (isles ? (cover.cover === 'forest' && lines.tree > 0.02 ? 'forest' : 'grass') : cover.cover);
    const zones = zonesOf(plan.form, rangeCover, highest, lines).filter((z, i) => i === 0 || z.from < highest);
    const body = `M${skyline.map(([x, y]) => `${f(x)},${f(y)}`).join('L')}L${f(xs[xs.length - 1]!)},${f(foot)}L${f(xs[0]!)},${f(foot)}Z`;
    const reliefPx = relief * H * k;
    const jag = smooth ? 0 : Math.max(2, reliefPx * 0.12);
    const ex = extremes(ys, Math.max(3 * k, reliefPx * (smooth ? 0.32 : 0.16)));
    // Cliffs and cones keep faces down to their foot; peaks are faceted, big faces with smaller ones on them.
    const sheer = plan.form === 'mesa' || plan.form === 'columns' || plan.form === 'volcano';
    const reach = sheer ? Infinity : plan.form === 'dunes' ? 1.4 : plan.form === 'worn' ? 2.2 : smooth ? 1.8 : 2.6;
    const faces = rightFaces(xs, ys, foot, ex, r, jag, reach);
    if (!smooth && !sheer) faces.d += rightFaces(xs, ys, foot, extremes(ys, Math.max(2 * k, reliefPx * 0.05)), r, jag * 0.5, 1.3).d;
    const shapes: Shape[] = [];
    const used = new Set<Cover>();
    const name = (c: Cover, face: 'a' | 'b') => `r${slot}${LETTER[c]}${face}` as LitSlot;
    // The zones, lowest first: each above a ragged line at its height, inside the range's outline.
    const ragged = gradientNoise(r);
    // Its cover's texture where it is near enough to show (on its lowest zone, and on bare rock above it).
    const grain = (5 / (distance * 1000)) * focal;
    const textured = (zone: Cover, area: string, clip?: string) => {
      if (grain < 1.1) return;
      const tile = textureTile(zone, trees?.crowns ?? null, Math.max(1.2, grain), textureRandom);
      if (tile) shapes.push({ d: area, texture: { d: tile.d, w: tile.w, h: tile.h, fill: `r${slot}k` as LitSlot }, opacity: tile.opacity, ...(clip ? { clip } : {}) });
    };
    zones.forEach((zone, z) => {
      used.add(zone.cover);
      if (z === 0) {
        shapes.push({ d: body, fill: name(zone.cover, 'a') }, { d: faces.d, fill: name(zone.cover, 'b'), clip: body });
        textured(zone.cover, body);
        return;
      }
      // Snow lying everywhere (winter) covers the whole range.
      if (zone.from === -Infinity) {
        shapes.push({ d: body, fill: name(zone.cover, 'a') }, { d: faces.d, fill: name(zone.cover, 'b'), clip: body });
        return;
      }
      const line = yAt(zone.from);
      // A ragged line, never ruled: snow lies lower in the gullies, trees wander up and down the slopes.
      const wander = Math.max(3 * k, reliefPx * (zone.cover === 'snow' ? 0.07 : 0.1));
      const dip = reliefPx * 0.22;
      const narrow = Math.max(5 * k, reliefPx * 0.05);
      const pts: [number, number][] = [];
      for (let x = xs[xs.length - 1]!; x >= xs[0]! - 0.1; x -= 6 * k) {
        let y = line + wander * (ragged(x / (55 * k) + z * 13) + 0.45 * ragged(x / (14 * k) + z * 7));
        if (zone.cover === 'snow') for (const g of faces.gullies) y += dip * Math.exp(-(((x - g[0]![0]) / narrow) ** 2));
        pts.push([x, y]);
      }
      const above = `M${f(xs[0]!)},${f(Math.min(...ys) - 4)}L${f(xs[xs.length - 1]!)},${f(Math.min(...ys) - 4)}L${pts.map(([x, y]) => `${f(x)},${f(y)}`).join('L')}Z`;
      shapes.push({ d: above, fill: name(zone.cover, 'a'), clip: body }, { d: faces.d, fill: name(zone.cover, 'b'), clip: above });
      if (zone.cover === 'rock') textured('rock', above, body);
    });
    // Marks: gullies and the lesser spurs, darker; beds on cliffs; columns.
    const width = Math.max(0.6, Math.min(1.5, 2.4 / Math.sqrt(distance))) * k;
    const marks: string[] = [];
    if (!smooth || plan.form === 'worn' || plan.form === 'icecap') {
      for (const g of faces.gullies) marks.push(`M${g.slice(0, 5).map(([x, y]) => `${f(x)},${f(y)}`).join('L')}`);
      const minor = extremes(ys, Math.max(2 * k, reliefPx * 0.05)).filter((e) => e.peak && !ex.some((m) => m.peak && Math.abs(m.i - e.i) < 3));
      for (const e of minor) {
        const [x0, y0] = skyline[e.i]!;
        const len = (foot - y0) * between(shapeRandom, [0.15, 0.45]);
        const lean = (shapeRandom() - 0.5) * len * 0.3;
        marks.push(`M${f(x0)},${f(y0 + 1)}l${f(lean * 0.5)},${f(len * 0.5)}l${f(lean * 0.5)},${f(len * 0.5)}`);
      }
    }
    if (plan.form === 'mesa' || plan.form === 'columns') {
      const gap = Math.max(3, 9 * Math.min(1, 6 / distance)) * k;
      const cliffTop = Math.min(...ys);
      for (let y = cliffTop + gap; y < cliffTop + reliefPx * 0.9; y += gap * between(shapeRandom, [0.7, 1.3])) {
        marks.push(`M${f(xs[0]!)},${f(y)}L${f(xs[xs.length - 1]!)},${f(y + (shapeRandom() - 0.5) * 2 * k)}`);
      }
      if (plan.form === 'columns') {
        for (let x = xs[0]!; x < xs[xs.length - 1]!; x += 7 * k) {
          const j = Math.round((x - xs[0]!) / dx);
          marks.push(`M${f(x)},${f(ys[j]! + 2)}l0,${f(reliefPx * 0.55)}`);
        }
      }
    }
    if (plan.form === 'icecap') {
      for (let i = 0; i < 18; i++) {
        const x = shapeRandom() * visible;
        const j = Math.round((x + 10 * k) / dx);
        const y = ys[Math.max(0, Math.min(ys.length - 1, j))]! + (4 + shapeRandom() * reliefPx * 0.8) * k;
        marks.push(`M${f(x)},${f(y)}q${f(8 * k)},${f(-2 * k)} ${f(18 * k)},${f(1 * k)}`);
      }
    }
    const opacity = plan.form === 'icecap' ? 0.25 : smooth ? 0.22 : env.biome === 'ice' ? 0.6 : 0.42;
    if (marks.length > 0) shapes.push({ d: marks.join(''), stroke: `r${slot}k` as LitSlot, width, opacity, clip: body });
    // Trees on the skyline where it is low enough for them and near enough to see them.
    const forested = zones[0]!.cover === 'forest' || (zones[0]!.cover === 'grass' && trees && trees.density < 0.5);
    const size = (5 / (distance * 1000)) * focal;
    if (trees && forested && size >= 1.1) {
      const treeLine = lines.tree > 0 ? yAt(lines.tree) : Infinity;
      const dense = zones[0]!.cover === 'forest' ? trees.density : Math.min(trees.density, 0.35);
      const lit: string[] = [];
      const dark: string[] = [];
      const detail = 0.35 + 0.65 * env.detail;
      let x = xs[0]!;
      let count = 0;
      while (x < xs[xs.length - 1]! && count < 900) {
        const step = size * (dense >= 0.6 ? 1.5 : 1.6 / Math.max(0.05, dense * detail)) * between(shapeRandom, [0.6, 1.4]);
        x += step;
        const j = Math.max(0, Math.min(ys.length - 1, Math.round((x + 10 * k) / dx)));
        const y = ys[j]!;
        if (y < treeLine) continue;
        (count % 3 === 2 ? dark : lit).push(crown(trees.crowns, x, y + size * 0.35, size * between(shapeRandom, [0.75, 1.25]), shapeRandom));
        count++;
      }
      used.add('forest');
      if (lit.length > 0) shapes.push({ d: lit.join(''), fill: name('forest', 'a') });
      if (dark.length > 0) shapes.push({ d: dark.join(''), fill: name('forest', 'b') });
    }
    // A live volcano (on volcanic worlds, and the lava world's cones): its rim lit from inside, lava thrown up, flows
    // down its flanks (fresh ones glowing, old ones a dark crust); its smoke a plume of its own (lib/plumes.ts), the
    // crater's light on it (no glow of its own in the air: the owner's, a shape of light there looked a blob).
    const active = env.biome === 'volcanic' || plan.lava;
    if (profile.vent && active) {
      const cx = profile.vent.u * 1920 * k;
      const at = (x: number) => ys[Math.max(0, Math.min(ys.length - 1, Math.round((x + 10 * k) / dx)))]!;
      const cy = at(cx);
      const cw = Math.max(6 * k, profile.vent.w * 1920 * k);
      const lava = variant === 'lava' ? 1.6 : 1;
      // How hard it blows (a lava world's cones the livelier), and its own number.
      const power = Math.min(1, shapeRandom() * (variant === 'lava' ? 1.3 : 1));
      const own = Math.floor(shapeRandom() * 1e6);
      // The rim, lit from inside.
      const rim: string[] = [];
      for (let x = cx - cw * 1.1; x <= cx + cw * 1.1; x += dx) rim.push(`${f(x)},${f(at(x) + 0.6 * k)}`);
      shapes.push({ d: `M${rim.join('L')}`, stroke: 'ember', width: 1.6 * k, opacity: 0.9, night: true });
      // Lava thrown up over the crater.
      const spatter: string[] = [];
      for (let i = 0; i < 7; i++) spatter.push(circle(cx + (shapeRandom() - 0.5) * cw * 1.4, cy - shapeRandom() * cw * 1.3, between(shapeRandom, [0.6, 1.4]) * k));
      shapes.push({ d: spatter.join(''), fill: 'lava', night: true, className: 'scene-pulse' });
      // Flows: from the rim, down and away, wider as they go, splitting now and then; old ones dark.
      const flow = (x0: number, dir: number, length: number, width: number): string => {
        const left: [number, number][] = [];
        const right: [number, number][] = [];
        let x = x0;
        let y = at(x0) + 1;
        const steps = 10;
        for (let i = 0; i <= steps; i++) {
          const t = i / steps;
          const w = width * (0.4 + 0.9 * t) * between(shapeRandom, [0.8, 1.2]);
          left.push([x - w / 2, y]);
          right.push([x + w / 2, y]);
          x += dir * between(shapeRandom, [0.5, 3]) * k + (shapeRandom() - 0.5) * 2 * k;
          y += length / steps;
        }
        return `M${[...left, ...right.reverse()].map(([px, py]) => `${f(px)},${f(py)}`).join('L')}Z`;
      };
      const length = Math.min(reliefPx * 0.9, (foot - cy) * 0.8);
      const fresh: string[] = [];
      const old: string[] = [];
      // As wide as a flow tens of metres across looks from here, and never thinner than a few pixels.
      const wide = Math.max(3, (60 / (distance * 1000)) * focal) * k;
      for (let i = 0; i < Math.round((2 + shapeRandom() * 2) * lava); i++) fresh.push(flow(cx + (shapeRandom() - 0.5) * cw * 1.6, shapeRandom() < 0.5 ? -1 : 1, length * between(shapeRandom, [0.55, 1]), wide * between(shapeRandom, [0.8, 1.5])));
      for (let i = 0; i < 3; i++) old.push(flow(cx + (shapeRandom() - 0.5) * cw * 2, shapeRandom() < 0.5 ? -1 : 1, length * between(shapeRandom, [0.6, 1]), wide * between(shapeRandom, [1.2, 2.2])));
      shapes.push({ d: old.join(''), fill: `r${slot}k` as LitSlot, opacity: 0.55, clip: body });
      shapes.push({ d: fresh.join(''), fill: 'lava', halo: false, opacity: 0.25, width: 3 * k, stroke: 'lava', night: true, clip: body });
      shapes.push({ d: fresh.join(''), fill: 'lava', night: true, clip: body, className: 'scene-pulse' });
      plumes.push({ kind: 'ash', x: cx, y: cy, w: cw, range: index, distance, perKm: focal / distance, power, seed: own });
    }
    // A lava world's other slopes: rivers of lava down the gullies to the foot, winding round the slope's folds and
    // wider as they slow, between banks of dark crust, their core brightest on the near hills; each spread at the
    // foot into a lobe where the slope eases. Clockwise, as shapes merged into one path must be (shapes.ts).
    if (plan.lava && plan.form !== 'volcano') {
      const crust: string[] = [];
      const rivers: string[] = [];
      const cores: string[] = [];
      // From its gullies, and from springs of lava anywhere along it.
      const sources = [...faces.gullies.filter(() => shapeRandom() > 0.35).map((g) => g[0]!), ...Array.from({ length: 2 + Math.floor(shapeRandom() * 2) }, () => skyline[Math.floor(shapeRandom() * skyline.length)]!)];
      const near = plan.place === 'near';
      for (const [x0, y0] of sources) {
        const width = (near ? 11 : 5) * k * between(shapeRandom, [0.75, 1.25]);
        const swing = width * between(shapeRandom, [0.4, 1.2]);
        const phase = shapeRandom() * 6.28;
        const turns = between(shapeRandom, [0.7, 1.8]);
        const mid: { x: number; y: number; w: number }[] = [];
        for (let i = 0; i <= 16; i++) {
          const t = i / 16;
          mid.push({ x: x0 + swing * Math.sqrt(t) * Math.sin(phase + turns * Math.PI * t), y: y0 + (foot - y0) * t, w: width * (0.45 + 0.85 * t) * between(shapeRandom, [0.88, 1.12]) });
        }
        const strip = (scale: number) => {
          const right = mid.map((p) => `${f(p.x + (p.w * scale) / 2)},${f(p.y)}`);
          const left = mid.map((p) => `${f(p.x - (p.w * scale) / 2)},${f(p.y)}`).reverse();
          return `M${[...right, ...left].join('L')}Z`;
        };
        const end = mid[mid.length - 1]!;
        const lobe = between(shapeRandom, [1.6, 2.6]);
        crust.push(strip(1.9), ellipse(end.x, foot, end.w * lobe * 1.25, end.w * 0.75));
        rivers.push(strip(1), ellipse(end.x, foot, end.w * lobe, end.w * 0.5));
        if (near) cores.push(strip(0.34));
      }
      if (rivers.length > 0) {
        shapes.push({ d: crust.join(''), fill: `r${slot}k` as LitSlot, opacity: 0.6, clip: body });
        shapes.push({ d: rivers.join(''), stroke: 'lava', width: 8 * k, opacity: 0.25, night: true, clip: body });
        shapes.push({ d: rivers.join(''), fill: 'lava', night: true, clip: body });
        if (cores.length > 0) shapes.push({ d: cores.join(''), fill: 'ember', opacity: 0.8, night: true, clip: body });
      }
    }
    // Still water lying on the land, the sky in it.
    if (plan.pools) {
      const pools: string[] = [];
      for (let i = 0; i < 4 + Math.floor(shapeRandom() * 5); i++) {
        const x = shapeRandom() * visible;
        const j = Math.max(0, Math.min(ys.length - 1, Math.round((x + 10 * k) / dx)));
        const y = ys[j]! + between(shapeRandom, [4, plan.place === 'near' ? 60 : 24]) * k;
        const w = between(shapeRandom, [20, 90]) * k * (plan.place === 'near' ? 1.4 : 0.7);
        pools.push(ellipse(x, y, w, Math.max(1.2 * k, w * 0.06)));
      }
      shapes.push({ d: pools.join(''), fill: 'sky', opacity: 0.85, clip: body });
      shapes.push({ d: pools.join(''), stroke: `r${slot}k` as LitSlot, width: 0.8 * k, opacity: 0.35, clip: body });
    }
    // Steam over hot springs and geysers (plumes of their own, lib/plumes.ts).
    if (env.biome === 'geothermal' && plan.place !== 'far') {
      const count = variant === 'geysers' ? 5 : 3;
      for (let i = 0; i < count; i++) {
        const x = shapeRandom() * visible;
        const j = Math.max(0, Math.min(ys.length - 1, Math.round((x + 10 * k) / dx)));
        const y = ys[j]! + between(shapeRandom, [2, 14]) * k;
        // A spring's vent a few metres across, a geyser's crater wider; never under a few pixels.
        const power = between(shapeRandom, variant === 'geysers' ? [0.5, 1] : [0.15, 0.6]);
        const w = Math.max(3 * k, ((4 + 10 * power) / (distance * 1000)) * focal);
        plumes.push({ kind: 'steam', x, y, w, range: index, distance, perKm: focal / distance, power, seed: Math.floor(shapeRandom() * 1e6) });
      }
    }
    // Crystal glowing faintly from inside at night.
    if (env.biome === 'crystal' && (plan.form === 'shards' || plan.form === 'mesa')) shapes.push({ d: faces.d, fill: 'crystal', opacity: 0.3, night: true, clip: body });
    // The colours.
    for (const c of used) {
      const color = c === 'forest' ? cover.forest : c === 'grass' ? cover.grass : c === 'soil' ? cover.soil : c === 'rock' ? cover.rock : cover.snow;
      palette[name(c, 'a')] = color;
      palette[name(c, 'b')] = color;
    }
    const lowest = palette[name(zones[0]!.cover, 'a')]!;
    palette[`r${slot}k` as LitSlot] = { r: lowest.r * 0.58, g: lowest.g * 0.58, b: lowest.b * 0.6 };
    ranges.push({ form: plan.form, place: plan.place, distance, air: 1 - Math.exp(-distance / 25), steep: STEEP[plan.form], elevation: highest, skyline, zones, shapes });
  });

  // Mist in the valleys between each range and the one in front of it: thickest down where the nearer one rises.
  const meanY = (r: Range) => r.skyline.reduce((s, [, y]) => s + y, 0) / r.skyline.length;
  if (mist > 0.05) {
    ranges.forEach((range, i) => {
      if (range.place === 'near' || range.form === 'isles' || range.form === 'headland') return;
      const next = ranges[i + 1];
      const to = next ? meanY(next) + 6 * k : base;
      const from = Math.min(meanY(range), to - 10 * k);
      range.shapes.push({ d: range.shapes[0]!.d, fill: 'haze', fade: [from, to], opacity: Math.min(0.7, mist) });
    });
  }

  // A flooded salt flat: a sheet of water to the horizon, the sky and the mountains in it, upside down.
  if (variant === 'mirror') {
    const far = ranges.find((r) => r.place === 'far');
    for (const r of ranges.filter((x) => x.form === 'flats')) {
      const body = r.shapes[0]!.d;
      r.shapes.push({ d: body, fill: 'sky', opacity: 0.55 });
      if (far) {
        const flipped = far.shapes[0]!.d.replace(/(-?[\d.]+),(-?[\d.]+)/g, (_, x: string, y: string) => `${x},${f(2 * horizon - Number(y))}`);
        r.shapes.push({ d: flipped, fill: far.shapes[0]!.fill, opacity: 0.3, clip: body });
      }
    }
  }

  const near = ranges.length > 0 && ranges[ranges.length - 1]!.place === 'near' ? ranges[ranges.length - 1]! : null;
  const nearRidge: HillPoint[] = near
    ? near.skyline.filter((_, j) => j % 2 === 0).map(([x, y]) => ({ x: (x / input.width) * 100, y: (y / H) * 100 }))
    : [{ x: 0, y: (horizon / H) * 100 }, { x: 100, y: (horizon / H) * 100 }];
  return {
    horizon,
    ranges,
    far: ranges.filter((r) => r !== near).flatMap((r) => r.shapes),
    near: near ? near.shapes : [],
    nearRidge,
    palette,
    plumes,
    cover,
  };
}
