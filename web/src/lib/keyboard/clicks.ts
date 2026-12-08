// The SGC's keyboard heard (the owner's request, 2026-12-07: "make the sgc keyboard key click"): an old PC's, so not a switch's click but
// plastic: the key's stem sliding down, the cap striking the plate over its rubber dome, the case and the desk answering; then, let go, the
// lighter clack of the cap back against its top. Enter is big: lower, its wire rattling. Nothing recorded: one strip of takes made from a seeded
// random (ambience/render.ts, in the worker). It is played with the gate's own sounds, near the ear, through the place (audio.ts keyStroke):
// its air, its echo, none without air. Pure.
import { seededRandom } from '@stargate/shared/random';
import { Field, between, scaled } from '../ambience/waterDrops.ts';

/** A key going down or coming back up: which (its number on the board), whether it is a big one, where it is across the board (-1 to 1), how loud against the player's own finger, so long from now (ms). */
export type KeyStroke = { way: 'down' | 'up'; key: number; big: boolean; pan: number; level?: number; after?: number };

/** The strip: so many takes of each, one after the other, each in its own span (s). */
export const KEY_RATE = 48000;
export const KEY_SPAN = 0.16;
const TAKES = { key: 8, big: 4 } as const;
const TOTAL = 2 * (TAKES.key + TAKES.big);

/** Where a take is in the strip (its number). */
const placeOf = (way: KeyStroke['way'], big: boolean, take: number) => (big ? 2 * TAKES.key : 0) + (way === 'up' ? TAKES[big ? 'big' : 'key'] : 0) + take;

/** A fingertip's press on the gate's bus: some 15 dB under a DHD's recorded press there (its loudest 50 ms), its highs still well over the SGC's alarm and the ring turning. */
export const KEY_LEVEL = 1.1;
/** Someone else's press, seen on one's own board. */
export const OTHERS_KEY = 0.5;
/** How long a key worked without a pointer (the keyboard, a screen reader; someone else's) stays down, ms. */
export const KEY_HELD = 75;
/** The soonest a key is heard coming back up after it went down, ms (a tap on a touchpad lets go at once: no key can). */
export const KEY_LEAST = 45;

/** What plays for a stroke: which take (never twice the same running for a key: `random`), its pitch (each key its own, a little), its loudness and side. */
export function strokeOf(stroke: KeyStroke, random: () => number): { at: number; pace: number; level: number; pan: number } {
  const take = Math.min(TAKES[stroke.big ? 'big' : 'key'] - 1, Math.floor(random() * TAKES[stroke.big ? 'big' : 'key']));
  const own = ((Math.imul(stroke.key + 1, 0x9e3779b1) >>> 0) % 997) / 997;
  return {
    at: placeOf(stroke.way, stroke.big, take) * KEY_SPAN,
    pace: 0.94 + 0.12 * own,
    level: KEY_LEVEL * (stroke.level ?? 1) * (0.85 + 0.3 * random()),
    pan: 0.4 * Math.max(-1, Math.min(1, stroke.pan)),
  };
}

/**
 * The key someone else has just pressed, as it lights on one's own board: one newly lit that isn't among one's `own` presses. None when several
 * light at once (the computer dialling a whole address, the board of a gate already dialling).
 */
export function pressedByAnother(before: readonly number[], now: readonly number[], own: readonly number[]): number | null {
  const lit = now.filter((k) => !before.includes(k));
  return lit.length === 1 && !own.includes(lit[0]!) ? lit[0]! : null;
}

/** One take from `at` s: what the cap strikes, and what answers. */
function take(field: Field, at: number, way: KeyStroke['way'], big: boolean) {
  const { random } = field;
  const down = way === 'down';
  const low = big ? 0.72 : 1;
  const gain = (down ? 1 : 0.62) * (big ? 1.15 : 1);
  // The stem sliding in its sleeve.
  const slide = down ? between(random, 0.007, 0.012) : between(random, 0.004, 0.007);
  field.rub(at, slide, 0.16 * gain, 0, 1800 * low, 6500, (u) => Math.sin(Math.PI * u ** 1.5), 0.7, 700);
  const hit = at + slide;
  const strike = (t: number, a: number) => {
    field.burst(t, 1.5 * a, 0, down ? 0.0007 : 0.0005, down ? 700 : 1400, down ? 7500 : 10000, 0.00006);
    const cap = scaled(random, down ? 1750 : 2500, down ? 2300 : 3200) * low;
    // (Dead plastic: several notes close together, none of them sung.)
    field.knock(t, a, 0, [
      [cap, between(random, 4, 6), 0.42],
      [cap * between(random, 1.16, 1.3), between(random, 4, 6), 0.34],
      [cap * between(random, 1.7, 2.1), between(random, 6, 9), down ? 0.3 : 0.36],
      [cap * between(random, 2.7, 3.4), between(random, 7, 10), 0.16],
    ]);
    field.burst(t, 0.55 * a, 0, down ? 0.0045 : 0.003, 1100 * low, 5200, 0.0003);
  };
  strike(hit, gain);
  // The plate and the hollow case under it, the desk under that.
  field.knock(hit + 0.0003, gain * (down ? 0.42 : 0.2), 0, [[scaled(random, 430, 560) * low, 1.7, 1], [scaled(random, 880, 1100) * low, 2.4, 0.8]]);
  if (down) field.knock(hit, 0.22 * gain, 0, [[scaled(random, 170, 220) * low, 0.9, 1]]);
  // The cap rattling a little as it settles.
  for (let k = 1 + Math.floor(2 * random()), t = hit; k > 0; k--) strike((t += between(random, 0.005, 0.011)), gain * between(random, 0.06, 0.2));
  // A big key's wire.
  if (big) for (let k = 2 + Math.floor(3 * random()), t = hit; k > 0; k--) field.knock((t += between(random, 0.003, 0.014)), gain * between(random, 0.05, 0.14), 0, [[scaled(random, 3100, 5200), between(random, 6, 12), 1]]);
}

/** Every take, one after the other: one channel. */
export function keyStrip(): Float32Array {
  const field = new Field(KEY_RATE, TOTAL * KEY_SPAN, seededRandom(0x5a17, 31));
  for (const big of [false, true]) {
    for (const way of ['down', 'up'] as const) {
      for (let n = 0; n < TAKES[big ? 'big' : 'key']; n++) take(field, placeOf(way, big, n) * KEY_SPAN + 0.001, way, big);
    }
  }
  return field.left;
}
