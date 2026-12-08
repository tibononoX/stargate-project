// What the gate stands on, so it doesn't float over the landscape: a stone platform with steps down to
// the ground (a ramp), or the planet's ground itself, the bottom of the ring buried in it. Both rest on
// a stretch of near ground, the planet's ground colour from the gate's foot to the bottom of the screen.
// Drawn around the gate's real position on the page (`GateBox`), in the scene's pixels.
import { planetBody, ROCK_COLORS, rockOf, seededRandom, variantOf, type Biome, type Environment, type Rgb, type Rock, type Variant } from '@stargate/shared';
import { BAND, RADIUS } from './gate3d/layout.ts';
import { ridgeAt } from './landscape.ts';
import { SEA_REACH } from './sea.ts';
import { groundEdge as plainEdge, type PlumeSource } from './terrain.ts';
import { plumeHeight } from './plumes.ts';
import type { SpringSite } from './springs.ts';
import { rooted } from './sway.ts';
import type { Soil } from './groundCover.ts';
import {
  acacia, baobab, bigLeaves, brainCoral, branchCoral, broadleaf, cactus, cattail, circle, conifer, crystal, cypress, deadTree, ellipse, f, fern, kelp, lilyPad, log, nearBroadleaf, nearConifer,
  nearDeadTree, nearPalm, olive, palm, pebble, pebbles as pebbleCluster, poly, reeds, shrub, spire, stalagmite, stone, termiteMound, tuft, umbrellaPine, type NearTree, type ShrubKind,
} from './shapes.ts';
import type { GlowSlot, LitSlot, Shape } from './scene.ts';
import { bandedSpire, floater, flowers as blooms, geyserJet, hoodoo } from './flora.ts';
import { glowStep, glowSteps } from './glowSteps.ts';
import { groundLava, layLava, lavaShapes, onLava, type LavaField } from './lava.ts';
import { caveCloseness } from './realms.ts';
import { barrel, brackets, fan, fiddlehead, frond, lanternStalk, mergeParts, mushroom, mushroomCluster, mycelium, pitcher, prototaxites, puffball, tubes, type Parts } from './alien.ts';

type LitSlotName = LitSlot;

export type GateBox = {
  /** Centre of the gate, px. */
  cx: number;
  /** Top of the gate art (800 × 800 viewBox), px. */
  top: number;
  /** Its width and height, px. */
  size: number;
  /** How much further down than GROUND_LINE the ground cuts it, in gate sizes: our own gate stands higher (lib/gate3d/layout.ts RAISED). */
  raised?: number;
};

/** Where water can stand on the near ground: its top edge and the platform's footprint (lib/puddles.ts); `standing`: the share of it always under water (an ice cave's meltwater). */
export type PuddleSite = { edge: [number, number][]; keepOut: { cx: number; halfWidth: number; bottom: number } | null; standing?: number };

export type MountGeometry = {
  /** The near ground, as a clip-path polygon (filled with the planet's ground colour). */
  ground: string;
  /** Patches of moss, lichen, silt or earth on it (lib/groundCover.ts; the graphics card's alone). */
  soils: Soil[];
  /** What lies flat on it: pebbles, flowers, cracks (under its water and its snow). */
  flat: Shape[];
  /** Platform, steps, rims, tufts, drawn in front of the gate's foot. */
  shapes: Shape[];
  /** What lies behind the ring's plane (the platform's top behind it), drawn behind the gate. */
  behind: Shape[];
  /** Drawn in front of the gate (both mounts hide the ring's foot). */
  inFront: boolean;
  /** The level where the ring meets it, px. */
  cut: number;
  /** Where puddles form when it rains (their shapes: lib/puddles.ts, from the ground's own relief). */
  puddles: PuddleSite;
  /** A lava world's lava on it (lib/lava.ts), what keeps off it asks where. */
  lava?: LavaField | null;
  /** Steam from the vents and pools round it (lib/plumes.ts; the graphics card's alone), drawn over its shapes. */
  plumes: PlumeSource[];
  /**
   * Hot springs on its ground (lib/springs.ts; the graphics card's alone): drawn after `at` of its shapes (the ground's
   * patches), before what stands on it; `life` whether something lives in them, else only minerals colour them.
   */
  springs: { site: SpringSite; life: boolean; at: number }[];
};

/** What the ground's details make besides their shapes: patches of soil, still water, steam, hot springs (where in the shapes), and whether life can be in them. */
type DetailsOut = { plumes: PlumeSource[]; springs: MountGeometry['springs']; soils: Soil[]; standing?: number; life: boolean };

/**
 * What stands in front of the gate and is drawn over all this (the DHD: lib/dhd/place.ts `dhdClear`), px: nothing lies between `foot`
 * and `bottom`, `x0` to `x1`; nothing nearer than `foot` rises before its `shape`.
 */
export type Clear = { x0: number; x1: number; foot: number; bottom: number; shape: { x: number; y: number; w: number; h: number } };
/** Whether what stands there, spreading `r` and `tall` px high, is in its way. */
const inClear = (c: Clear | undefined, x: number, y: number, r: number, tall = 0) => !!c && x > c.x0 - r && x < c.x1 + r && y > c.foot - 3 && y < Math.max(c.bottom, c.shape.y + c.shape.h + tall);
/** Whether something drawn there rises before it. */
function risesBefore(c: Clear, d: string): boolean {
  for (const m of d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)) {
    const [x, y] = [Number(m[1]) - c.shape.x, Number(m[2]) - c.shape.y];
    if (x > 0 && x < c.shape.w && y > 0 && y < c.shape.h) return true;
  }
  return false;
}

/** A number of its own (0 to 1) for a place: what is drawn there without taking from the random stream. */
const placeHash = (x: number, y: number) => {
  const v = Math.sin(x * 12.9898 + y * 78.233) * 43758.5453;
  return v - Math.floor(v);
};

/** The bottom of the ring in the gate art: its outer radius is 378 of 800, centred at 398. */
export const RING_BOTTOM = 776 / 800;
/**
 * Where the ground or the platform's top cuts the gate, from its top, in gate sizes: 58 % of the
 * ring's radius below its centre (the owner's ruler, 2026-12-03), hiding the bottom fifth of the ring.
 */
export const GROUND_LINE = (398 + 0.58 * 378) / 800;
/** Where that is on the screen, px. */
export const cutOf = (gate: GateBox) => gate.top + (GROUND_LINE + (gate.raised ?? 0)) * gate.size;

/** The ring's outer diameter, metres (the show's gate). */
export const RING_METRES = 6.7;
/** Where our own gate's two feet go into the ground, from x to x, px (the art's line goes right across). */
function feetOf(gate: GateBox): [number, number][] | null {
  if (gate.raised === undefined) return null;
  const m = (0.945 * gate.size) / RING_METRES;
  const deep = cutOf(gate) - gate.top - (398 / 800) * gate.size;
  const [inner, outer] = [BAND.opening, 1.01].map((r) => Math.sqrt(Math.max(0, (r * RADIUS * m) ** 2 - deep ** 2))) as [number, number];
  return [[gate.cx - outer, gate.cx - inner], [gate.cx + inner, gate.cx + outer]];
}

/**
 * The platform, in metres: a landing deep enough to step out of the gate, stairs at a comfortable rise and
 * going (about 17 cm by 30 cm), wide enough for a team abreast, and cheek walls along them.
 */
export const PLATFORM = { width: 7.6, height: 1.02, landing: 1.6, stairWidth: 4, rise: 0.17, tread: 0.3, wall: 0.35 };

/** Where the platform is seen from: a person's eyes (1.7 m above the ground), 12 m in front of the gate. */
export const VIEW = { eye: 1.7, distance: 12 };

/** Stone that suits the ground: sandstone on deserts, basalt on volcanic worlds... */
export const STONE: Record<Biome, string> = {
  desert: '#b59a6e',
  forest: '#8a877f',
  jungle: '#7f7f72',
  plains: '#8d8a82',
  ice: '#a9b4bf',
  beach: '#9a958a',
  volcanic: '#4a4440',
  rocky: '#857c70',
  crystal: '#857a92',
  swamp: '#6f6e62',
  savanna: '#a08668',
  taiga: '#8a8a86',
  tundra: '#8f9090',
  mediterranean: '#c4bba6',
  fungal: '#7a7068',
  frond: '#a89a86',
  lantern: '#5e6660',
  heath: '#8a8580',
  saltflat: '#c4bcae',
  geothermal: '#7e7a72',
  floaters: '#9a9488',
  spires: '#b0a088',
  undersea: '#8a8478',
  cavern: '#6e665c',
  icecave: '#7e8a92',
};

/** The stone of the platform and of loose rocks: the biome's, mostly the colour of the bedrock. */
export function stonePalette(biome: Biome, rock?: Rock): { stone: Rgb; stoneTop: Rgb; stoneDark: Rgb } {
  const rgb = (hex: string) => {
    const n = parseInt(hex.slice(1), 16);
    return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
  };
  const base = rgb(STONE[biome]);
  const bed = rock ? rgb(ROCK_COLORS[rock]) : base;
  const stone = { r: base.r + (bed.r - base.r) * 0.55, g: base.g + (bed.g - base.g) * 0.55, b: base.b + (bed.b - base.b) * 0.55 };
  const k = (f: number): Rgb => ({ r: Math.min(255, stone.r * f), g: Math.min(255, stone.g * f), b: Math.min(255, stone.b * f) });
  return { stone, stoneTop: k(1.22), stoneDark: k(0.62) };
}

/** The near ground's edge at `x`, between its points. */
function edgeAt(edge: [number, number][], x: number): number {
  for (let i = 1; i < edge.length; i++) {
    const [x1, y1] = edge[i]!;
    const [x0, y0] = edge[i - 1]!;
    if (x <= x1) return y0 + ((y1 - y0) * (x - x0)) / (x1 - x0 || 1);
  }
  return edge[edge.length - 1]![1];
}

/**
 * The near ground's top edge: level at `crest` within `flat` of the gate (under the ring or the
 * platform), easing to `far` by `spread`, and rolling gently beyond, in the seed's own way.
 */
function groundEdge(width: number, gate: GateBox, far: number, crest: number, flat: number, spread: number, random: () => number, seed: number) {
  const roll = seededRandom(seed, 21);
  const [p1, p2, p3] = [roll() * 6.28, roll() * 6.28, roll() * 6.28];
  const amp = gate.size * (0.02 + roll() * 0.03);
  const points: [number, number][] = [];
  const step = Math.max(8, width / 80);
  for (let x = 0; x <= width + step; x += step) {
    const off = Math.max(0, Math.abs(x - gate.cx) - flat);
    const t = Math.min(1, off / (spread - flat));
    const bell = (Math.cos(Math.PI * t) + 1) / 2;
    const away = Math.min(1, off / (0.4 * gate.size));
    const rolling = amp * away * (0.55 * Math.sin(x / (0.9 * gate.size) + p1) + 0.3 * Math.sin(x / (0.41 * gate.size) + p2) + 0.15 * Math.sin(x / (0.17 * gate.size) + p3));
    points.push([Math.min(x, width), far - (far - crest) * bell + rolling + (random() - 0.5) * gate.size * 0.004]);
  }
  return points;
}

