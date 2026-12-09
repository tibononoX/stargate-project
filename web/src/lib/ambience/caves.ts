// What makes one cave sound unlike another (the owner, 2026-12-06: "do they always have the dripping sound tho? If so, make
// it varied, not all caves should have it"): the water each has, and its small events, made whole from a seed (render.ts, in
// the worker). Nothing recorded. The ringing is the cave's own echo (world.ts CAVE_SPACES).
import { gateTemperature, yearOf, normalizedGases, seededRandom, type Environment, type Variant } from '@stargate/shared';
import { Field, between, plunge, scaled, spray } from './waterDrops.ts';

/** A cave's water: none; a lone drop every few seconds or more; drip points all round; a stream in its passages. */
export type CaveWater = 'dry' | 'damp' | 'wet' | 'stream';

/** How many rock caves of each look are dry, damp, wet (the rest have a stream). Fungi need some; by the magma little is left. */
const WATER: Record<string, readonly [dry: number, damp: number, wet: number]> = {
  dark: [0.3, 0.2, 0.32],
  crystals: [0.22, 0.25, 0.38],
  fungi: [0, 0.35, 0.45],
  magma: [0.6, 0.4, 0],
  shaft: [0.25, 0.25, 0.33],
};

/** A rock cave's water, by its seed: none where its world has none, or it is frozen or boiled away; oftener dry under a dry sky. */
export function caveWater(env: Environment, seed: number, variant: Variant): CaveWater {
  const warmth = gateTemperature(env, yearOf(env, seed).tilt);
  const vapour = normalizedGases(env.atmosphere).h2o;
  const none = vapour < 0.0003 || warmth < -3 || warmth > 110;
  if (none) return variant === 'fungi' ? 'damp' : 'dry';
  const [dry, damp, wet] = WATER[variant] ?? WATER.dark!;
  const roll = seededRandom(seed, 607)() * (vapour < 0.004 ? 0.55 : 1);
  return roll < dry ? 'dry' : roll < dry + damp ? 'damp' : roll < dry + damp + wet ? 'wet' : 'stream';
}

/**
 * A cave's events: one `drop` of a lone drip point (`seed` the point, always about the same drop); a `stone` (a pebble
 * tumbling, grit trickling, the rock settling); hot rock cracking (`spall`); a drop on it (`sizzle`); hoar frost breaking off
 * and tinkling down (`frost`).
 */
export type CaveEvent = { of: 'drop' | 'stone' | 'spall' | 'sizzle' | 'frost'; seed: number };
export const CAVE_SECONDS: Record<CaveEvent['of'], number> = { drop: 1.6, stone: 3.4, spall: 2.6, sizzle: 2.4, frost: 2.8 };

export const isCaveEvent = (event: { of: string }): event is CaveEvent => event.of in CAVE_SECONDS;

export function caveEvent(event: CaveEvent, rate: number): [Float32Array, Float32Array] {
  const random = seededRandom(event.seed, 83);
  const field = new Field(rate, CAVE_SECONDS[event.of], random);
  const near = () => between(random, -0.25, 0.25);
  const grit = (from: number, count: number, over: number, gain: number) => {
    for (let k = 0; k < count; k++) field.burst(from + over * random() ** 1.4, gain * between(random, 0.1, 1, 2), near(), scaled(random, 0.0003, 0.0011), 1400, scaled(random, 4000, 9000));
  };
  switch (event.of) {
    case 'drop':
      if (random() < 0.7) {
        // Into a pool: the bubble it closes on, its spray.
        const radius = scaled(random, 0.0011, 0.0034);
        plunge(field, 0.02, 1, 0, { radius: [radius, radius], often: 1, splash: 0.22, after: [0.014, 0.03] });
        spray(field, 0.02, 0.2, 0, 3, 0.2);
      } else {
        field.burst(0.02, 1.1, 0, scaled(random, 0.0008, 0.002), 600, 4500, 0.0004);
        field.knock(0.02, 0.3, 0, [[between(random, 450, 1200), 1, 1]]);
        spray(field, 0.02, 0.3, 0, 3, 0.1);
      }
      break;
    case 'stone': {
      const what = random();
      if (what < 0.5) {
        // A pebble: bouncing down, quicker and smaller, at its own note.
        const f = scaled(random, 1300, 3600);
        for (let t = 0.05, a = 1, gap = between(random, 0.22, 0.42); t < 2.7 && a > 0.04; t += gap * between(random, 0.75, 1.25), gap *= between(random, 0.78, 1), a *= between(random, 0.62, 0.95)) {
          const struck = f * between(random, 0.82, 1.2);
          field.knock(t, a, near(), [[struck, between(random, 2.5, 5), 1], [struck * 1.83, 3, 0.5], [struck * 0.31, 1, 0.5]]);
          field.burst(t, 0.8 * a, near(), 0.0007, 1200, 9000);
        }
      } else if (what < 0.85) grit(0.05, 35 + Math.floor(90 * random()), between(random, 0.7, 2.2), 1);
      else {
        // The rock settling, deep in it; a little grit shaken loose.
        field.knock(0.05, 2.4, 0, [[between(random, 42, 75), 2, 1], [between(random, 95, 150), 1.5, 0.5]]);
        field.burst(0.05, 0.8, 0, 0.05, 40, 260, 0.004);
        grit(0.3, 25, 1.4, 0.35);
      }
      break;
    }
    case 'spall': {
      const f = scaled(random, 700, 1900);
      field.burst(0.05, 3, 0, 0.0022, 500, 9000);
      field.knock(0.05, 1.5, 0, [[f, 2.5, 1], [f * 2.3, 3, 0.6], [f * 0.23, 1.2, 0.8]]);
      grit(0.12, 12 + Math.floor(25 * random()), between(random, 0.5, 1.4), 0.6);
      break;
    }
    case 'sizzle':
      // A drop on hot rock: its pat, then boiling away, sputtering.
      field.burst(0.05, 1.2, 0, 0.0015, 600, 5000);
      field.burst(0.07, 0.35, 0, between(random, 0.14, 0.3), 2200, 8000, 0.03);
      for (let k = 14 + Math.floor(14 * random()); k > 0; k--) field.burst(0.07 + 0.8 * random() ** 1.8, between(random, 0.15, 0.7), near(), scaled(random, 0.001, 0.006), 1800, 8000);
      break;
    case 'frost':
      // A feather of hoar: splinters of ice, each a tiny bar, ringing as they land.
      for (let k = 3 + Math.floor(9 * random()); k > 0; k--) {
        const f = scaled(random, 3200, 8500);
        field.knock(0.05 + 1.5 * random() ** 1.5, between(random, 0.15, 1, 1.5), between(random, -0.5, 0.5), [[f, between(random, 9, 26), 1], [f * 1.38, 10, 0.3]]);
      }
      break;
  }
  return [field.left, field.right];
}
