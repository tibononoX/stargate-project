// The ways a sound takes from where it is made to the ear, in a 3D world (docs/SOUND_PLAN.md, "The spatial sound engine"). Each way is what outdoor
// acoustics reckons with (ISO 9613-2's terms): its length (geometric spreading, as 1/r, and its delay at the speed of sound: a moving ear or source
// hears its pitch move by it, Doppler's, with nothing more to do), the air on the way (ISO 9613-1's absorption, thunder.ts `airCutoff`), a hill in
// between (a thin screen's diffraction, Maekawa's chart as noise barriers use it), the ground under it (`groundOf`: as ISO 9613-2 has it, a loss
// in the middle octaves over soft ground, never a copy heard apart), and where it comes from to the ear (its frame). Pure: the land is a function given.
import { airCutoff } from '../ambience/thunder.ts';

/** A place in the chart's frame: x across, y up, z out of the gate's front (m). */
export type At = { x: number; y: number; z: number };
/** The ear: where it is and which way it faces (`yaw`, radians: 0 looking along -z; positive turning left, as the free camera's). */
export type Ear = At & { yaw: number };
/** The land's height at a place of the chart (m). */
export type Heights = (x: number, z: number) => number;
/** What the air does to sound there: how much faster than Earth's it takes the highs, how fast sound goes (m/s). */
export type Medium = { absorb: number; speed: number };
/** Where something is from the ear, in the ear's frame: to its right, up, ahead (m). */
export type Towards = readonly [right: number, up: number, ahead: number];
/**
 * A way a sound takes: how late (s), its gain (against its source's own level at `REFERENCE`), the highs it keeps (Hz), where it reaches the ear from,
 * and how much soft ground under it takes of its middle octaves (dB, `groundOf`; none: 0).
 */
export type Way = { delay: number; gain: number; cutoff: number; towards: Towards; ground?: number };

/** The distance a source's own level is given at (m): the game's recordings of the gate are heard as they are from about this far, the 2D game's ear. */
export const REFERENCE = 9;
/** Within this the source is no point (m): no louder nearer. */
export const NEAREST = 2;
/** How a sound's recording is heard: as it is from `reference` m, no louder within `nearest` m. */
export type Heard = { reference: number; nearest: number };
export const AS_THE_GATE: Heard = { reference: REFERENCE, nearest: NEAREST };
/**
 * What one does and touches (the DHD's keys, one's own steps): their recordings, and the 2D game's mix of them, heard as they are from where a
 * third-person camera usually is (tuner/camera/rig.ts `RIG_DEFAULTS.far`, 6 m), louder nearer, up to twice as loud (`nearest` 3 m).
 */
export const AS_AT_HAND: Heard = { reference: 6, nearest: 3 };

export function towards(ear: Ear, at: At): Towards {
  const [dx, dy, dz] = [at.x - ear.x, at.y - ear.y, at.z - ear.z];
  const [s, c] = [Math.sin(ear.yaw), Math.cos(ear.yaw)];
  // (Looking along (-sin yaw, -cos yaw), its right (cos yaw, -sin yaw).)
  return [dx * c - dz * s, dy, -dx * s - dz * c];
}

/** How far the land stands over the straight line between two places, at its highest (m; 0 or less: clear), looked at in `steps`, the ends left out. */
export function blocking(from: At, to: At, ground: Heights, steps = 24): number {
  let most = -Infinity;
  for (let k = 1; k < steps; k++) {
    const u = k / steps;
    most = Math.max(most, ground(from.x + (to.x - from.x) * u, from.z + (to.z - from.z) * u) - (from.y + (to.y - from.y) * u));
  }
  return most;
}

/**
 * What a ridge between takes, by how far it stands over the line (m): Maekawa's loss for a mid frequency (some 500 Hz), 5 dB as it just touches
 * the line, 20 at most outdoors (a hill's top is no thin screen: the sound comes round it too), and the highs it lets over (diffraction bends the
 * low ones far more).
 */
export function screened(over: number): { loss: number; cutoff: number } {
  if (over <= 0) return { loss: 0, cutoff: Infinity };
  return { loss: Math.min(20, 5 + 9 * Math.log10(1 + 4 * over)), cutoff: Math.max(280, 3200 / (1 + 0.6 * over)) };
}

/** The straight way from a source to the ear, over the land between (`soft`: how soft the ground is, 0 rock to 1 grass or snow). */
export function direct(from: At, ear: Ear, ground: Heights, air: Medium, soft = 0, heard: Heard = AS_THE_GATE): Way & { distance: number; over: number } {
  const distance = Math.hypot(from.x - ear.x, from.y - ear.y, from.z - ear.z);
  const over = blocking(from, ear, ground);
  const screen = screened(over);
  return {
    distance,
    over,
    delay: distance / Math.max(1, air.speed),
    gain: (heard.reference / Math.max(heard.nearest, distance)) * 10 ** (-screen.loss / 20),
    cutoff: Math.min(20000, airCutoff((distance / 1000) * air.absorb), screen.cutoff),
    towards: towards(ear, from),
    ground: groundOf(from, ear, ground, soft),
  };
}

/** Where soft ground takes most (Hz): the ground dip of grass and snow, a broad one (`GROUND_Q`) over the low middle octaves (ISO 9613-2: 125 to 500 Hz). */
export const GROUND_DIP = 350;
export const GROUND_Q = 0.6;

/**
 * How much the ground under a way takes of its middle octaves (dB, 0 or more): ISO 9613-2's ground term, which reckons the ground's reflection with
 * the direct sound as energy in octave bands, never as a second sound heard apart (a single copy a few milliseconds behind, as the two-ray model
 * draws it for a point, colours a sound as a pipe would: the gate's ring is metres wide, its sound comes from all of it, and its recordings carry
 * their own floor). Hard ground (rock, ice, salt, water: `soft` 0) gives back all of it: nothing to take. Soft ground (grass, snow: 1) takes more the
 * longer the way runs close over it, levelling off past some 150 m (ISO 9613-2's 1 - e^(-d/50)) at some 6.6 dB, 8 a kilometre on; all of it while
 * the way grazes the ground (its heights a tenth of its length or less), none once it comes down to it steeper than a third.
 */
export function groundOf(from: At, ear: At, ground: Heights, soft: number): number {
  const s = Math.min(1, Math.max(0, soft));
  if (s <= 0) return 0;
  const high = Math.max(0, from.y - ground(from.x, from.z)) + Math.max(0, ear.y - ground(ear.x, ear.z));
  const across = Math.hypot(from.x - ear.x, from.z - ear.z);
  if (across <= 0) return 0;
  const graze = Math.min(1, Math.max(0, (0.35 - high / across) / 0.25));
  const far = 2 * Math.min(1, Math.max(0, Math.log10(across / 150)));
  return s * graze * Math.min(10, Math.max(0, 8 * (1 - Math.exp(-across / 50)) - 1.4 + far));
}
