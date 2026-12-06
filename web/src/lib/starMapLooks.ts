// What each body of the star system map looks like (lib/glMap.ts draws it): flat tones with crisp edges, as the game's
// sky draws its bodies, from what the body is and its seed, never from pictures. A star by its kind and heat; the gate's
// world by its land, seas, ice and clouds; the gas giant it goes round with the very bands, storm and rings its sky shows;
// a neighbour in the colour and the air its disc has there (shared sky.ts `neighbourLook`); a moon by its ground; the Solar
// System's worlds as they are known. No contour lines, no marbling: patches are one tone over another, bands and cloud
// streaks straight along their world's turn. Pure, tested (test/starMap.test.ts).
import { averageColor, biomeColors, normalizedGases, seededRandom, surfaceTemperature, withSeason, EARTH_GATE_LONGITUDE, GIANT_COLORS, RING_COLORS, type Biome, type BodyAir, type Environment, type Rgb, type Star, type SystemBodies, type SystemBody } from '@stargate/shared';
import { edgeColors } from './blackHole.ts';
import { mixRgb } from './starMap.ts';

/** A colour, 0 to 1 a channel. */
export type C3 = [number, number, number];
const c3 = (c: Rgb): C3 => [c.r / 255, c.g / 255, c.b / 255];
const hex = (s: string): Rgb => {
  const n = parseInt(s.replace('#', ''), 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
};
const WHITE: Rgb = { r: 255, g: 255, b: 255 };
const BLACK: Rgb = { r: 0, g: 0, b: 0 };
const tone = (c: Rgb, k: number): Rgb => (k >= 0 ? mixRgb(c, WHITE, k) : mixRgb(c, BLACK, -k));
const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

// ------------------------------------------------------------------------------------------ stars

/** A star's colour by its heat (K): its class's, as people name them (a yellow G, an orange K, a red dwarf). */
const HEAT: [number, string][] = [
  [300, '5a2838'],
  [700, '8c3440'],
  [1300, 'b8443a'],
  [2000, 'd9502f'],
  [2700, 'f0602f'],
  [3500, 'ff7c3c'],
  [4100, 'ff9c50'],
  [4800, 'ffb968'],
  [5400, 'ffd284'],
  [5900, 'ffe4a0'],
  [6600, 'fff3d2'],
  [7800, 'f6f7fb'],
  [9500, 'd3e2ff'],
  [14000, 'b4ceff'],
  [30000, '9cbcff'],
  [90000, 'a8b8ff'],
];
export function heatColor(kelvin: number): Rgb {
  const t = clamp(kelvin, HEAT[0]![0], HEAT[HEAT.length - 1]![0]);
  for (let i = 1; i < HEAT.length; i++) {
    const [a, from] = HEAT[i - 1]!;
    const [b, to] = HEAT[i]!;
    if (t <= b) return mixRgb(hex(from), hex(to), Math.log(t / a) / Math.log(b / a));
  }
  return hex(HEAT[HEAT.length - 1]![1]);
}

export type StarLook = {
  kind: Star['kind'];
  /** Its face in its middle and at its edge, and the light round it. */
  core: C3;
  limb: C3;
  glow: C3;
  /** How strong the light round it, and how far it reaches (its radii past its edge). */
  shine: number;
  reach: number;
  /** Its face: dark spots, big pale cells (a swollen star's), bands (a brown dwarf's): how much of each, 0 to 1. */
  spots: number;
  cells: number;
  bands: number;
  /** A black hole's disc by heat, or none (a quiet one's thin ring of bent light). */
  disc: { hot: C3; mid: C3; cool: C3 } | null;
  seed: number;
};

export function starLook(star: Star, seed: number): StarLook {
  // (A swollen star is cooler than a dwarf of the same colour.)
  const swollen = star.kind === 'giant' || star.kind === 'supergiant';
  const color = heatColor(swollen && star.temperature < 5600 ? star.temperature - 500 : star.temperature || 6000);
  const random = seededRandom(seed, 900 + star.id.length + star.id.charCodeAt(star.id.length - 1));
  const own = Math.round(random() * 997);
  const base = { kind: star.kind, spots: 0, cells: 0, bands: 0, disc: null, seed: own };
  // (A cool star's middle pales towards a warm light, a hot one's towards white.)
  const pale = star.temperature < 6300 ? hex('fff0c8') : WHITE;
  const face = (core: number, limb: number, shine: number, reach: number) => ({ core: c3(mixRgb(color, pale, core)), limb: c3(tone(color, limb)), glow: c3(color), shine, reach });
  switch (star.kind) {
    case 'black hole': {
      const { hot, mid, cool } = edgeColors(heatColor(Math.max(6000, star.temperature)));
      return { ...base, core: [0, 0, 0], limb: [0, 0, 0], glow: star.disc ? c3(mid) : [0.6, 0.68, 0.85], shine: star.disc ? 0.22 : 0.05, reach: 5, disc: star.disc ? { hot: c3(hot), mid: c3(mid), cool: c3(cool) } : null };
    }
    case 'neutron star':
    case 'pulsar':
    case 'magnetar':
      return { ...base, core: [1, 1, 1], limb: [0.84, 0.91, 1], glow: star.kind === 'magnetar' ? [0.68, 0.6, 1] : [0.62, 0.78, 1], shine: 0.62, reach: 6 };
    case 'white dwarf':
      return { ...base, ...face(0.75, 0.35, 0.75, 4.5) };
    case 'brown dwarf':
      return { ...base, ...face(0.08, -0.35, 0.22, 1.6), bands: 1 };
    case 'giant':
      return { ...base, ...face(star.temperature < 4600 ? 0.22 : 0.36, -0.06, 0.42, 1.15), cells: 0.5 };
    case 'supergiant':
      return { ...base, ...face(star.temperature < 4600 ? 0.18 : 0.36, star.temperature < 4600 ? -0.12 : -0.08, 0.42, 1), cells: star.temperature > 10_000 ? 0.12 : 0.7 };
    case 'wolf-rayet':
      return { ...base, ...face(0.8, 0.45, 0.75, 4.2) };
    default:
      // The cool ones spotted, by their storms (stars.ts `activity`); the hotter, the cleaner and the brighter.
      return { ...base, ...face(0.62, 0.02, star.temperature > 9000 ? 0.66 : 0.52, star.temperature < 3900 ? 1.7 : 2.3), spots: star.temperature < 6700 ? clamp(0.26 * Math.sqrt(star.activity) * (star.temperature < 3900 ? 1.3 : 1), 0.05, 1) : 0 };
  }
}

// ------------------------------------------------------------------------------------------ worlds

export type Band = { from: number; color: C3 };

export type WorldLook = {
  /** Ground with features, or a giant's bands, or a thick haze's smooth face. */
  mode: 'ground' | 'bands' | 'haze';
  ground: C3;
  /** Patches of another tone: their share of the ground, how fine they are. */
  second: C3;
  patches: number;
  grain: number;
  /** The seas (their share of the world), the ice at its poles (from which sine of latitude, 1: none), the clouds' cover. */
  sea: C3;
  seas: number;
  cap: C3;
  caps: [number, number];
  cloud: C3;
  clouds: number;
  /** How cratered, 0 to 1. */
  craters: number;
  /** The air's rim: its colour and how high it shows (its radii); 0: none. */
  air: C3;
  height: number;
  /** Molten ground showing by night: its share. */
  lava: number;
  bands: Band[];
  /** Earth itself: its own land (lib/earthMap.ts), from the meridian its map body faces by (degrees east); null: another world. */
  earth: number | null;
  /** A giant's storm: the sine of its latitude, its half height and half width (radii); its colour. */
  spot: { lat: number; h: number; w: number; color: C3 } | null;
  rings: { inner: number; outer: number; color: C3; ringlets: { from: number; to: number; opacity: number; shade: number }[] } | null;
  seed: number;
};

const AIR: Record<BodyAir, { color: string; height: number }> = {
  none: { color: '000000', height: 0 },
  thin: { color: 'e0a47c', height: 0.022 },
  earthlike: { color: '86b8ff', height: 0.045 },
  thick: { color: 'f4e6bc', height: 0.05 },
  hazy: { color: 'f0a85c', height: 0.075 },
  giant: { color: 'efdcb8', height: 0.02 },
  'ice giant': { color: 'a4ecf4', height: 0.028 },
};

const PLAIN: Omit<WorldLook, 'mode' | 'ground' | 'second' | 'air' | 'height' | 'seed'> = {
  patches: 0,
  grain: 1.6,
  sea: c3(hex('1e4668')),
  seas: 0,
  cap: c3(hex('eef3f7')),
  caps: [1, 1],
  cloud: [0.97, 0.98, 1],
  clouds: 0,
  craters: 0,
  lava: 0,
  bands: [],
  earth: null,
  spot: null,
  rings: null,
};

/** A world's number, for its own patches. */
const seedOf = (id: string) => {
  let h = 2166136261;
  for (let i = 0; i < id.length; i++) h = Math.imul(h ^ id.charCodeAt(i), 16777619);
  return (h >>> 0) % 997;
};

function ringsOf(body: SystemBody): WorldLook['rings'] {
  const r = body.world?.rings;
  if (!r) return null;
  // (Dust's faint rings a little denser than they are, to be seen at all.)
  return { inner: r.inner, outer: r.outer, color: c3(hex(RING_COLORS[r.material].color)), ringlets: r.ringlets.slice(0, 8).map((l) => ({ ...l, opacity: l.opacity > 0.02 ? 0.28 + 0.72 * l.opacity : l.opacity })) };
}

/** How much of each biome's world is sea (one with water: `wet`). */
const SEAS: Partial<Record<Biome, number>> = {
  undersea: 0.93, beach: 0.74, jungle: 0.6, swamp: 0.62, forest: 0.58, plains: 0.52, taiga: 0.5, heath: 0.6, mediterranean: 0.56, savanna: 0.42, tundra: 0.45,
  geothermal: 0.5, lantern: 0.6, frond: 0.55, fungal: 0.5, floaters: 0.5, spires: 0.66, crystal: 0.2, volcanic: 0.22, desert: 0.06, saltflat: 0.1, rocky: 0.04, ice: 0.5,
};

/**
 * Where ice begins on a world with water (the sine of the latitude), by its mean warmth: 1, none on a hot one; -1, all
 * over: ice that comes nearer the equator than 25 degrees or so throws back so much light that it closes over (as Earth
 * did, 700 million years ago).
 */
export function iceFrom(celsius: number): number {
  if (celsius > 27) return 1;
  const from = 0.82 + (celsius - 10) * 0.0115 - Math.max(0, -5 - celsius) * 0.02;
  return from < 0.42 ? -1 : Math.min(0.985, from);
}

/** A world frozen over: ice of two tones, a little of its ground's colour in it, its seas under it, fewer clouds. */
const frozenOver = (look: WorldLook, ground: Rgb): WorldLook => ({ ...look, ground: c3(mixRgb(hex('ebf1f6'), ground, 0.1)), second: c3(mixRgb(hex('bdd0df'), ground, 0.14)), patches: 0.36, seas: 0, caps: [1, 1], clouds: look.clouds * 0.5 });

/** The gate's world: its land's own colours (shared palette.ts), its seas, its ice by its warmth, its clouds by its air. */
export function gateLook(env: Environment, seed: number, now: number): WorldLook {
  const season = withSeason(env, seed, now);
  const colors = biomeColors(season, seed);
  const land = averageColor(colors.front);
  const hills = averageColor(colors.mid);
  const air = env.atmosphere;
  const warmth = surfaceTemperature(env);
  const gases = normalizedGases(air);
  const airless = air.pressure < 0.003;
  const wet = !airless && gases.h2o > 0.0006 && air.pressure > 0.1;
  const random = seededRandom(seed, 910);
  const vary = 0.85 + 0.3 * random();
  const kind: BodyAir = airless ? 'none' : air.haze > 0.45 ? 'hazy' : air.pressure < 0.1 ? 'thin' : air.pressure > 8 ? 'thick' : 'earthlike';
  if (kind === 'hazy' || (kind === 'thick' && air.clouds > 0.85)) {
    const c = kind === 'hazy' ? hex('d89a54') : hex('eadcb6');
    return { ...PLAIN, mode: 'haze', ground: c3(c), second: c3(tone(c, -0.08)), air: c3(hex(AIR[kind].color)), height: AIR[kind].height, seed: seedOf(`gate${seed}`) };
  }
  // Every land is brighter from above than underfoot; its hills its second tone.
  const ground = tone(land, 0.1);
  const second = mixRgb(tone(hills, -0.06), land, 0.15);
  const frost = iceFrom(warmth);
  const dry = !wet && !airless && warmth < -20 ? 0.93 : 1;
  const look: WorldLook = {
    ...PLAIN,
    mode: 'ground',
    ground: c3(ground),
    second: c3(second),
    patches: 0.4,
    grain: 1.9,
    sea: c3(mixRgb(hex('1f4f7c'), averageColor(colors.front), 0.08)),
    seas: wet ? clamp((SEAS[env.biome] ?? (warmth > -5 && warmth < 60 ? 0.45 : 0.1)) * vary, 0, 0.95) : 0,
    cap: c3(wet ? hex('eef4f8') : hex('f0e6de')),
    caps: wet ? [clamp(frost + 0.03 * (random() - 0.5), 0, 1), clamp(frost - 0.04 * random(), 0, 1)] : [dry, Math.min(1, dry + 0.02)],
    clouds: airless || !wet ? 0 : clamp(air.clouds * 0.62, 0, 0.6),
    craters: airless ? 1 : air.pressure < 0.02 ? 0.5 : 0,
    air: c3(hex(AIR[kind].color)),
    height: AIR[kind].height,
    lava: env.biome === 'volcanic' ? 0.12 : 0,
    seed: seedOf(`gate${seed}`),
  };
  return wet && frost < 0 ? frozenOver(look, land) : look;
}

/** A giant's bands from one colour (its disc's in the gate's sky): belts and zones of its own widths, an ice giant's faint. */
function bandsFrom(color: Rgb, ice: boolean, random: () => number): Band[] {
  const count = ice ? 4 + Math.floor(random() * 3) : 8 + Math.floor(random() * 5);
  const out: Band[] = [];
  const warm = mixRgb(color, { r: 176, g: 108, b: 66 }, 0.35);
  let at = -1;
  let dark = random() < 0.5;
  for (let i = 0; i < count && at < 1; i++) {
    const k = random();
    const c = ice ? tone(color, dark ? -0.05 - 0.05 * k : 0.04 + 0.07 * k) : dark ? mixRgb(tone(color, -0.08), warm, 0.35 + 0.5 * k) : tone(color, 0.08 + 0.26 * k);
    out.push({ from: at, color: c3(c) });
    at += (2 / count) * (0.45 + 1.1 * random());
    dark = random() < 0.85 ? !dark : dark;
  }
  return out;
}

/** A planet or a moon that is neither the gate's world nor a real one. */
function neighbourFace(body: SystemBody, seed: number): WorldLook {
  const w = body.world!;
  const own = seedOf(body.id);
  const random = seededRandom(seed, 920 + own);
  const air = AIR[w.air];
  const base = { ...PLAIN, air: c3(hex(air.color)), height: air.height, seed: own, rings: ringsOf(body) };
  if (w.air === 'giant' || w.air === 'ice giant') {
    const ice = w.air === 'ice giant';
    const bands = bandsFrom(w.color, ice, random);
    const storm = random() < (ice ? 0.3 : 0.45);
    const lat = (random() < 0.6 ? -1 : 1) * (0.2 + 0.3 * random());
    return {
      ...base,
      mode: 'bands',
      ground: c3(w.color),
      second: c3(w.color),
      bands,
      spot: storm ? { lat, h: 0.05 + 0.05 * random(), w: 0.12 + 0.12 * random(), color: c3(ice ? tone(w.color, -0.3) : mixRgb(w.color, { r: 186, g: 84, b: 54 }, 0.65)) } : null,
    };
  }
  if (w.air === 'thick' || w.air === 'hazy') return { ...base, mode: 'haze', ground: c3(w.color), second: c3(tone(w.color, -0.07)) };
  const hot = w.temperature > 900;
  const ground = hot ? mixRgb(w.color, { r: 70, g: 54, b: 48 }, 0.6) : w.color;
  const moon = body.role === 'moon';
  const light = random() < 0.5;
  const cold = w.temperature < -30;
  const blue = w.air === 'earthlike';
  const frost = iceFrom(w.temperature);
  const look: WorldLook = {
    ...base,
    mode: 'ground',
    ground: c3(blue ? mixRgb(hex('a08c6c'), hex('7c8a5e'), random()) : ground),
    second: c3(tone(blue ? hex('8a7a62') : ground, light ? 0.14 : -0.2)),
    patches: body.surface === 'sulphur' ? 0.42 : body.surface === 'ice' ? 0.22 + 0.15 * random() : 0.25 + 0.25 * random(),
    grain: (moon ? 1.4 : 1.5) + 0.9 * random(),
    sea: c3(hex('2a5c8c')),
    seas: blue ? 0.3 + 0.45 * random() : 0,
    cap: c3(w.air === 'thin' ? hex('f2e8e0') : hex('eef3f7')),
    caps: blue ? [frost, frost - 0.02] : w.air === 'thin' && cold ? [0.9 + 0.05 * random(), 0.88 + 0.06 * random()] : [1, 1],
    clouds: blue ? 0.2 + 0.25 * random() : 0,
    craters: w.air === 'none' && body.surface !== 'sulphur' ? (body.surface === 'ice' ? 0.6 : 1) : w.air === 'thin' ? 0.3 : 0,
    lava: hot ? 0.2 : body.surface === 'sulphur' ? 0.03 : 0,
  };
  return blue && frost < 0 ? frozenOver(look, w.color) : look;
}

/** The gas giant the gate's world goes round, as its sky shows it: the same bands, storm and rings. */
function giantFace(body: SystemBody): WorldLook {
  const g = body.giant!;
  const kind: BodyAir = g.kind === 'ice' || g.kind === 'neptunian' ? 'ice giant' : 'giant';
  const spot = g.spot;
  return {
    ...PLAIN,
    mode: 'bands',
    ground: c3(body.world!.color),
    second: c3(body.world!.color),
    air: c3(hex(AIR[kind].color)),
    height: AIR[kind].height,
    // (Its bands run from its top down: a sine of latitude runs the other way.)
    bands: g.bands.map((b, i) => ({ from: -Math.min(1, g.bands[i + 1]?.from ?? 1), color: c3(hex(b.color)) })).reverse(),
    spot: spot ? { lat: -spot.y, h: spot.h, w: spot.w, color: c3(hex(g.spotColor ?? GIANT_COLORS[g.kind].spot ?? '#c0583a')) } : null,
    rings: ringsOf(body),
    seed: seedOf(body.id),
  };
}

/** The Solar System's worlds: what each is known for, in the same flat tones. */
const REAL: Record<string, Partial<Omit<WorldLook, 'bands'>> & { bands?: [number, string][]; color?: string; tone2?: string }> = {
  mercury: { tone2: '7d736b', patches: 0.35, grain: 2.4, craters: 1 },
  venus: { mode: 'haze', tone2: 'd9c08c' },
  earth: { earth: EARTH_GATE_LONGITUDE, color: '6f8a4c', tone2: 'cdb079', patches: 0, sea: c3(hex('24609c')), seas: 0, caps: [0.965, 1], clouds: 0.24, seed: 77 },
  mars: { tone2: '8a4a2c', patches: 0.36, grain: 1.7, caps: [0.965, 0.975], craters: 0.35 },
  jupiter: {
    mode: 'bands',
    bands: [[-1, 'a08c7c'], [-0.82, 'c9b59c'], [-0.62, 'b39474'], [-0.5, 'ecdfc6'], [-0.33, 'a9704c'], [-0.13, 'f1e7d2'], [0.1, 'b57c50'], [0.29, 'ecdcbe'], [0.44, 'c39c74'], [0.56, 'dfceae'], [0.74, 'b8a288'], [0.88, '97887c']],
    spot: { lat: -0.37, h: 0.085, w: 0.2, color: c3(hex('c25a3a')) },
  },
  saturn: { mode: 'bands', bands: [[-1, 'b6a26c'], [-0.8, 'd3bd84'], [-0.55, 'e0cb94'], [-0.3, 'd2ba80'], [-0.12, 'efdfb0'], [0.14, 'dcc68e'], [0.36, 'e6d39e'], [0.58, 'cfb980'], [0.8, 'bba876'], [0.93, 'a39a7c']] },
  uranus: { mode: 'bands', bands: [[-1, 'a9d6dc'], [-0.4, 'b4dde2'], [0.2, 'bde3e7'], [0.7, 'd0eef0']] },
  neptune: { mode: 'bands', bands: [[-1, '4a74c0'], [-0.6, '5684d0'], [-0.25, '6593dc'], [0.15, '5885d2'], [0.5, '6a98de'], [0.8, '4f7ac6']], spot: { lat: -0.34, h: 0.06, w: 0.16, color: c3(hex('35589c')) } },
  pluto: { tone2: 'efe2cc', patches: 0.3, grain: 1.1, craters: 0.3 },
  moon: { tone2: '6f6c69', patches: 0.3, grain: 1.5, craters: 1, seed: 412 },
  io: { tone2: 'c98a3c', patches: 0.4, grain: 2.4, craters: 0, lava: 0.02 },
  europa: { tone2: 'b4936e', patches: 0.2, grain: 2.6, craters: 0 },
  ganymede: { tone2: '786c60', patches: 0.42, grain: 1.8, craters: 0.6 },
  callisto: { tone2: 'a0968a', patches: 0.12, grain: 3, craters: 1 },
  titan: { mode: 'haze', tone2: 'c78838' },
  triton: { tone2: 'b0a6a4', patches: 0.4, grain: 1.6, craters: 0.1 },
  iapetus: { color: 'e4ddd0', tone2: '4a3c32', patches: 0.5, grain: 0.7, craters: 0.6 },
  charon: { tone2: '7c5c50', patches: 0.12, grain: 1, craters: 0.7 },
  enceladus: { tone2: 'd3dfe6', patches: 0.2, grain: 2, craters: 0.2 },
};

function realFace(body: SystemBody, seed: number): WorldLook {
  const base = neighbourFace(body, seed);
  const r = REAL[body.id];
  if (!r) return base;
  const { bands, color, tone2, ...rest } = r;
  const ground = color ? c3(hex(color)) : c3(body.world!.color);
  return { ...base, ground, second: tone2 ? c3(hex(tone2)) : base.second, ...rest, spot: rest.spot ?? null, bands: bands ? bands.map(([from, c]) => ({ from, color: c3(hex(c)) })) : [] };
}

/** What a planet or a moon looks like. */
export function worldLook(map: SystemBodies, body: SystemBody, now: number): WorldLook {
  if (body.name) return realFace(body, map.seed);
  if (body.gate) return gateLook(map.env, map.seed, now);
  return body.giant ? giantFace(body) : neighbourFace(body, map.seed);
}

/** The colour a body's orbit and name are drawn in: its own, light enough to read on the dark. */
export function markColor(map: SystemBodies, body: SystemBody): Rgb {
  if (body.star) return tone(heatColor(body.star.temperature || 9000), 0.15);
  const c = body.gate && !body.name ? averageColor(biomeColors(map.env, map.seed).front) : body.world!.color;
  const top = Math.max(c.r, c.g, c.b, 1);
  return tone({ r: (c.r * 225) / top, g: (c.g * 225) / top, b: (c.b * 225) / top }, 0.12);
}