/**
 * What lies on the ground the gate stands on, from its edge to the bottom of the screen, nearer things
 * bigger: grass, flowers and bushes where plants grow, stones and pebbles, snow and ice, crystals, reeds
 * and puddles, shells and driftwood on a beach. `keepOut`: the platform's footprint (nothing grows on the stairs).
 */
/**
 * The grass along the gate's foot, by seed, so it differs from planet to planet: how tall it grows and how
 * unevenly, how thick it stands (one tuft here and there, or a sward), whether it grows in clumps with bare
 * ground between, how far it strays off the line, and the way the wind combs it. Its own random streams:
 * nothing else near the gate changes with it.
 */
export function grassLine(seed: number, biome?: Biome) {
  const traits = seededRandom(seed, 22);
  // Dry ground grows less of it, and shorter.
  const dry = biome === 'desert' || biome === 'rocky' || biome === 'tundra' ? 0.5 : 1;
  const height = (0.55 + traits() * 1.1) * (dry < 1 ? 0.8 : 1); // times the usual height
  const uneven = 0.2 + traits() * 0.9; // spread of heights
  const thick = (0.15 + traits() * 0.85) * dry; // share of the line's points with a tuft
  const extra = traits() < 0.35 ? 1 + Math.floor(traits() * 2) : 0; // more tufts crowded round each one
  const clumps = traits() < 0.55 ? 2 + traits() * 6 : 0; // clumps along the line (0: an even line)
  const phase = traits() * 10;
  const scatter = 4 + traits() * 22; // px off the line, either way
  const depth = traits() * 10; // px down into the ground in front
  const wind = traits() < 0.5 ? (traits() - 0.5) * 1.6 : 0;
  const random = seededRandom(seed, 23);
  const draw = (points: [number, number][], every: number, h: number) => {
    let d = '';
    points.forEach(([x, y], i) => {
      if (i % every !== 0) return;
      // Clumps: thick where a slow wave along the line is high, bare where it is low.
      const wave = clumps ? 0.5 + 0.5 * Math.sin((x / 1000) * clumps * Math.PI + phase) * Math.sin((x / 1000) * clumps * 2.3 + phase * 1.7) : 0.5;
      if (random() > thick * (clumps ? wave * 1.8 : 1)) return;
      for (let j = 0; j <= extra; j++) {
        const th = h * height * Math.max(0.25, 1 + (random() - 0.5) * 2 * uneven) * (clumps ? 0.6 + 0.6 * wave : 1);
        d += tuft(x + (random() - 0.5) * 2 * scatter, y + 1 + random() * depth * (j ? 1 : 0.4), th, random, wind);
      }
    });
    return d;
  };
  return { height, thick, clumps, scatter, wind, draw };
}

/** A flower or seed head of radius `r`, `up` px over the ground and `aside` of its foot, on a stalk too fine to draw: it sways as grass does. */
const headAt = (x: number, y: number, aside: number, up: number, r: number) => rooted('grass', x + aside, y, up + r, circle(x + aside, y - up, r));

/** Whether a desert grows column cacti (some do, some have only dry shrubs), the same everywhere on it. */
export const hasCacti = (seed: number) => seededRandom(seed, 50)() < 0.4;

/** Where solid things already stand on the near ground: each one's foot and how far it spreads (px). */
type Taken = { x: number; y: number; r: number }[];
/** Whether a solid thing at (x, y), spreading `r`, keeps clear of those already there (the ground seen foreshortened). */
const clearOf = (taken: Taken) => (x: number, y: number, r: number) => taken.every((o) => Math.abs(o.x - x) > (o.r + r) * 0.85 || Math.abs(o.y - y) > (o.r + r) * 0.3);

