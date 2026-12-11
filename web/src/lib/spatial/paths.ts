// The ways a sound takes from where it is made to the ear, in a 3D world (docs/SOUND_PLAN.md, "The spatial sound engine"). Each way is what outdoor
// acoustics reckons with (ISO 9613-2's terms): its length (geometric spreading, as 1/r, and its delay at the speed of sound: a moving ear or source
// hears its pitch move by it, Doppler's, with nothing more to do), the air on the way (ISO 9613-1's absorption, thunder.ts `airCutoff`), a hill in
// between (a thin screen's diffraction, Maekawa's chart as noise barriers use it), the ground's own bounce (the two-ray model: a second, fainter
// and duller copy just after the first), and where it comes from to the ear (its frame). Pure: the land is a function given.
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
/** A way a sound takes: how late (s), its gain (against its source's own level at `REFERENCE`), the highs it keeps (Hz), where it reaches the ear from. */
export type Way = { delay: number; gain: number; cutoff: number; towards: Towards };

/** The distance a source's own level is given at (m): the game's recordings of the gate are heard as they are from about this far, the 2D game's ear. */
export const REFERENCE = 9;
/** Within this the source is no point (m): no louder nearer. */
export const NEAREST = 2;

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

/** The straight way from a source to the ear, over the land between. */
export function direct(from: At, ear: Ear, ground: Heights, air: Medium): Way & { distance: number; over: number } {
  const distance = Math.hypot(from.x - ear.x, from.y - ear.y, from.z - ear.z);
  const over = blocking(from, ear, ground);
  const screen = screened(over);
  return {
    distance,
    over,
    delay: distance / Math.max(1, air.speed),
    gain: (REFERENCE / Math.max(NEAREST, distance)) * 10 ** (-screen.loss / 20),
    cutoff: Math.min(20000, airCutoff((distance / 1000) * air.absorb), screen.cutoff),
    towards: towards(ear, from),
  };
}

/**
 * The ground's bounce (the two-ray model): the sound off the ground half way, as from the source's mirror under it. Soft ground (grass, snow: `soft`
 * 1) sends back little and dull, hard ground (rock, ice, water: 0) much: its share of the direct's level. None once either end is high over it (it is
 * then a late echo of its own, too faint to matter) or the land is not seen between.
 */
export function bounce(from: At, ear: Ear, ground: Heights, air: Medium, soft: number): Way | null {
  const [gs, ge] = [ground(from.x, from.z), ground(ear.x, ear.z)];
  const [hs, he] = [from.y - gs, ear.y - ge];
  if (hs < 0 || he < 0 || hs + he > 120) return null;
  const across = Math.hypot(from.x - ear.x, from.z - ear.z);
  const way = Math.hypot(across, hs + he + Math.abs(gs - ge));
  const u = hs / Math.max(1e-6, hs + he);
  const mirror = { x: from.x + (ear.x - from.x) * u, y: gs + (ge - gs) * u, z: from.z + (ear.z - from.z) * u };
  const share = (1 - 0.75 * Math.min(1, Math.max(0, soft))) * 0.7;
  return {
    delay: way / Math.max(1, air.speed),
    gain: share * (REFERENCE / Math.max(NEAREST, way)),
    cutoff: Math.min(20000, airCutoff((way / 1000) * air.absorb), soft > 0.5 ? 2500 : 9000),
    towards: towards(ear, mirror),
  };
}
