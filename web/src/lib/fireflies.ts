// Fireflies: many planets have none (FIREFLY_ODDS); each planet where they live has one to three species of its own, by seed, each with its own
// colour, flash and flight, as on Earth: the yellow-green meadow kind that pulses as it wanders, the J-stroke
// flasher that lights up as it climbs, the double flasher, the amber flickerer, the blue ghost that glows
// steadily low over the ground, the synchronous kind whose whole swarm flashes together in bursts. On alien
// worlds there are kinds Earth has none of (teal, violet), and red glow-worms like Earth's railroad worms.
// Pure: PlanetScene draws them with the animations in app.css (ff-*).
import { ALIEN_BIOMES, normalizedGases, seededRandom, type Biome, type Environment } from '@stargate/shared';
import type { Particle } from './scene.ts';

/** How it lights: the opacity keyframes (app.css `ff-blink-*`), all scaled by the night. */
export type Blink = 'pulse' | 'flash' | 'double' | 'glow' | 'burst' | 'flicker';
/** How it flies: the movement keyframes (app.css `ff-move-*`). */
export type Flight = 'wander' | 'hover' | 'climb' | 'dart';

export type Firefly = {
  /** Its light. */
  color: string;
  blink: Blink;
  move: Flight;
  /** One blink cycle, s. */
  period: number;
  /** Where in it this one starts, s (negative: already under way). */
  phase: number;
  /** Its halo, px (ghosts glow wide and soft). */
  halo: number;
};

/** Blinks that leave a firefly dark most of the time. */
const BRIEF: Blink[] = ['flash', 'double', 'flicker', 'burst'];

export type Species = {
  name: string;
  color: string;
  blink: Blink;
  move: Flight;
  /** Blink period, s: [low, high]. */
  period: [number, number];
  size: number;
  halo: number;
  /** The whole swarm flashes at once. */
  sync?: boolean;
  /** Keeps low over the ground. */
  low?: boolean;
};

/** Earth's kinds. */
export const EARTHLY: Species[] = [
  { name: 'meadow', color: '#e8ff7a', blink: 'pulse', move: 'wander', period: [5, 9], size: 1, halo: 8 },
  { name: 'j-stroke', color: '#d6ff4e', blink: 'flash', move: 'climb', period: [5, 7], size: 1.1, halo: 10 },
  { name: 'double', color: '#a8ff5c', blink: 'double', move: 'wander', period: [3.5, 5], size: 0.9, halo: 8 },
  { name: 'amber', color: '#ffc44a', blink: 'flicker', move: 'dart', period: [2.5, 4], size: 0.85, halo: 7 },
  { name: 'ghost', color: '#c4e8ff', blink: 'glow', move: 'hover', period: [6, 10], size: 0.8, halo: 12, low: true },
  { name: 'synchronous', color: '#f2ff86', blink: 'burst', move: 'wander', period: [9, 11], size: 0.95, halo: 9, sync: true },
];

/** Kinds no world but an alien one has. */
export const ALIEN: Species[] = [
  { name: 'teal', color: '#6affd8', blink: 'pulse', move: 'wander', period: [6, 10], size: 1.1, halo: 10 },
  { name: 'violet', color: '#c99cff', blink: 'double', move: 'hover', period: [4, 6], size: 0.9, halo: 10 },
  { name: 'glow-worm', color: '#ff7058', blink: 'glow', move: 'hover', period: [8, 12], size: 0.7, halo: 8, low: true },
  { name: 'azure', color: '#7ab8ff', blink: 'burst', move: 'climb', period: [8, 10], size: 1, halo: 11, sync: true },
];

/**
 * How likely a planet of each biome is to have fireflies at all: they need warm, damp nights, so most
 * rainforests and marshes have them, fewer forests and grasslands, few dry scrublands.
 */
export const FIREFLY_ODDS: Partial<Record<Biome, number>> = {
  jungle: 0.8, swamp: 0.75, lantern: 0.7, forest: 0.55, plains: 0.5, frond: 0.5, savanna: 0.45, fungal: 0.4, mediterranean: 0.35,
};

const ramp = (v: number, lo: number, hi: number) => Math.max(0, Math.min(1, (v - lo) / (hi - lo)));

/**
 * How well animals like fireflies could live on a planet, 0 not at all to 1: enough oxygen to breathe
 * (its partial pressure, as on Earth's mountains at the least), air neither too thin nor crushing, nights
 * warm enough for an insect to fly, and damp air. `temperature`: its mean surface temperature, °C.
 */