function groundDetails(
  seed: number,
  biome: Biome,
  bedrock: Rock,
  edge: [number, number][],
  view: { width: number; height: number },
  s: number,
  density: number,
  random: () => number,
  keepOut: (x: number, y: number) => boolean,
  variant?: Variant,
  lava: LavaField | null = null,
  taken: Taken = [],
  out: DetailsOut = { plumes: [], springs: [], soils: [], life: false },
  clear?: Clear,
): Shape[] {
  const k = s / 650;
  // `reach`: how far what stands there spreads from its foot, in its own sizes: it keeps that far off the lava.
  // Where something solid already stands (its foot, and how far it spreads): no other solid thing is put on top of it
  // or half behind it (the owner's rule, 2026-12-05); flat things (patches, ripples, cracks, grass) lie anywhere.
  const free = clearOf(taken);
  const beside = (x: number, y: number, d: number, room: number, r: number, solid: boolean) => {
    const [left, right] = [clear!.x0 - room - 2, clear!.x1 + room + 2];
    const [near, far] = x - left < right - x ? [left, right] : [right, left];
    for (let i = 0; i < 80; i++) {
      const from = i % 2 ? far : near;
      const to = from + (from === left ? -1 : 1) * Math.floor(i / 2) * 9 * Math.max(0.7, d);
      const low = Math.max(y, edgeAt(edge, to) + 4);
      if (!keepOut(to, low) && !onLava(lava, to, low, r) && (!solid || free(to, low, r))) return { x: to, y: low };
    }
    return { x: -200, y };
  };
  const places = (n: number, reach = 12, solid = true) => {
    const out: { x: number; y: number; d: number }[] = [];
    for (let i = 0; i < Math.round(n * 1.8 * density * (view.width / 1920 + 0.4)); i++) {
      const x = random() * view.width;
      const top = edgeAt(edge, x);
      const t = Math.pow(random(), 1.3);
      const y = top + 4 + t * Math.max(0, view.height - top - 4);
      const d = (0.7 + 2.3 * t) * k;
      if (keepOut(x, y) || onLava(lava, x, y, reach * d)) continue;
      if (solid && !free(x, y, reach * d)) continue;
      // Where the DHD stands: beside it instead, so nothing else of the ground changes (the random stream goes on as it did).
      // (A log lies further than it counts for.)
      const room = Math.max(reach, solid ? 45 : 12) * d;
      const at = inClear(clear, x, y, room, 70 * d) ? beside(x, y, d, room, reach * d, solid) : { x, y };
      if (solid) taken.push({ ...at, r: reach * d });
      out.push({ ...at, d });
    }
    return out;
  };
  // Each kind is split between tones, so no two neighbours look alike.
  const tones = (items: string[], fills: LitSlotName[]) => fills.map((fill, t) => ({ d: items.filter((_, i) => i % fills.length === t).join(''), fill }));
  const stoneTones: LitSlotName[] = ['stone', 'stoneDark', 'f2'];
  // Stones in ones, twos and threes, in the shape the bedrock breaks into.
  const group = (x: number, y: number, w: number, h: number) => {
    let d = '';
    const count = 1 + Math.floor(random() * 3);
    for (let i = 0; i < count; i++) d += stone(bedrock, x + (i ? (random() - 0.5) * w * 1.6 : 0), y + (i ? random() * h * 0.3 : 0), w * (i ? 0.4 + random() * 0.3 : 1), h * (i ? 0.5 + random() * 0.3 : 1), random);
    return d;
  };
  const stones = (n: number, fill: LitSlotName, size = 1) => tones(places(n, 20 * size).map((p) => group(p.x, p.y, 16 * p.d * size, 9 * p.d * size)), fill === 'stone' ? stoneTones : [fill, 'stoneDark']).map((sh) => ({ ...sh, cap: 14 * k }));
  // Patches of soil (the owner's request: no ovals): the ground's own (lib/groundCover.ts), as many as the ovals were and
  // about as wide. The random stream is drawn from as they were: nothing after them moves (`skipped`: what the water
  // and the snow are now).
  const skipped = (n: number): Shape[] => {
    for (const _ of places(n, 12, false)) random();
    return [];
  };
  const patches = (n: number, fill: LitSlotName, w: number, opacity = 0.7): Shape[] => {
    out.soils.push({ fill, size: w * k, share: Math.min(0.22, 0.03 + (n * w) / 4500), opacity });
    return skipped(n);
  };
  const flat = (shapes: Shape | Shape[]): Shape[] => (Array.isArray(shapes) ? shapes : [shapes]).map((sh) => ({ ...sh, flat: true }));
  const pebbles = (n: number, fill: LitSlotName) => flat(tones(places(n, 16, false).map((p) => pebbleCluster(p.x, p.y, 2.2 * p.d, random)), [fill, 'stone', 'stoneDark']));
  const grass = (n: number, fill: LitSlotName, h = 12) => tones(places(n, 12, false).map((p) => tuft(p.x, p.y, h * p.d, random)), [fill, fill === 'f1' ? 'f0' : 'f1']);
  const clumps = (n: number, fill: LitSlotName) => ({
    d: places(n, 12, false).map((p) => tuft(p.x - 6 * p.d, p.y, 10 * p.d, random) + tuft(p.x, p.y + p.d, 15 * p.d, random) + tuft(p.x + 6 * p.d, p.y, 9 * p.d, random)).join(''),
    fill,
  });
  // Shrubs of the forms the biome grows (shapes.ts `shrub`), each its own size and shape.
  const shrubForms: ShrubKind[] = (
    {
      desert: ['twiggy', 'twiggy', 'cushion', 'sprawl'],
      savanna: ['round', 'sprawl', 'twiggy'],
      mediterranean: ['cushion', 'round', 'sprawl', 'cushion'],
      tundra: ['cushion', 'sprawl', 'cushion'],
      taiga: ['round', 'cushion', 'sprawl'],
      heath: ['cushion', 'cushion', 'round', 'sprawl'],
      saltflat: ['twiggy', 'cushion'],
      geothermal: ['cushion', 'round'],
    } as Partial<Record<Biome, ShrubKind[]>>
  )[biome] ?? ['round', 'round', 'sprawl', 'cushion'];
  const bushes = (n: number, fill: LitSlotName) => ({
    d: places(n).map((p) => shrub(p.x, p.y, 16 * p.d, random, shrubForms[Math.floor(random() * shrubForms.length)])).join(''),
    fill,
    cap: 7 * k,
  });
  const flowers = (n: number) => flat({ d: places(n, 12, false).map((p) => circle(p.x, p.y - 3 * p.d, 1.6 * p.d)).join(''), fill: 'f1' as const });
  const all = (...groups: (Shape | Shape[])[]): Shape[] => groups.flat().filter((sh) => sh.d.length > 0);
  const logs = (n: number): Shape[] => {
    const list = places(n).map((p) => log(p.x, p.y, (50 + random() * 60) * p.d, (3 + random() * 2.5) * p.d, (random() - 0.5) * 4 * p.d));
    return [{ d: list.map((l) => l.body).join(''), fill: 'bark', cap: 8 * k }, { d: list.map((l) => l.furrows).join(''), stroke: 'bark2d', width: 1.3 * k, opacity: 0.7 }, { d: list.map((l) => l.face).join(''), fill: 'birch2', opacity: 0.5 }];
  };
  // `reach`: a solid thing's spread (it keeps clear of the others'); none: small or flat, it lies anywhere.
  const each = (n: number, draw: (p: { x: number; y: number; d: number }) => string, fill: LitSlotName, opacity?: number, reach?: number) => ({ d: places(n, reach ?? 12, reach !== undefined).map(draw).join(''), fill, opacity });
  // When each glowing plant lights up (glowSteps.ts): from a stream of its own.
  const steps = seededRandom(seed, 24);
  // Alien plants (alien.ts): their bodies in the given tones, their darker side, what glows of their own.
  const alien = (items: Parts[], body: LitSlotName[], shade: LitSlotName, glow?: GlowSlot, shadeStroke?: number): Shape[] => [
    ...tones(items.map((p) => p.body), body),
    shadeStroke ? { d: mergeParts(items).shade, stroke: shade, width: shadeStroke, opacity: 0.7 } : { d: mergeParts(items).shade, fill: shade, opacity: 0.85 },
    ...(glow ? glowSteps(items.map((p) => p.glow), { fill: glow }, steps) : []),
  ];
  const fronds = (items: ReturnType<typeof frond>[], width: number): Shape[] => [
    ...tones(items.map((p) => p.body), ['f0', 'f1']),
    { d: items.map((p) => p.ribs).join(''), stroke: 'f2', width: width * 0.8, opacity: 0.75 },
    ...glowSteps(items.map((p) => p.polyps), { fill: 'abyssal' }, steps),
  ];
  const lanterns = (items: Parts[], width: number): Shape[] => [
    { d: items.map((p) => p.body).join(''), stroke: 'f2', width },
    { d: items.map((p) => p.shade).join(''), fill: 'tree1' },
    ...glowSteps(items.map((p) => p.glow), { fill: 'lantern' }, steps),
  ];
  // Two more kinds of things, picked by the seed from the biome's own (`EXTRAS`): no two planets of a biome alike.
  const extras = (): Shape[] => {
    const pick = seededRandom(seed, 39);
    const pool = [...EXTRAS[biome]];
    const chosen: Extra[] = [];
    while (chosen.length < 2 && pool.length > 0) chosen.push(pool.splice(Math.floor(pick() * pool.length), 1)[0]!);
    return all(
      ...chosen.map((extra): Shape | Shape[] => {
        switch (extra) {
          case 'boulders':
            return stones(5, 'stone', 2.4);
          case 'logs':
            return logs(2);
          case 'flowers':
            return flat([each(26, (p) => blooms(p.x, p.y, 2 * p.d, random), 'bloom0'), each(18, (p) => blooms(p.x, p.y, 1.8 * p.d, random), 'bloom1')]);
          case 'mushrooms':
            return alien(places(10).map((p) => mushroom(p.x, p.y, 8 * p.d, random, random() < 0.5 ? 'dome' : 'parasol', 0)), ['stoneTop', 'bark'], 'stoneDark');
          case 'lilies':
            return each(12, (p) => lilyPad(p.x, p.y, 4 * p.d, random), 'f0');
          case 'cattails':
            return each(14, (p) => cattail(p.x, p.y, 20 * p.d, random), 'f2');
          case 'mounds':
            return each(3, (p) => termiteMound(p.x, p.y, 18 * p.d, random), 'f2', undefined, 10);
          case 'hoodoos':
            return each(4, (p) => hoodoo(p.x, p.y, 24 * p.d, random), 'stone', undefined, 10);
          case 'shards':
            return each(10, (p) => crystal(p.x, p.y, 10 * p.d, (random() - 0.5) * 0.6), 'stoneTop', undefined, 6);
          case 'vents': {
            // Under water, a jet's shimmer; on land, steam (plumes of their own, lib/plumes.ts) from a dark vent.
            if (biome === 'undersea' || biome === 'frond') return each(3, (p) => geyserJet(p.x, p.y, 30 * p.d, random), 'snow', 0.45);
            return each(3, (p) => {
              const power = 0.3 + random() * 0.5;
              out.plumes.push({ kind: 'steam', x: p.x, y: p.y, w: 4 * p.d, range: -1, distance: 0, perKm: (40 * p.d) / plumeHeight('steam', power), power, seed: Math.floor(random() * 1e6) });
              return ellipse(p.x, p.y, 2.6 * p.d, 0.9 * p.d);
            }, 'stoneDark', 0.8);
          }
          case 'shells':
            return flat(each(30, (p) => ellipse(p.x, p.y, 1.6 * p.d, 1 * p.d), 'stoneTop'));
          case 'drifts':
            // (The last snow: the snow lying on the ground is its own, lib/groundCover.ts.)
            return skipped(6);
          case 'deadwood':
            return { d: places(5).map((p) => deadTree(p.x, p.y, 18 * p.d, random)).join(''), stroke: 'bark', width: 1.6 * k };
          case 'ferns':
            return each(10, (p) => fern(p.x, p.y, 12 * p.d), 'plant');
          case 'shrubs':
            return bushes(10, 'f2');
        }
      }),
    );
  };
  const own = ((): Shape[] => {
  switch (biome) {
    case 'forest':
      // Temperate woodland floor: ferns, bramble and hazel bushes, moss on the stones, fallen branches.
      return all(
        logs(2),
        bushes(8, 'f2'),
        stones(10, 'stone'),
        each(18, (p) => fern(p.x, p.y, 14 * p.d), 'f0'),
        clumps(24, 'f0'),
        grass(50, 'f1'),
        flowers(12),
      );
    case 'jungle':
      // The understorey: banana and elephant-ear leaves, ferns, palms' young, bare earth between.
      return all(
        bushes(10, 'f2'),
        each(14, (p) => bigLeaves(p.x, p.y, 26 * p.d, random), 'f0'),
        each(20, (p) => fern(p.x, p.y, 16 * p.d), 'f1'),
        clumps(24, 'f0'),
        grass(30, 'f1', 16),
        stones(4, 'stone'),
      );
    case 'plains':
      return all(stones(8, 'stone'), clumps(26, 'f0'), grass(90, 'f1'), flowers(50));
    case 'swamp':
      // Black water (its still water in the ground's hollows: lib/puddles.ts) with lily pads, cattails and reeds.
      return all(
        skipped(10),
        each(14, (p) => lilyPad(p.x, p.y, 4 * p.d, random), 'f0'),
        each(16, (p) => cattail(p.x, p.y, 22 * p.d, random), 'bark'),
        { d: places(24, 12, false).map((p) => reeds(p.x, p.y, 18 * p.d, random)).join(''), stroke: 'f0', width: 1.4 * k },
        grass(30, 'f1'),
      );
    case 'desert': {
      // Rock and gravel; on some deserts column cacti, on others only dry shrubs.
      const cacti = hasCacti(seed);
      return all(stones(12, 'stone'), pebbles(30, 'f2'), grass(10, 'f2', 9), cacti ? each(3, (p) => cactus(p.x, p.y, 30 * p.d, random), 'plant') : [], bushes(cacti ? 2 : 5, 'f0'));
    }
    case 'beach': {
      // Dry sand: shells, pebbles, dune grass in clumps, driftwood and dried seaweed left by the tide.
      const driftwood = places(3).map((p) => {
        const w = (40 + random() * 50) * p.d;
        const tilt = (random() - 0.5) * 6 * p.d;
        return `M${f(p.x - w / 2)},${f(p.y - tilt)}Q${f(p.x)},${f(p.y - 4 * p.d)} ${f(p.x + w / 2)},${f(p.y + tilt)}`;
      });
      const weed = places(8, 12, false).map((p) => {
        const w = (12 + random() * 16) * p.d;
        return `M${f(p.x - w)},${f(p.y)}q${f(w / 2)},${f(-2 * p.d)} ${f(w)},0t${f(w)},0`;
      });
      return all(
        { d: driftwood.join(''), stroke: 'bark', width: 3.2 * k, opacity: 0.9 },
        flat({ d: weed.join(''), stroke: 'f0', width: 1.4 * k, opacity: 0.7 }),
        pebbles(14, 'f0'),
        clumps(18, 'f2'),
        grass(14, 'f2', 14),
        flat(tones(places(30, 12, false).map((p) => ellipse(p.x, p.y, 2.2 * p.d, 1.4 * p.d)), ['f1', 'stoneTop'])),
      );
    }
    case 'ice':
      // Wind-packed snow, blue ice, crevasses, rock sticking through.
      return all(
        patches(10, 'f1', 30, 0.8),
        flat({ d: places(5, 12, false).map((p) => `M${f(p.x - 30 * p.d)},${f(p.y)}l${f(14 * p.d)},${f(-1.5 * p.d)}l${f(18 * p.d)},${f(2 * p.d)}l${f(16 * p.d)},${f(-1 * p.d)}`).join(''), stroke: 'stoneDark', width: 1.6 * k, opacity: 0.55 }),
        stones(8, 'f2'),
        pebbles(14, 'f2'),
      );
    case 'volcanic': {
      if (variant === 'lava') {
        // A lava world: channels and pools of lava on the black ground (lib/lava.ts, laid out by buildMount), stones
        // and cinders between them, glowing cracks in the crust; nothing grows.
        const edgePath = `M${edge.map(([x, y]) => `${f(x)},${f(y)}`).join('L')}L${f(view.width + 50)},${f(view.height + 50)}L-50,${f(view.height + 50)}Z`;
        return all(
          lava ? lavaShapes(lava, { crust: 'f0', bank: 'f1', random: seededRandom(seed, 46), clip: edgePath }) : [],
          stones(14, 'stone'),
          pebbles(40, 'stoneDark'),
          glowSteps(places(10, 45, false).map((p) => { let d = `M${f(p.x)},${f(p.y)}`; for (let i = 0; i < 4; i++) d += `l${f((8 + random() * 22) * p.d)},${f((random() - 0.5) * 6 * p.d)}`; return d; }), { stroke: 'lava', width: 2 * k, opacity: 0.9 }, steps),
        );
      }
      // Lava rock and cinders; the first ferns on old flows.
      return all(stones(14, 'stone'), pebbles(40, 'stoneDark'), each(4, (p) => fern(p.x, p.y, 10 * p.d), 'plant'));
    }
    case 'rocky':
      return all(stones(18, 'stone'), pebbles(40, 'f2'), grass(14, 'f1', 9));
    case 'crystal':
      return all({ d: places(16).map((p) => crystal(p.x, p.y, 16 * p.d, (random() - 0.5) * 0.6)).join(''), fill: 'f0' }, pebbles(24, 'f2'));
    case 'undersea': {
      // The sea floor round the gate: rippled sand, stones and shells; on the shallows brain corals, sea fans, sponges
      // and sea grass; in a kelp forest the stalks' holdfasts and young kelp; in the deep only silt, stones and tube
      // worms whose mouths glow.
      const corals = (n: number) => {
        const list = places(n).map((p) => brainCoral(p.x, p.y, (12 + random() * 12) * p.d, random));
        return [
          tones(places(n).map((p) => branchCoral(p.x, p.y, (16 + random() * 12) * p.d, random)), ['bloom0', 'tree0']),
          tones(list.map((c) => c.body), ['tree1', 'tree0', 'bloom1']),
          { d: list.map((c) => c.light).join(''), fill: 'snow' as const, opacity: 0.18 },
        ];
      };
      const stalks = (n: number, h: number) => {
        const list = places(n).map((p) => kelp(p.x, p.y, h * p.d, random));
        return [{ d: list.map((c) => c.stipe).join(''), stroke: 'tree0' as const, width: 1.4 * k }, tones(list.map((c) => c.blades), ['tree0', 'tree1'])];
      };
      const ripples = { d: places(20, 12, false).map((p) => `M${f(p.x - 14 * p.d)},${f(p.y)}q${f(7 * p.d)},${f(-2 * p.d)} ${f(14 * p.d)},0q${f(7 * p.d)},${f(2 * p.d)} ${f(14 * p.d)},0`).join(''), stroke: 'f2' as const, width: 0.9 * k, opacity: 0.35 };
      if (variant === 'abyss')
        return all(patches(12, 'f0', 34, 0.5), ripples, stones(8, 'stone'), pebbles(20, 'f2'), alien(places(12).map((p) => tubes(p.x, p.y, 18 * p.d, random)), ['f0', 'f1'], 'f2', 'abyssal'));
      if (variant === 'kelp')
        return all(patches(10, 'f0', 34, 0.5), ripples, stones(10, 'stone'), pebbles(16, 'f2'), grass(30, 'tree1', 14), ...stalks(10, 60), each(24, (p) => ellipse(p.x, p.y, 1.6 * p.d, 1 * p.d), 'stoneTop'));
      return all(
        patches(10, 'f0', 34, 0.5),
        ripples,
        stones(8, 'stone'),
        pebbles(18, 'f2'),
        grass(40, 'plant', 10),
        ...corals(12),
        { d: places(8).map((p) => fan(p.x, p.y, 22 * p.d, random)).join(''), stroke: 'tree0', width: 1.4 * k, opacity: 0.9 },
        alien(places(6).map((p) => barrel(p.x, p.y, 18 * p.d, random)), ['f1'], 'f2', undefined, 1.2 * k),
        alien(places(8).map((p) => tubes(p.x, p.y, 16 * p.d, random)), ['tree1', 'f1'], 'f2', 'abyssal'),
        each(26, (p) => ellipse(p.x, p.y, 1.6 * p.d, 1 * p.d), 'stoneTop'),
      );
    }
    case 'cavern': {
      // A cave's floor: rubble and stalagmites; and what lights it: clusters of glowing crystals, luminous fungi, cracks
      // with magma in them, or in a shaft of daylight a little moss; in the dark, nothing more.
      const floor = all(patches(10, 'f0', 30, 0.55), stones(14, 'stone'), pebbles(30, 'f2'), each(12, (p) => stalagmite(p.x, p.y, 26 * p.d, random), 'stone', undefined, 6));
      if (variant === 'crystals') {
        const list = places(14).map((p) => crystal(p.x, p.y, 18 * p.d, (random() - 0.5) * 0.7));
        return all(floor, { d: list.join(''), fill: 'f1' }, glowSteps(list, { fill: 'crystal', opacity: 0.75 }, steps));
      }
      if (variant === 'fungi')
        return all(
          floor,
          glowSteps(places(8, 12, false).map((p) => mycelium(p.x, p.y, 30 * p.d, random)), { stroke: 'foxfire', width: 1 * k, opacity: 0.4 }, steps),
          alien(places(7).map((p) => mushroom(p.x, p.y, 12 * p.d, random, random() < 0.5 ? 'dome' : 'parasol')), ['f1', 'tree0'], 'f2', 'foxfire'),
          alien(places(18).map((p) => mushroomCluster(p.x, p.y, 12 * p.d, random)), ['f1', 'tree1'], 'f2', 'foxfire'),
        );
      if (variant === 'magma')
        return all(
          floor,
          glowSteps(places(12, 45, false).map((p) => { let d = `M${f(p.x)},${f(p.y)}`; for (let i = 0; i < 4; i++) d += `l${f((8 + random() * 22) * p.d)},${f((random() - 0.5) * 6 * p.d)}`; return d; }), { stroke: 'lava', width: 2 * k, opacity: 0.9 }, steps),
        );
      if (variant === 'shaft') return all(floor, patches(8, 'plant', 26, 0.5), grass(16, 'plant', 8));
      return floor;
    }
    case 'icecave': {
      // An ice cave's floor: ice, frost in patches, grit and stones the glacier carried, ice stalagmites; by a
      // fumarole's heat, meltwater and glowing cracks; under a moulin, the snow fallen in.
      const floor = all(patches(12, 'snow', 30, 0.35), patches(8, 'f2', 26, 0.4), stones(6, 'stone'), pebbles(20, 'f2'), each(12, (p) => stalagmite(p.x, p.y, 26 * p.d, random), 'f1', undefined, 6));
      if (variant === 'fumarole')
        return all(
          floor,
          // (Its meltwater stands in the floor's hollows: lib/groundCover.ts.)
          ...((out.standing = 0.05), [skipped(8)]),
          glowSteps(places(8, 45, false).map((p) => { let d = `M${f(p.x)},${f(p.y)}`; for (let i = 0; i < 4; i++) d += `l${f((8 + random() * 22) * p.d)},${f((random() - 0.5) * 6 * p.d)}`; return d; }), { stroke: 'lava', width: 2 * k, opacity: 0.9 }, steps),
        );
      if (variant === 'moulin') return all(floor, patches(6, 'snow', 50, 0.7));
      return floor;
    }
    case 'savanna':
      // Tall grass gone gold, red earth, termite mounds, kopje boulders, a thorn bush or two.
      return all(
        patches(6, 'f2', 40, 0.5),
        each(2, (p) => termiteMound(p.x, p.y, 34 * p.d, random), 'f2'),
        stones(5, 'stone', 1.5),
        bushes(4, 'plant'),
        clumps(30, 'f0'),
        grass(110, 'f1', 18),
      );
    case 'taiga':
      // Moss carpet, blueberry and lingonberry shrubs, lichen on granite, fallen trunks, spruce seedlings.
      return all(
        patches(14, 'f1', 36, 0.65),
        logs(3),
        stones(10, 'stone', 1.3),
        patches(8, 'f2', 8, 0.8),
        each(10, (p) => conifer(p.x, p.y, 22 * p.d, 0.7), 'tree0'),
        bushes(10, 'f0'),
        each(8, (p) => fern(p.x, p.y, 12 * p.d), 'f1'),
        grass(20, 'f1', 9),
      );
    case 'tundra': {
      // Lichen and moss in patches, cotton grass, dwarf shrubs turning russet, erratic boulders left by the
      // ice, frost-heaved polygons in the ground, the last snow.
      const net = places(6, 12, false).map((p) => {
        let d = '';
        for (let i = 0; i < 4; i++) d += `M${f(p.x + (i - 2) * 22 * p.d)},${f(p.y)}l${f((random() - 0.5) * 8 * p.d)},${f(5 * p.d)}l${f(20 * p.d)},${f((random() - 0.5) * 2 * p.d)}`;
        return d;
      });
      return all(
        skipped(6),
        patches(14, 'f2', 22, 0.7),
        patches(10, 'f1', 16, 0.55),
        flat({ d: net.join(''), stroke: 'f0', width: 1.2 * k, opacity: 0.45 }),
        stones(5, 'stone', 1.8),
        bushes(8, 'f2'),
        grass(40, 'f0', 10),
        each(30, (p) => headAt(p.x, p.y, (random() - 0.5) * 4 * p.d, 9 * p.d, 1.6 * p.d), 'snow'),
      );
    }
    case 'mediterranean':
      // Garrigue on limestone: maquis shrubs, lavender and rosemary, dry grass, pale stones.
      return all(
        stones(12, 'stone'),
        pebbles(20, 'f2'),
        bushes(14, 'f0'),
        each(16, (p) => tuft(p.x, p.y, 12 * p.d, random), 'plant'),
        each(40, (p) => headAt(p.x, p.y, (random() - 0.5) * 6 * p.d, (8 + random() * 5) * p.d, 1.4 * p.d), 'f1'),
        grass(30, 'f0', 9),
      );
    case 'fungal':
      // Humus felted with mycelium, its threads glowing; bell caps in clusters, puffballs, brackets,
      // boletes and parasols of their real size.
      return all(
        patches(14, 'f0', 34, 0.6),
        glowSteps(places(10, 12, false).map((p) => mycelium(p.x, p.y, 30 * p.d, random)), { stroke: 'foxfire', width: 1 * k, opacity: 0.4 }, steps),
        logs(2),
        stones(5, 'stone'),
        alien(places(5).map((p) => brackets(p.x, p.y, 18 * p.d, random)), ['f1'], 'f2', 'foxfire'),
        alien(places(7).map((p) => mushroom(p.x, p.y, 14 * p.d, random, random() < 0.5 ? 'dome' : 'parasol')), ['f1', 'tree0'], 'f2', 'foxfire'),
        alien(places(16).map((p) => puffball(p.x, p.y, 4 * p.d, random)), ['f1'], 'f2'),
        alien(places(22).map((p) => mushroomCluster(p.x, p.y, 14 * p.d, random)), ['f1', 'tree1'], 'f2', 'foxfire'),
      );
    case 'frond':
      // Silt, pebbles, young fronds, sea fans, sponges and clumps of tubes, their mouths glowing.
      return all(
        patches(10, 'f0', 30, 0.45),
        pebbles(18, 'f2'),
        { d: places(8).map((p) => fan(p.x, p.y, 22 * p.d, random)).join(''), stroke: 'f0', width: 1.4 * k, opacity: 0.9 },
        alien(places(6).map((p) => barrel(p.x, p.y, 18 * p.d, random)), ['f1'], 'f2', undefined, 1.2 * k),
        alien(places(10).map((p) => tubes(p.x, p.y, 20 * p.d, random)), ['f0', 'f1'], 'f2', 'abyssal'),
        fronds(places(14).map((p) => frond(p.x, p.y, 34 * p.d, random, (random() - 0.5) * 0.6)), 1.1 * k),
      );
    case 'lantern':
      // Black water glowing blue at its edges, pitcher plants with glowing lips, fiddleheads, reeds, small
      // lantern stalks.
      return all(
        skipped(10),
        glowSteps(places(8, 12, false).map((p) => { const w = (24 + random() * 30) * p.d; return `M${f(p.x - w)},${f(p.y)}Q${f(p.x)},${f(p.y + 4 * p.d)} ${f(p.x + w)},${f(p.y)}`; }), { stroke: 'abyssal', width: 1.3 * k, opacity: 0.7 }, steps),
        each(10, (p) => lilyPad(p.x, p.y, 4 * p.d, random), 'f0'),
        { d: places(20, 12, false).map((p) => reeds(p.x, p.y, 18 * p.d, random)).join(''), stroke: 'f0', width: 1.4 * k },
        { d: places(12, 12, false).map((p) => fiddlehead(p.x, p.y, 16 * p.d, random)).join(''), stroke: 'f0', width: 1.4 * k },
        alien(places(9).map((p) => pitcher(p.x, p.y, 22 * p.d, random)), ['f1'], 'f2', 'abyssal'),
        lanterns(places(6).map((p) => lanternStalk(p.x, p.y, 40 * p.d, random)), 1.6 * k),
      );
    case 'heath':
      // Heather in cushions, purple and brown, tough grass, granite stones, peat showing through.
      return all(
        patches(10, 'f2', 30, 0.6),
        stones(8, 'stone', 1.4),
        bushes(26, 'f0'),
        bushes(12, 'f1'),
        grass(30, 'f1', 9),
        each(30, (p) => headAt(p.x, p.y, (random() - 0.5) * 8 * p.d, (4 + random() * 4) * p.d, 1.2 * p.d), 'f0'),
      );
    case 'saltflat': {
      // A salt crust broken into polygons, ridged at their edges; a few stones blown out on it.
      const crust = places(16, 12, false).map((p) => {
        const r = 30 * p.d;
        let d = '';
        for (let i = 0; i < 6; i++) {
          const a0 = (i / 6) * Math.PI * 2 + random() * 0.3;
          const a1 = ((i + 1) / 6) * Math.PI * 2 + random() * 0.3;
          d += `M${f(p.x + Math.cos(a0) * r)},${f(p.y + Math.sin(a0) * r * 0.18)}L${f(p.x + Math.cos(a1) * r)},${f(p.y + Math.sin(a1) * r * 0.18)}`;
        }
        return d;
      });
      return all(flat({ d: crust.join(''), stroke: 'f2', width: 1.4 * k, opacity: 0.7 }), pebbles(8, 'f2'), stones(3, 'stone', 0.8));
    }
    case 'geothermal': {
      // Hot pools on pale sinter among coloured patches, tough grass and moss: the pools hot springs of their own
      // (lib/springs.ts, the owner's request: no plain ellipses), laid on the ground after its patches and before what
      // stands on it; steam over every third. (Their places drawn as the ellipses' were: nothing after them moves.)
      const ground = all(patches(8, 'f1', 36, 0.8), patches(8, 'f0', 26, 0.8));
      places(8, 12, false).forEach((p, i) => {
        const own = placeHash(p.x, p.y);
        out.springs.push({ site: { x: p.x, y: p.y, rx: 18 * p.d, ry: 2.6 * p.d, seed: Math.floor(own * 1e6) }, life: out.life, at: ground.length });
        const power = 0.1 + 0.25 * own;
        if (i % 3 === 0) out.plumes.push({ kind: 'steam', x: p.x, y: p.y, w: 14 * p.d, range: -1, distance: 0, perKm: ((18 + 22 * own) * p.d) / plumeHeight('steam', power), power, seed: Math.floor(own * 9973) });
      });
      return [...ground, ...all(stones(6, 'stone'), grass(24, 'f2', 9), bushes(6, 'f2'))];
    }
    case 'floaters':
      // A soft floor of moss and low leaves, young floaters still tied close to the ground.
      return all(
        patches(14, 'f0', 30, 0.55),
        grass(30, 'f1', 10),
        bushes(10, 'f0'),
        ...(() => {
          const young = places(10).map((p) => floater(p.x, p.y - 18 * p.d, 4.5 * p.d, random, 14 * p.d));
          return [{ d: young.map((y) => y.lines).join(''), stroke: 'f2' as const, width: 1 * k }, { d: young.map((y) => y.body).join(''), fill: 'tree1' as const, opacity: 0.9 }, ...glowSteps(young.map((y) => y.glow), { fill: 'abyssal', opacity: 0.6 }, steps)];
        })(),
        pebbles(10, 'f2'),
      );
    case 'spires':
      // Mineral sand, young spires and stumps of fallen ones, pebbles of their shells.
      return all(
        patches(10, 'f2', 30, 0.5),
        ...(() => {
          const young = places(14).map((p) => bandedSpire(p.x, p.y, 26 * p.d, random));
          return [{ d: young.map((y) => y.body).join(''), fill: 'f1' as const }, { d: young.map((y) => y.bands).join(''), stroke: 'f0' as const, width: 1 * k, opacity: 0.8 }, ...glowSteps(young.map((y) => y.tip), { fill: 'lantern' }, steps)];
        })(),
        each(10, (p) => spire(p.x, p.y, 12 * p.d, random), 'f0'),
        pebbles(20, 'f2'),
        stones(5, 'stone'),
      );
  }
  })();
  return [...own, ...extras()];
}

