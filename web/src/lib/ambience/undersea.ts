// The sea as it is heard with one's head under it (the owner, 2026-12-06: "redo the underwater stuff too, bubbles are too
// clear etc, it partially sounds like underwater"): a murk with no edge to anything, hollow, pressing in and letting go with
// the swell. Nothing recorded. Pure: one loop for each water, made from a seeded random (render.ts, in the worker). What is
// in the water is muffled by it too: world.ts MURK, the mixer's water filter (engine.ts).
import { Field, between, scaled } from './waterDrops.ts';

export type Water = 'seaReef' | 'seaKelp' | 'seaDeep';
/** Nothing of it over a kilohertz or two. */
export const SEA_RATE = 8000;
export const SEA_SECONDS = 31;

/** Each water: its hollows' pitches (Hz), how many swells pass over in the loop and how hard they press, how much of it all but still murk. */
const WATERS: Record<Water, { hollows: readonly [number, number, number]; swells: number; press: number; low: number; gulps: number; sand: number; slaps: number }> = {
  seaReef: { hollows: [105, 225, 410], swells: 4, press: 1, low: 170, gulps: 0.35, sand: 1, slaps: 0.5 },
  seaKelp: { hollows: [80, 170, 310], swells: 3, press: 0.75, low: 130, gulps: 0.18, sand: 0.35, slaps: 0.15 },
  seaDeep: { hollows: [46, 93, 178], swells: 2, press: 0.4, low: 85, gulps: 0, sand: 0, slaps: 0 },
};

/** A water's loop, stereo: the two ears nearly alike (under water a sound comes from nowhere). */
export function seaLoop(water: Water, random: () => number, rate = SEA_RATE, seconds = SEA_SECONDS): [Float32Array, Float32Array] {
  const w = WATERS[water];
  const n = Math.round(rate * seconds);
  const join = Math.round(rate);
  const field = new Field(rate, seconds, random);
  const wave = (turns: number, i: number, phase: number) => Math.sin((2 * Math.PI * turns * i) / n + phase);
  // The swell: pressing in over a second or three, drawing back slower; no two alike.
  const swells = Array.from({ length: w.swells }, (_, k) => ({ at: ((k + 0.25 * (random() - 0.5)) * n) / w.swells, size: between(random, 0.55, 1), rise: between(random, 1.8, 3.2) * rate, fall: between(random, 2.8, 4.6) * rate }));
  const pressed = (i: number) => {
    let a = 0;
    for (const s of swells) {
      const x = (((i - s.at) % n) + n) % n;
      a += s.size * (x < s.rise ? 0.5 - 0.5 * Math.cos((Math.PI * x) / s.rise) : x < s.rise + s.fall ? 0.5 + 0.5 * Math.cos((Math.PI * (x - s.rise)) / s.fall) : 0);
    }
    return Math.min(1.2, a);
  };
  const phases = Array.from({ length: 12 }, () => random() * 6.28);
  const shared = new Float32Array(n + join);
  for (let i = 0; i < shared.length; i++) shared[i] = random() * 2 - 1;
  const k = 1 - Math.exp((-2 * Math.PI * w.low) / rate);
  [field.left, field.right].forEach((out, ear) => {
    const made = new Float32Array(n + join);
    let [a, b, press] = [0, 0, 0];
    const hollows = w.hollows.map(() => ({ y1: 0, y2: 0, a1: 0, a2: 0, g: 0 }));
    for (let i = 0; i < made.length; i++) {
      if (i % 64 === 0) {
        press = pressed(i % n);
        // The hollows drift, and open as the swell presses in.
        hollows.forEach((h, j) => {
          const f = w.hollows[j]! * (1 + 0.16 * wave(3 + 2 * j, i, phases[j]!) + 0.09 * wave(7 + 3 * j, i, phases[j + 3]! + 0.5 * ear) + 0.3 * w.press * press);
          const r = Math.exp((-Math.PI * f) / 5 / rate);
          h.a1 = 2 * r * Math.cos((2 * Math.PI * f) / rate);
          h.a2 = -r * r;
          h.g = (1 - r) * 2.2;
        });
      }
      const x = 0.8 * shared[i]! + 0.6 * (random() * 2 - 1);
      a += k * (x - a);
      b += k * (a - b);
      let v = 3.2 * b * (0.6 + 0.7 * w.press * press);
      hollows.forEach((h, j) => {
        const y = h.g * x + h.a1 * h.y1 + h.a2 * h.y2;
        h.y2 = h.y1;
        h.y1 = y;
        v += [0.9, 0.75, 0.4][j]! * y * (0.35 + 1.1 * w.press * press) * (1 + 0.5 * wave(5 + 4 * j, i, phases[j + 6]!));
      });
      made[i] = v;
    }
    for (let i = 0; i < n; i++) out[i] = i < join ? made[i]! * Math.sqrt(i / join) + made[n + i]! * Math.sqrt(1 - i / join) : made[i]!;
  });
  const at = (perSecond: number, each: (t: number) => void) => {
    for (let c = Math.round(perSecond * seconds); c > 0; c--) each(random() * seconds);
  };
  // Air gulped down somewhere, a great slow bubble or two; the sand drawn over the bottom by the swell; a wave's weight falling
  // on the surface overhead.
  at(w.gulps, (t) => {
    for (let c = 1 + Math.floor(3 * random()), s = t; c > 0; c--, s += between(random, 0.09, 0.3)) blub(field, s, between(random, 0.12, 0.35), between(random, -0.2, 0.2), scaled(random, 0.011, 0.03));
  });
  at(170 * w.sand, (t) => {
    const p = pressed(Math.round(t * rate));
    if (random() < p * p) field.burst(t, between(random, 0.006, 0.03), between(random, -0.3, 0.3), scaled(random, 0.004, 0.02), 350, 1300, 0.004);
  });
  at(w.slaps, (t) => field.burst(t, between(random, 0.08, 0.3), between(random, -0.15, 0.15), between(random, 0.08, 0.2), 35, between(random, 90, 210), 0.03));
  return [field.left, field.right];
}

/**
 * A bubble heard under water: no plink. It tears loose, wobbles and slides up in pitch, round and dull, its halves beating
 * against each other, with neither a start nor an end to it.
 */
export function blub(field: Field, at: number, gain: number, pan: number, radius: number) {
  const { random } = field;
  const torn = Math.max(1, (radius / 0.006) ** 0.75);
  field.bubble(at, gain, pan, radius, between(random, 0.12, 0.4), torn);
  field.bubble(at + between(random, 0.004, 0.02), 0.7 * gain, pan, radius * between(random, 1.08, 1.4), between(random, 0.1, 0.35), torn);
  if (random() < 0.5) field.bubble(at + between(random, 0.02, 0.06), 0.4 * gain, pan, radius * between(random, 0.6, 0.85), between(random, 0.1, 0.4), torn);
}