export function lifeFor(env: Environment, temperature: number): number {
  const air = env.atmosphere;
  const x = normalizedGases(air);
  const oxygen = ramp(x.o2 * air.pressure, 0.08, 0.15);
  const pressure = ramp(air.pressure, 0.3, 0.5) * (1 - ramp(air.pressure, 5, 8));
  const warmth = ramp(temperature, 5, 14) * (1 - ramp(temperature, 38, 45));
  const damp = ramp(x.h2o, 0.001, 0.006);
  return oxygen * pressure * warmth * damp;
}

/**
 * The species a planet has, by seed: none on many planets (fewer, the less its air and climate suit life:
 * `life`, from `lifeFor`), otherwise one to three, a world's own.
 */
export function speciesOf(seed: number, biome: Biome, life = 1): Species[] {
  // Its own stream: whether there are any doesn't change which ones there are.
  if (seededRandom(seed, 14)() >= (FIREFLY_ODDS[biome] ?? 0) * life) return [];
  const random = seededRandom(seed, 12);
  // Alien worlds' fireflies are mostly kinds of their own.
  const alien = ALIEN_BIOMES.includes(biome);
  const count = random() < 0.45 ? 1 : random() < 0.7 ? 2 : 3;
  const pool = alien ? [...ALIEN, ...ALIEN, ...EARTHLY.filter((s) => s.name !== 'synchronous')] : EARTHLY;
  const out: Species[] = [];
  for (let i = 0; i < count * 4 && out.length < count; i++) {
    const s = pool[Math.floor(random() * pool.length)]!;
    if (!out.includes(s)) out.push(s);
  }
  return out;
}

/**
 * The fireflies of a scene (none if the planet has no species): the placed ones shared among the planet's species (their place, flight time and
 * drift kept), ghosts and glow-worms moved down close to the ground, plus a swarm for a synchronous kind.
 */
export function fireflies(
  seed: number,
  biome: Biome,
  placed: Particle[],
  area: { horizon: number; groundDepth: number; visible: number; k: number; extra: number },
  life = 1,
): Particle[] {
  const species = speciesOf(seed, biome, life);
  if (species.length === 0) return [];
  const random = seededRandom(seed, 13);
  // A synchronous swarm keeps one clock; every other one blinks on its own.
  const clocks = species.map((s) => -random() * s.period[1]);
  const make = (p: Particle, s: Species, index: number): Particle => {
    const period = s.period[0] + random() * (s.period[1] - s.period[0]);
    const low = s.low ? area.horizon + area.groundDepth * (0.45 + 0.5 * ((p.y - area.horizon) / (area.groundDepth * 0.8))) : p.y;
    return {
      ...p,
      y: low,
      size: p.size * s.size * (0.8 + random() * 0.45),
      drift: s.low ? p.drift * 0.4 : p.drift,
      firefly: {
        color: s.color,
        blink: s.blink,
        move: s.move,
        // Synchronised: the same period for all, starting within a fifth of a second of each other.
        period: s.sync ? s.period[0] : period,
        phase: s.sync ? clocks[index]! - random() * 0.2 : -random() * period,
        halo: s.halo * area.k,
      },
    };
  };
  // The first species is the commonest.
  const weights = species.map((_, i) => 1 / (i + 1));
  const total = weights.reduce((a, b) => a + b, 0);
  const pick = () => {
    let roll = random() * total;
    for (let i = 0; i < species.length; i++) if ((roll -= weights[i]!) < 0) return i;
    return 0;
  };
  const out = placed.map((p) => {
    const i = pick();
    return make(p, species[i]!, i);
  });
  // Kinds that flash briefly are dark most of the time: there are more of them, so as many shine at once.
  for (const p of placed) {
    const i = pick();
    const s = species[i]!;
    if (!BRIEF.includes(s.blink) || random() > 0.8) continue;
    const twin: Particle = { ...p, x: p.x + (random() - 0.5) * 160 * area.k, y: area.horizon + (0.05 + random() * 0.8) * area.groundDepth * 0.8, delay: -random() * 11 };
    out.push(make(twin, s, i));
  }
  // A swarm of the synchronous kind, gathered in one stretch of the ground.
  const sync = species.findIndex((s) => s.sync);
  if (sync !== -1) {
    const cx = area.visible * (0.15 + random() * 0.7);
    for (let i = 0; i < area.extra; i++) {
      const p: Particle = {
        kind: 'firefly',
        x: cx + (random() - 0.5) * area.visible * 0.35,
        y: area.horizon + (0.1 + random() * 0.7) * area.groundDepth * 0.8,
        size: 2.5 * area.k,
        duration: 5 + random() * 6,
        delay: -random() * 11,
        drift: (random() - 0.5) * 50,
      };
      out.push(make(p, species[sync]!, sync));
    }
  }
  return out;
}