/** More things a planet's ground may have, by biome: its seed picks two (`groundDetails`). */
type Extra = 'boulders' | 'logs' | 'flowers' | 'mushrooms' | 'lilies' | 'cattails' | 'mounds' | 'hoodoos' | 'shards' | 'vents' | 'shells' | 'drifts' | 'deadwood' | 'ferns' | 'shrubs';
const EXTRAS: Record<Biome, Extra[]> = {
  forest: ['boulders', 'mushrooms', 'flowers', 'ferns', 'logs'],
  jungle: ['flowers', 'ferns', 'boulders', 'mushrooms'],
  plains: ['flowers', 'boulders', 'shrubs', 'mounds'],
  desert: ['hoodoos', 'deadwood', 'boulders', 'shards'],
  ice: ['shards', 'boulders', 'drifts'],
  beach: ['shells', 'logs', 'boulders', 'shrubs'],
  volcanic: ['vents', 'shards', 'boulders'],
  rocky: ['boulders', 'hoodoos', 'shards', 'deadwood'],
  crystal: ['shards', 'boulders', 'vents'],
  swamp: ['lilies', 'cattails', 'logs', 'mushrooms'],
  savanna: ['mounds', 'boulders', 'flowers', 'deadwood'],
  taiga: ['mushrooms', 'logs', 'boulders', 'flowers'],
  tundra: ['boulders', 'flowers', 'drifts'],
  mediterranean: ['flowers', 'boulders', 'shrubs', 'deadwood'],
  fungal: ['mushrooms', 'boulders', 'logs'],
  frond: ['shells', 'boulders', 'vents'],
  lantern: ['lilies', 'cattails', 'mushrooms'],
  heath: ['boulders', 'flowers', 'drifts', 'shrubs'],
  saltflat: ['boulders', 'shards', 'deadwood'],
  geothermal: ['vents', 'boulders', 'flowers'],
  floaters: ['flowers', 'boulders', 'mushrooms'],
  spires: ['shards', 'boulders', 'shells'],
  undersea: ['shells', 'boulders', 'vents'],
  cavern: ['boulders', 'shards'],
  icecave: ['boulders', 'shards'],
};

/**
 * How each biome surrounds its gate, by seed: the odds of a wall (tall trees all round, blocking the view
 * beyond), of a dense ring, of a few, and what stands there. The rest of the seeds leave the gate alone.
 */
type SurroundKind = 'mixed' | 'taiga' | 'broadleaf' | 'jungle' | 'dead' | 'palm' | 'savanna' | 'mediterranean' | 'rock' | 'spire' | 'crystal' | 'fungal' | 'frond' | 'lantern' | 'reef' | 'kelp' | 'cave';
const SURROUND: Record<Biome, { wall: number; dense: number; some: number; kind: SurroundKind }> = {
  forest: { wall: 0.25, dense: 0.3, some: 0.25, kind: 'mixed' },
  taiga: { wall: 0.35, dense: 0.35, some: 0.2, kind: 'taiga' },
  jungle: { wall: 0.35, dense: 0.35, some: 0.2, kind: 'jungle' },
  plains: { wall: 0, dense: 0.12, some: 0.35, kind: 'broadleaf' },
  savanna: { wall: 0, dense: 0.08, some: 0.5, kind: 'savanna' },
  mediterranean: { wall: 0, dense: 0.15, some: 0.45, kind: 'mediterranean' },
  swamp: { wall: 0.15, dense: 0.3, some: 0.3, kind: 'dead' },
  beach: { wall: 0, dense: 0.25, some: 0.4, kind: 'palm' },
  rocky: { wall: 0.1, dense: 0.3, some: 0.3, kind: 'rock' },
  desert: { wall: 0, dense: 0.12, some: 0.3, kind: 'rock' },
  volcanic: { wall: 0.1, dense: 0.25, some: 0.3, kind: 'rock' },
  tundra: { wall: 0, dense: 0.25, some: 0.35, kind: 'rock' },
  ice: { wall: 0.1, dense: 0.25, some: 0.3, kind: 'spire' },
  crystal: { wall: 0.2, dense: 0.3, some: 0.3, kind: 'crystal' },
  fungal: { wall: 0.25, dense: 0.3, some: 0.3, kind: 'fungal' },
  frond: { wall: 0.15, dense: 0.3, some: 0.35, kind: 'frond' },
  lantern: { wall: 0, dense: 0.3, some: 0.4, kind: 'lantern' },
  heath: { wall: 0, dense: 0.12, some: 0.35, kind: 'rock' },
  saltflat: { wall: 0, dense: 0.05, some: 0.2, kind: 'rock' },
  geothermal: { wall: 0.05, dense: 0.2, some: 0.3, kind: 'taiga' },
  floaters: { wall: 0, dense: 0.15, some: 0.35, kind: 'broadleaf' },
  spires: { wall: 0.15, dense: 0.3, some: 0.3, kind: 'spire' },
  // Under the sea and underground, by the look (`kindOf`): coral heads round a reef's gate, a kelp forest's stalks (now
  // and then a wall of them), the deep's boulders; a cave's stalagmites.
  undersea: { wall: 0.1, dense: 0.25, some: 0.35, kind: 'rock' },
  cavern: { wall: 0, dense: 0.3, some: 0.4, kind: 'cave' },
  icecave: { wall: 0, dense: 0.3, some: 0.4, kind: 'cave' },
};

/** What stands round the gate: its biome's kind, under the sea its look's. */
const kindOf = (env: Environment, seed: number): SurroundKind => {
  if (env.biome !== 'undersea') return SURROUND[env.biome].kind;
  const variant = variantOf(env, seed);
  return variant === 'coral' ? 'reef' : variant === 'kelp' ? 'kelp' : 'rock';
};

export type Surround = 'wall' | 'dense' | 'some' | 'none';

/** What the seed puts around the gate. */
export function surroundOf(seed: number, biome: Biome): Surround {
  const rule = SURROUND[biome];
  const roll = seededRandom(seed, 40)();
  if (roll < rule.wall) return 'wall';
  if (roll < rule.wall + rule.dense) return 'dense';
  if (roll < rule.wall + rule.dense + rule.some) return 'some';
  return 'none';
}

/** How close a drawn path comes to a vertical line at `x` (its points are absolute "x,y" pairs). */
function nearestTo(d: string, x: number): number {
  let nearest = Infinity;
  for (const m of d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)) nearest = Math.min(nearest, Math.abs(Number(m[1]) - x));
  return nearest;
}

/** The slots of a tree at a distance (0 far, 1, 2 near) in one of two tints. */
const treeSlots = (band: number, tint: 'a' | 'b' | 'c', pale = false) => ({
  bark: (pale ? `birch${band}` : `bark${band}`) as LitSlot,
  barkDark: `bark${band}d` as LitSlot,
  shade: `t${band}${tint}s` as LitSlot,
  dark: `t${band}${tint}d` as LitSlot,
  light: `t${band}${tint}l` as LitSlot,
});

/**
 * Trees (or boulders, spires, crystals) close to the gate, by seed: a wall of tall trees closing the view,
 * a dense ring, a few, or none. Behind the gate on the ground between the far hills and the ring; beside it
 * and in the foreground corners, never in front of the ring or on the platform. Nearer things are bigger,
 * darker and richer; farther ones lighter and hazier; two tints at each distance, so neighbours differ.
 * Everything is drawn far to near.
 */
function surroundings(
  input: { seed: number; environment: Environment; gate: GateBox; width: number; height: number; viewportWidth?: number },
  edge: [number, number][],
  view: { width: number; height: number },
  keepOut: (x: number, y: number) => boolean,
  lava: { near: LavaField | null; behind: LavaField | null } = { near: null, behind: null },
  taken: Taken = [],
  clear?: Clear,
): { behind: Shape[]; front: Shape[] } {
  const { gate } = input;
  const s = gate.size;
  const rule = { ...SURROUND[input.environment.biome], kind: kindOf(input.environment, input.seed) };
  const mode = surroundOf(input.seed, input.environment.biome);
  if (mode === 'none') return { behind: [], front: [] };
  const wall = mode === 'wall';
  const amount = mode === 'some' ? 0.35 : 1;
  const random = seededRandom(input.seed, 41);
  // As many per gate width on every screen: a phone shows about one gate width, a wide screen three.
  const across = Math.min(1.3, Math.max(0.4, view.width / (3 * s)));
  const n = (count: number) => Math.round(count * amount * across * (0.5 + input.environment.detail));
  const ring = 0.52 * s; // keep the ring's width clear in front of it
  const far = plainEdge(input.seed, input.viewportWidth ?? input.width, input.environment.biome, input.height);
  const horizon = (ridgeAt(far, 50) / 100) * input.height;
  // A beach's palms stand up its sand, where its waves don't come (lib/sea.ts).
  const beach = input.environment.biome === 'beach';
  const small = (input.viewportWidth ?? input.width) > 650 ? 1 : (input.viewportWidth ?? input.width) / 638;
  const cut = gate.top + ((398 + 0.58 * 378) / 800) * s;

  const bedrock = rockOf(input.environment, input.seed);
  const thing = (x: number, y: number, h: number): string => {
    const r = random();
    switch (rule.kind) {
      case 'mixed':
        return r < 0.55 ? broadleaf(x, y, h * 0.8, random) : conifer(x, y, h);
      case 'taiga':
        return r < 0.88 ? conifer(x, y, h, 0.65 + random() * 0.2) : broadleaf(x, y, h * 0.6, random);
      case 'broadleaf':
        return broadleaf(x, y, h * 0.8, random);
      case 'jungle':
        return r < 0.6 ? broadleaf(x, y, h, random) : palm(x, y, h, random() - 0.5);
      case 'dead':
        return deadTree(x, y, h, random);
      case 'palm':
        return palm(x, y, h * 0.9, random() - 0.5);
      case 'savanna':
        return r < 0.85 ? acacia(x, y, h * 0.6, random) : baobab(x, y, h * 0.65, random);
      case 'mediterranean':
        return r < 0.4 ? cypress(x, y, h, random) : r < 0.7 ? umbrellaPine(x, y, h * 0.8, random) : olive(x, y, h * 0.5, random);
      case 'rock':
        return stone(bedrock, x, y, h * 0.9, h * 0.45, random);
      case 'spire':
        return spire(x, y, h * 0.8, random);
      case 'crystal':
        return crystal(x, y, h * 0.7, (random() - 0.5) * 0.5);
      case 'cave':
        return r < 0.7 ? stalagmite(x, y, h * 1.1, random) : stone(bedrock, x, y, h * 0.9, h * 0.45, random);
      default:
        return '';
    }
  };
  /** When each glowing plant beside the gate lights up (glowSteps.ts): from a stream of its own. */
  const steps = seededRandom(input.seed, 25);
  /** An alien world's plant beside the gate (alien.ts), with its darker side and its glow. */
  const alienItem = (x: number, y: number, h: number, tint: 'a' | 'b', depth: number): Shape[] | null => {
    const body: LitSlot = tint === 'b' ? 'tree1' : 'tree0';
    const dark: LitSlot = depth < 0.5 ? 'm2' : 'f2';
    const thin = Math.max(1, h * 0.007);
    switch (rule.kind) {
      case 'fungal': {
        // Prototaxites columns (no giant mushrooms: the owner's rule), now and then a cluster of real-sized ones.
        const p = random() < 0.15 ? mushroomCluster(x, y, h * 0.12, random) : prototaxites(x, y, h * 0.9, random);
        return [{ d: p.body, fill: body }, { d: p.shade, fill: dark, opacity: 0.4 }, { d: p.glow, fill: 'foxfire', className: glowStep(steps) }];
      }
      case 'frond': {
        const p = frond(x, y, h, random, (random() - 0.5) * 0.6);
        return [
          { d: p.body, fill: body },
          { d: p.ribs, stroke: dark, width: thin, opacity: 0.75 },
          { d: p.polyps, fill: 'abyssal', className: glowStep(steps) },
        ];
      }
      case 'reef': {
        // Coral heads and staghorn thickets, in the reef's colours and the seed's brighter two.
        if (random() < 0.5) {
          const p = brainCoral(x, y, h * 1.2, random);
          return [{ d: p.body, fill: (['tree1', 'tree0', 'bloom1'] as const)[Math.floor(random() * 3)]! }, { d: p.light, fill: 'snow', opacity: 0.18 }];
        }
        return [{ d: branchCoral(x, y, h, random), fill: random() < 0.6 ? 'bloom0' : 'tree0' }];
      }
      case 'kelp': {
        const p = kelp(x, y, h, random);
        return [{ d: p.stipe, stroke: 'tree0', width: Math.max(1.5, h * 0.008) }, { d: p.blades, fill: body }];
      }
      case 'lantern': {
        if (random() < 0.3) {
          const p = pitcher(x, y, h * 0.3, random);
          return [{ d: p.body, fill: 'f1' }, { d: p.shade, fill: dark, opacity: 0.85 }, { d: p.glow, fill: 'abyssal', className: glowStep(steps) }];
        }
        const p = lanternStalk(x, y, h * 0.6, random);
        return [{ d: p.body, stroke: 'tree0', width: Math.max(1.5, h * 0.012) }, { d: p.shade, fill: 'tree1' }, { d: p.glow, fill: 'lantern', className: glowStep(steps) }];
      }
      default:
        return null;
    }
  };
  /** A tree big enough on screen to show its trunk, its shade and its light. */
  const nearTree = (x: number, y: number, h: number, fine: boolean): NearTree | null => {
    const r = random();
    switch (rule.kind) {
      case 'mixed':
        // Temperate woodland: oak, beech-like broadleaf and birch with some conifers among them.
        return r < 0.6 ? nearBroadleaf(x, y, h * 0.85, random, undefined, fine) : nearConifer(x, y, h, random, undefined, fine);
      case 'taiga':
        // Boreal forest: spruce and fir, a few pines and young trees, a birch here and there.
        return r < 0.86 ? nearConifer(x, y, h, random, (['spruce', 'spruce', 'spruce', 'fir', 'pine', 'young'] as const)[Math.floor(random() * 6)], fine) : nearBroadleaf(x, y, h * 0.7, random, 'birch', fine);
      case 'broadleaf':
        return nearBroadleaf(x, y, h * 0.85, random, undefined, fine);
      case 'jungle':
        return r < 0.6 ? nearBroadleaf(x, y, h, random, random() < 0.5 ? 'oak' : 'bush', fine) : nearPalm(x, y, h, random);
      case 'dead':
        return nearDeadTree(x, y, h, random);
      case 'palm':
        return nearPalm(x, y, h * 0.9, random);
      case 'savanna':
        // Lone acacias and the odd baobab, lower than forest trees.
        return r < 0.85 ? nearBroadleaf(x, y, h * 0.6, random, 'acacia', fine) : nearBroadleaf(x, y, h * 0.75, random, 'baobab', fine);
      case 'mediterranean':
        return nearBroadleaf(x, y, h, random, r < 0.4 ? 'cypress' : r < 0.7 ? 'umbrella' : 'olive', fine);
      default:
        return null;
    }
  };
  const BIG = 0.14 * s;
  const free = clearOf(taken);
  const stroke = rule.kind === 'dead';
  const tall = !['rock', 'spire', 'crystal', 'reef', 'cave'].includes(rule.kind);
  // Corals at their own sizes: a few tens of centimetres to a metre and a half (the ring is 6.7 m across).
  const sized = (base: number) => (tall ? base : base * (rule.kind === 'reef' ? 0.09 : 0.35));
  const style = (slot: LitSlot): Partial<Shape> => (stroke ? { stroke: slot, width: Math.max(2, s * 0.008) } : { fill: slot });
  // A cave's stalagmites in its darker stone; an ice cave's in its ice.
  const palette: LitSlot[] = tall ? ['tree0', 'tree1'] : rule.kind === 'cave' ? (input.environment.biome === 'icecave' ? ['f1', 'f0'] : ['stoneDark', 'stone']) : ['stone', 'stoneTop'];

  type Item = { y: number; depth: number; d: string; tree: NearTree | null; tint: 'a' | 'b' | 'c'; shadow?: string; shapes?: Shape[] | null; cap?: number };
  type Spot = { x: number; y: number; h: number; depth: number };
  // Plants grow taller under a low gravity, shorter under a high one (shared system.ts), within limits; stone doesn't.
  const stature = tall ? Math.min(1.3, Math.max(0.85, planetBody(input.environment, input.seed).gravity ** -0.3)) : 1;
  const place = ({ x, y, h: own, depth }: Spot, fine: boolean): Item => {
    const h = own * stature;
    const tree = own > BIG ? nearTree(x, y, h, fine) : null;
    const tint: 'a' | 'b' = random() < 0.5 ? 'a' : 'b';
    // Boulders and spires sit on the ground: a soft shadow under them, fading out (the owner's request: no discs).
    const shadow = tree || tall ? undefined : ellipse(x, y + 1, h * 0.74, h * 0.1);
    const shapes = tree ? null : alienItem(x, y, h, tint, depth);
    return { y, depth, tree, tint: tree?.tint ?? tint, d: tree || shapes ? '' : thing(x, y, h), shadow, shapes, cap: tall || rule.kind === 'reef' || rule.kind === 'cave' ? undefined : 0.026 * s };
  };

  // Behind the gate: from the near ground's horizon down to the ring's foot, bigger as they come nearer.
  // A wall fills it with tall trees, right behind the ring too.
  const behindSpots: Spot[] = [];
  for (let i = 0; i < n(wall ? 48 : 18); i++) {
    const x = random() * view.width;
    const t = wall ? Math.sqrt(random()) : random();
    const y = beach ? (ridgeAt(far, (x / input.width) * 100) / 100) * input.height + small * (SEA_REACH - 14 + 34 * t) : horizon + t * Math.max(0, cut - horizon - 4);
    if (!wall && Math.abs(x - gate.cx) < ring + 0.15 * s && (t > 0.4 || random() < 0.6)) continue; // the view through stays open
    const h = sized(s * (wall ? 0.6 + 1.3 * t : 0.25 + 0.45 * t) * (0.8 + random() * 0.4));
    // Never standing in the lava (a lava world's, lib/lava.ts).
    if (onLava(lava.behind, x, y, tall ? 0.1 * h : 0.6 * h)) continue;
    // Stones and corals never on top of one another (trees may stand close: their crowns are what show).
    if (!tall && !free(x, y, 0.55 * h)) continue;
    if (!tall) taken.push({ x, y, r: 0.55 * h });
    behindSpots.push({ x, y, h, depth: 0.5 * t });
  }
  // Beside the gate and in the foreground: on the near ground, outside the ring's width, off the platform.
  const wanted = n(wall ? 22 : 14);
  const frontSpots: Spot[] = [];
  for (let i = 0; i < wanted * 3; i++) {
    const side = random() < 0.5 ? -1 : 1;
    const t = Math.pow(random(), 1.4);
    const h = sized(s * (wall ? 0.9 + 1.7 * t : 0.55 + 1.1 * t) * (0.8 + random() * 0.4));
    // Far enough from the centre that even its crown leaves the ring clear.
    const x = gate.cx + side * (ring + 0.06 * s + 0.32 * h * (tall ? 1 : 0.5) + random() * Math.max(0.15 * s, view.width / 2 - ring - 0.32 * h));
    if (x < -0.25 * s || x > view.width + 0.25 * s) continue;
    const top = edgeAt(edge, x);
    const y = top + 6 + t * Math.max(0, view.height - top - 6) * 0.9;
    if (keepOut(x, y) || onLava(lava.near, x, y, tall ? 0.1 * h : 0.6 * h)) continue;
    if (!tall && !free(x, y, 0.55 * h)) continue;
    if (!tall) taken.push({ x, y, r: 0.55 * h });
    frontSpots.push({ x, y, h, depth: 0.5 + 0.5 * t });
  }
  // Leaf by leaf only for the biggest on screen, wherever they stand: drawing every tree that finely
  // would cost a lot, for leaves too small to see.
  // The biggest few in the foreground and behind the gate (fewer on a phone).
  // Seen through the ring counts double: it is where the eye goes.
  const seen = (p: Spot) => p.h * (Math.abs(p.x - gate.cx) < ring + 0.2 * p.h ? 2 : 1);
  const behindSizes = behindSpots.map(seen).sort((p, q) => q - p);
  const fineBehind = Math.max(0.6 * s, behindSizes[view.width < 700 ? 3 : 7] ?? 0);
  const fineFrom = Math.max(0.6 * s, frontSpots.slice(0, wanted * 2).map((p) => p.h).sort((p, q) => q - p)[view.width < 700 ? 4 : 8] ?? 0);
  const behind = behindSpots.map((p) => place(p, seen(p) >= fineBehind));
  const front: Item[] = [];
  const hidden = new Set<Item>();
  for (const spot of frontSpots) {
    if (front.length >= wanted) break;
    const item = place(spot, spot.h >= fineFrom);
    // However wide its crown grew, it must leave the ring clear.
    const drawn = item.tree ? item.tree.bark + item.tree.deep + item.tree.shade + item.tree.light : item.shapes ? item.shapes.map((sh) => sh.d).join('') : item.d;
    if (nearestTo(drawn, gate.cx) < ring - 0.04 * s) continue;
    front.push(item);
    // Nor rise before the DHD: it isn't drawn then (it counts all the same, so the others stay as they are).
    if (clear && (inClear(clear, spot.x, spot.y, tall ? 0 : 0.55 * spot.h) || (spot.y > clear.foot && risesBefore(clear, drawn)))) hidden.add(item);
  }
  const byDepth = (a: Item, b: Item) => a.y - b.y;
  behind.sort(byDepth);
  front.sort(byDepth);
  // A tree drawn as bark and its furrows, then foliage in shade, its shadowed pockets, then the lit leaves,
  // in its distance's colours.
  const layers = (item: Item): Shape[] => {
    if (item.shapes) return item.shapes.filter((sh) => sh.d);
    if (!item.tree) return [...(item.shadow ? [{ d: item.shadow, fill: 'stoneDark' as const, opacity: 0.6, halo: true }] : []), { d: item.d, ...style(palette[item.tint === 'b' ? 1 : 0]!), cap: item.cap } as Shape];
    const band = item.depth < 0.34 ? 0 : item.depth < 0.67 ? 1 : 2;
    const slots = treeSlots(band, item.tint, item.tree.pale);
    return [
      { d: item.tree.bark, fill: slots.bark },
      { d: item.tree.barkDark, fill: slots.barkDark },
      { d: item.tree.deep, fill: slots.dark },
      { d: item.tree.shade, fill: slots.shade },
      { d: item.tree.dark, fill: slots.dark },
      { d: item.tree.light, fill: slots.light },
    ].filter((sh) => sh.d);
  };
  return { behind: behind.flatMap(layers), front: front.filter((item) => !hidden.has(item)).flatMap(layers) };
}

/**
 * A lava world's lava on the near ground (lib/lava.ts), seen as the platform is (`VIEW`), the ring cut `level` m above
 * the ground (the platform's height; 0 for a buried ring); never across the way from the gate, `way` px either side
 * of its middle. Null on other worlds.
 */
export function nearLava(
  input: { seed: number; environment: Environment; gate: GateBox },
  edge: [number, number][],
  view: { width: number; height: number },
  level: number,
  way: number,
  clear?: Clear,
): LavaField | null {
  if (input.environment.biome !== 'volcanic' || variantOf(input.environment, input.seed) !== 'lava') return null;
  const { gate } = input;
  const m = (0.945 * gate.size) / RING_METRES;
  const cut = cutOf(gate);
  const random = seededRandom(input.seed, 47);
  return layLava({
    view: { cx: gate.cx, horizon: cut - m * (VIEW.eye - level), focal: m * VIEW.distance, eye: VIEW.eye },
    random,
    top: (x) => edgeAt(edge, x),
    visible: view.width,
    bottom: view.height,
    lakes: random() < 0.55 ? 1 : 0,
    lakeSize: [0.9, 2],
    channels: 1 + Math.floor(random() * 3),
    width: [0.4, 1],
    lakeBand: [0.05, 0.45],
    out: (x) => Math.abs(x - gate.cx) < way || (!!clear && x > clear.x0 - 12 && x < clear.x1 + 12),
    turn: 0.6,
    outward: true,
  });
}

/**
 * A tight cavern's side walls (lib/realms.ts caveCloseness), nearest of all: rock from the view's edges in to beside
 * the ring, closest above the ground, opening a little towards the viewer; ragged, their inner faces caught by the
 * cave's light. None in a wide hall.
 */
function caveWalls(input: { seed: number; environment: Environment; gate: GateBox }, view: { width: number; height: number }, cut: number): Shape[] {
  const close = caveCloseness(input.environment, input.seed);
  if (close <= 0) return [];
  const { gate } = input;
  const s = gate.size;
  const random = seededRandom(input.seed, 164);
  const open = 1 - close;
  // How far the rock stands from the ring's centre, at the top of the view, at the ground and at the bottom.
  const reach = (y: number) => {
    const top = s * (0.6 + 0.9 * open);
    const ground = s * (0.85 + 0.9 * open);
    const bottom = s * (1.05 + 1.1 * open);
    return y < cut ? top + (ground - top) * Math.max(0, y / cut) : ground + (bottom - ground) * ((y - cut) / Math.max(1, view.height - cut));
  };
  const shapes: Shape[] = [];
  for (const side of [-1, 1]) {
    const phase = random() * 6.3;
    const steps = 24;
    const inner: [number, number][] = [];
    for (let i = 0; i <= steps; i++) {
      const y = -10 + (i / steps) * (view.height + 20);
      const bulge = 0.08 * s * Math.sin(y / (0.35 * s) + phase) + (random() - 0.5) * 0.05 * s;
      inner.push([gate.cx + side * (reach(y) + bulge), y]);
    }
    const outer = side < 0 ? -40 : view.width + 40;
    shapes.push({ d: poly([[outer, -10], ...inner, [outer, view.height + 10]]), fill: 'stoneDark' });
    // Its face towards the gate, lit: a band along the inner edge.
    const face = inner.map(([x, y]): [number, number] => [x - side * 0.035 * s, y]);
    shapes.push({ d: poly([...inner, ...face.reverse()]), fill: 'stone', opacity: 0.55 });
  }
  return shapes;
}

/** What the ground's details make besides their shapes, for a mount: none yet; life by the planet's habitability. */
const detailsOut = (input: { seed: number; environment: Environment }): DetailsOut => ({ plumes: [], springs: [], soils: [], life: planetBody(input.environment, input.seed).habitability > 0.1 });

/** The ground's details: what lies flat on it, and what stands (a spring laid after some of them counts the standing ones). */
function laid(out: DetailsOut, details: Shape[]): { flat: Shape[]; standing: Shape[] } {
  for (const sp of out.springs) sp.at = details.slice(0, sp.at).filter((sh) => !sh.flat).length;
  return { flat: details.filter((sh) => sh.flat), standing: details.filter((sh) => !sh.flat) };
}

/** `clear`: where the DHD stands. */
export function buildMount(input: { seed: number; environment: Environment; gate: GateBox; width: number; height: number; viewportWidth?: number; viewportHeight?: number; clear?: Clear }): MountGeometry {
  const { gate, width, height } = input;
  const view = { width: Math.min(width, input.viewportWidth ?? width), height: Math.min(height, input.viewportHeight ?? height) };
  const random = seededRandom(input.seed, 20);
  const s = gate.size;
  // Where the ground (or the platform's top) cuts the ring: the owner's ruler, the bottom fifth of the ring hidden.
  const cut = cutOf(gate);
  const shapes: Shape[] = [];
  // The grass along the gate's foot, its own on each planet (`grassLine`).
  const sward = grassLine(input.seed, input.environment.biome);
  const tufts = (points: [number, number][], every: number, h: number) => sward.draw(points, every, h);
  const lush = !['volcanic', 'ice', 'crystal'].includes(input.environment.biome);
  const bedrock = rockOf(input.environment, input.seed);

  if (input.environment.mount === 'buried') {
    // Level ground across the whole ring, easing down a little away from it; on a beach a rise in the sand, the sea
    // beyond it on both sides.
    const beach = input.environment.biome === 'beach';
    const edge = beach ? groundEdge(width, gate, cut + 0.19 * s, cut, 0.54 * s, 0.95 * s, random, input.seed) : groundEdge(width, gate, cut + 0.06 * s, cut, 0.58 * s, 1.25 * s, random, input.seed);
    const ground = [...edge, [width, height], [0, height]] as [number, number][];
    // A darker rim of disturbed earth where the ring goes in, and grass or stones along it.
    const rim = edge.filter(([x]) => Math.abs(x - gate.cx) < 0.5 * s);
    const crest = edge.map(([x, y]) => ({ x, y }));
    const along = (a: number, b: number) => Array.from({ length: 9 }, (_, i): [number, number] => [a + ((b - a) * i) / 8, ridgeAt(crest, a + ((b - a) * i) / 8)]);
    const under = feetOf(gate)?.map(([a, b]) => along(a, b)) ?? [rim];
    shapes.push({ d: under.map((l) => `M${l.map(([x, y]) => `${f(x)},${f(y + 2)}`).join('L')}`).join(''), stroke: 'f2', width: Math.max(2, s * 0.006), opacity: 0.8 });
    const near = edge.filter(([x]) => Math.abs(x - gate.cx) < 0.9 * s);
    const lava = nearLava(input, edge, view, 0, 0.62 * s, input.clear);
    if (lush) shapes.push({ d: tufts(near, 1, s * 0.022), fill: 'f0' });
    else {
      // Grit and stones along it, here and there, each its own size and turn, sunk a little into the edge: no ruled
      // bottoms (the owner's rule), never in a row (one stone on every other point of the edge read as a dotted line).
      // Their own random stream: nothing else round the gate changes with them.
      const grit = seededRandom(input.seed, 26);
      const bits = near
        .filter(([x, y]) => grit() < 0.5 && !onLava(lava, x, y + 4, 10))
        .map(([x, y]) => {
          const r = s * (0.004 + 0.008 * grit() * grit());
          return pebble(x + (grit() - 0.5) * 0.03 * s, y + r * 0.4, r * (1 + 0.6 * grit()), r * (0.5 + 0.3 * grit()), grit);
        });
      shapes.push({ d: bits.join(''), fill: 'f2' });
    }
    // The ground itself: grass, stones, snow... from the edge down, under the rim and the crest's grass.
    // What stands round the gate first, then the ground's own things, which keep clear of it.
    const taken: Taken = [];
    const around = surroundings(input, edge, view, () => false, { near: lava, behind: lava && groundLava(input.seed, width, height, input.viewportWidth ?? width) }, taken, input.clear);
    const out = detailsOut(input);
    // (Its details first: what a spring is laid after counts from the start, the flat things apart.)
    const details = laid(out, groundDetails(input.seed, input.environment.biome, bedrock, edge, view, s, input.environment.detail + 0.2, random, () => false, variantOf(input.environment, input.seed), lava, taken, out, input.clear));
    shapes.unshift(...details.standing);
    return { ground: clip(ground), soils: out.soils, flat: details.flat, shapes: [...shapes, ...around.front, ...caveWalls(input, view, cut)], behind: around.behind, inFront: true, cut, puddles: { edge, keepOut: null, standing: out.standing }, lava, plumes: out.plumes, springs: out.springs };
  }

  // A stone platform the ring is set into, built to human measures and seen as a person standing in front
  // of it would: true perspective from eye height. x across, h above the ground, z towards the viewer, metres.
  const m = (0.945 * s) / RING_METRES; // px per metre in the ring's plane
  const H = PLATFORM.height;
  const { eye, distance: D } = VIEW;
  const P = (x: number, h: number, z: number): [number, number] => {
    const k = D / (D - z);
    return [gate.cx + x * m * k, cut + m * D * ((eye - h) / (D - z) - (eye - H) / D)];
  };
  const quad = (a: [number, number], b: [number, number], c: [number, number], d: [number, number]) => poly([a, b, c, d]);
  const line = (a: [number, number], b: [number, number]) => `M${f(a[0])},${f(a[1])}L${f(b[0])},${f(b[1])}`;
  const { width: W, landing: L, stairWidth: Ws, rise: R, tread: T, wall: Wc } = PLATFORM;
  const steps = Math.round(H / R);
  const behind: Shape[] = [];

  // The top behind the ring (drawn behind the gate), then the landing in front of the event horizon.
  behind.push({ d: quad(P(-W / 2, H, -1.4), P(W / 2, H, -1.4), P(W / 2, H, 0), P(-W / 2, H, 0)), fill: 'stoneTop' });
  behind.push({ d: line(P(-W / 2, H, -1.4), P(W / 2, H, -1.4)), stroke: 'stoneDark', width: 1, opacity: 0.5 });
  shapes.push({ d: quad(P(-W / 2, H, 0), P(W / 2, H, 0), P(W / 2, H, L), P(-W / 2, H, L)), fill: 'stoneTop' });
  // Flagstones on the landing.
  let flags = line(P(-W / 2, H, L / 2), P(W / 2, H, L / 2));
  for (let x = -W / 2 + 0.95; x < W / 2; x += 0.95) flags += line(P(x, H, 0), P(x, H, L));
  shapes.push({ d: flags, stroke: 'stoneDark', width: 1, opacity: 0.35 });
  // A shadow line where the ring goes into the platform.
  const feet = feetOf(gate) ?? [[gate.cx - 0.47 * s, gate.cx + 0.47 * s]];
  shapes.push({ d: feet.map(([a, b]) => `M${f(a!)},${f(cut + 1)}H${f(b!)}`).join(''), stroke: 'stoneDark', width: Math.max(1.5, s * 0.004), opacity: 0.7 });

  // The front face, solid from the landing's edge down to the ground, in courses of blocks.
  shapes.push({ d: quad(P(-W / 2, H, L), P(W / 2, H, L), P(W / 2, 0, L), P(-W / 2, 0, L)), fill: 'stone', cap: 0.011 * s });
  const courses = 3;
  let joints = '';
  for (let c = 1; c < courses; c++) {
    const h = H - (H / courses) * c;
    joints += line(P(-W / 2, h, L), P(W / 2, h, L));
  }
  for (let c = 0; c < courses; c++) {
    const top = H - (H / courses) * c;
    for (let x = -W / 2 + (c % 2 ? 0.45 : 0.9); x < W / 2; x += 0.9) joints += line(P(x, top, L), P(x, top - H / courses, L));
  }
  shapes.push({ d: joints, stroke: 'stoneDark', width: 1, opacity: 0.45 });
  shapes.push({ d: line(P(-W / 2, H, L), P(W / 2, H, L)), stroke: 'stoneTop', width: Math.max(1.5, s * 0.003) });
  // A little shade along the foot of the face.
  shapes.push({ d: quad(P(-W / 2, 0.12, L), P(W / 2, 0.12, L), P(W / 2, 0, L), P(-W / 2, 0, L)), fill: 'stoneDark', opacity: 0.35 });

  // The stairs: risers and treads, from the landing down to the ground, nearest drawn last.
  const stairsFrom = shapes.length;
  for (let i = 0; i < steps; i++) {
    const z = L + i * T;
    const h = H - i * R;
    shapes.push({ d: quad(P(-Ws / 2, h, z), P(Ws / 2, h, z), P(Ws / 2, h - R, z), P(-Ws / 2, h - R, z)), fill: 'stone', cap: 0.0085 * s });
    shapes.push({ d: line(P(-Ws / 2, h - 0.01, z), P(Ws / 2, h - 0.01, z)), stroke: 'stoneDark', width: 1.5, opacity: 0.55 });
    if (i < steps - 1) shapes.push({ d: quad(P(-Ws / 2, h - R, z), P(Ws / 2, h - R, z), P(Ws / 2, h - R, z + T), P(-Ws / 2, h - R, z + T)), fill: 'stoneTop' });
  }
  const end = L + steps * T;

  // Cheek walls on each side, sloping with the stairs, solid down to the ground. Their inner faces show
  // above the stairs (in perspective, from the middle), so they are drawn first, stepped like the stairs.
  for (const side of [-1, 1]) {
    const inner = (side * Ws) / 2;
    const outer = side * (Ws / 2 + Wc);
    const top0 = H + 0.12;
    const top1 = 0.3;
    const profile: [number, number][] = [P(inner, H, L)];
    for (let i = 0; i < steps; i++) profile.push(P(inner, H - (i + 1) * R, L + i * T), P(inner, H - (i + 1) * R, L + (i + 1) * T));
    shapes.splice(stairsFrom, 0, { d: poly([P(inner, top0, L), P(inner, top1, end), P(inner, 0, end), ...profile.reverse()]), fill: 'stoneDark' });
    shapes.push({ d: quad(P(inner, top0, L), P(outer, top0, L), P(outer, top1, end), P(inner, top1, end)), fill: 'stoneTop' });
    shapes.push({ d: quad(P(inner, top1, end), P(outer, top1, end), P(outer, 0, end), P(inner, 0, end)), fill: 'stone', cap: 0.011 * s });
    shapes.push({ d: line(P(inner, top0, L), P(inner, top1, end)), stroke: 'stoneDark', width: 1.2, opacity: 0.5 });
  }

  // The ground meets the platform's foot; the stairs come forward over it.
  const foot = P(0, 0, L)[1];
  const edge = groundEdge(width, gate, foot + 0.02 * s, foot, (W / 2) * m, (W / 2) * m + 0.5 * s, random, input.seed);
  const ground = [...edge, [width, height], [0, height]] as [number, number][];
  if (lush) {
    const besides = edge.filter(([x]) => Math.abs(x - gate.cx) > (W / 2) * m * 0.97 && Math.abs(x - gate.cx) < (W / 2) * m + 0.4 * s);
    shapes.push({ d: tufts(besides, 1, s * 0.026), fill: 'f0' });
    shapes.push({ d: tufts([-1, 1].map((side) => P(side * (Ws / 2 + Wc + 0.15), 0, end)), 1, s * 0.022), fill: 'f0' });
  }
  // The ground around and in front of the platform, but nothing on the platform or the stairs.
  const stairsBottom = P(0, 0, end)[1];
  const reach = (W / 2) * m * 1.03;
  const lava = nearLava(input, edge, view, H, reach + 0.06 * s, input.clear);
  // What stands round the gate first, then the ground's own things, which keep clear of it.
  const taken: Taken = [];
  const around = surroundings(input, edge, view, (x, y) => Math.abs(x - gate.cx) < reach + 0.04 * s && y < stairsBottom + 0.05 * s, { near: lava, behind: lava && groundLava(input.seed, width, height, input.viewportWidth ?? width) }, taken, input.clear);
  const out = detailsOut(input);
  // (Its details after the platform: what a spring is laid after counts from where they start.)
  const offset = shapes.length;
  const details = laid(out, groundDetails(input.seed, input.environment.biome, bedrock, edge, view, s, input.environment.detail + 0.2, random, (x, y) => (Math.abs(x - gate.cx) < reach && y < stairsBottom + 4), variantOf(input.environment, input.seed), lava, taken, out, input.clear));
  shapes.push(...details.standing);
  const puddles: PuddleSite = { edge, standing: out.standing, keepOut: { cx: gate.cx, halfWidth: reach + 0.04 * s, bottom: stairsBottom + 0.05 * s } };
  return { ground: clip(ground), soils: out.soils, flat: details.flat, shapes: [...shapes, ...around.front, ...caveWalls(input, view, cut)], behind: [...behind, ...around.behind], inFront: true, cut, puddles, lava, plumes: out.plumes, springs: out.springs.map((sp) => ({ ...sp, at: sp.at + offset })) };
}

function clip(points: [number, number][]): string {
  return `polygon(${points.map(([x, y]) => `${f(x)}px ${f(y)}px`).join(', ')})`;
}
