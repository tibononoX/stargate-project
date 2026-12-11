// The land round the ear, as it answers sounds (docs/SOUND_PLAN.md, "The spatial sound engine"): every slope within a few kilometres that faces the ear
// and stands over it sends sound back, late and from its own side; a sound's early echoes are its ways to each slope and on to the ear (the image
// source's idea, one bounce, the slopes found by looking out along the land); how much they close round the ear sets the late echo, how long it rings
// on and how much of it there is (a valley among cliffs, against an open plain or the sea, where nothing answers). What the 2D game took from the
// ranges it draws (ambience/world.ts `landOf`) comes here from the land itself. Pure.
import { airCutoff } from '../ambience/thunder.ts';
import type { Land } from '../ambience/world.ts';
import { NEAREST, REFERENCE, towards, type At, type Ear, type Heights, type Medium, type Way } from './paths.ts';

/** A slope that answers: which way from the ear (radians, as the ear's yaw), how far to its face (m), how much it sends back (0 to 1), where on it. */
export type Answer = { bearing: number; distance: number; strength: number; at: At };

/** How the land round the ear is looked at: in so many ways, out from so near to so far (m), in so many steps (each farther by a factor). */
export const LISTEN = { ways: 24, near: 25, far: 4000, steps: 40 } as const;

/**
 * The slopes that answer the ear: along each way out to `LISTEN.far`, the first face that rises over the ear's level towards it (its strongest step),
 * as strong as the share of the view it fills against its distance and as steep, weaker the farther (spreading out and back). Past its ridge,
 * nothing more that way. Open ground, a plain, the sea: none.
 */
export function surroundings(ear: At, ground: Heights): Answer[] {
  const out: Answer[] = [];
  const base = ground(ear.x, ear.z);
  const level = Math.max(ear.y, base + 2);
  for (let w = 0; w < LISTEN.ways; w++) {
    const bearing = (2 * Math.PI * w) / LISTEN.ways;
    const [dx, dz] = [-Math.sin(bearing), -Math.cos(bearing)];
    let best: Answer | null = null;
    let [last, lastR] = [base, 0];
    for (let k = 0; k <= LISTEN.steps; k++) {
      const r = LISTEN.near * (LISTEN.far / LISTEN.near) ** (k / LISTEN.steps);
      const h = ground(ear.x + dx * r, ear.z + dz * r);
      const slope = (h - last) / Math.max(1, r - lastR);
      const over = h - level;
      if (slope > 0.12 && over > 0) {
        const fills = Math.atan2(over, r) / (Math.PI / 4);
        const strength = Math.min(1, fills * Math.min(1, slope / 0.6) * (400 / (400 + r)));
        if (strength > (best?.strength ?? 0.01)) best = { bearing, distance: r, strength, at: { x: ear.x + dx * r, y: h - 0.4 * over, z: ear.z + dz * r } };
      } else if (best && slope < 0) break;
      [last, lastR] = [h, r];
    }
    if (best) out.push(best);
  }
  return out;
}

/** How much the land closes round the ear, 0 (open) to 1 (among cliffs). */
export const enclosureOf = (answers: readonly Answer[]) => Math.min(1, answers.reduce((a, e) => a + e.strength, 0) / 6);

/** The land a thunder rolls off, as the 2D game's mixer takes it (world.ts `Land`): the answering slopes (km), how much they close round. */
export function landHeard(answers: readonly Answer[]): Land {
  const echoes = answers.map((a) => ({ distance: a.distance / 1000, strength: 0.6 * a.strength })).filter((e) => e.strength > 0.004);
  return { echoes, enclosure: enclosureOf(answers) };
}

/** What a slope sends back of what reaches it (grass, rock, woods: on the whole). */
const SENDS_BACK = 0.5;

/** A source's early echoes off the slopes round the ear: its way to each and on to the ear, the strongest `most`. */
export function echoesOf(from: At, ear: Ear, answers: readonly Answer[], air: Medium, most: number): Way[] {
  return answers
    .map((a) => {
      const way = Math.hypot(a.at.x - from.x, a.at.y - from.y, a.at.z - from.z) + Math.hypot(a.at.x - ear.x, a.at.y - ear.y, a.at.z - ear.z);
      return { delay: way / Math.max(1, air.speed), gain: SENDS_BACK * a.strength * (REFERENCE / Math.max(NEAREST, way)), cutoff: Math.min(6000, airCutoff((way / 1000) * air.absorb)), towards: towards(ear, a.at) };
    })
    .sort((a, b) => b.gain - a.gain)
    .slice(0, most);
}

/**
 * The late echo where the ear is: how long it rings on (s), how soon it starts (s), how bright: a little in the open (the ground, the air's own
 * scattering), longer and stronger as the land closes round, as the 2D game's open places are (ambience/world.ts `spaceOf`).
 */
export function lateOf(answers: readonly Answer[]): { decay: number; predelay: number; brightness: number; send: number } {
  const closed = enclosureOf(answers);
  const near = answers.length ? Math.min(...answers.map((a) => a.distance)) : 400;
  return { decay: 0.9 + 3.2 * closed, predelay: Math.min(0.35, 0.02 + (2 * near) / 343 / 6), brightness: 0.35 + 0.25 * closed, send: 0.05 + 0.25 * closed };
}

/**
 * How much of a late echo a source has against its direct sound, by its distance (m): past the distance at which both are as loud (the critical
 * distance, a few tens of metres outdoors) the echo stays as the direct sound falls.
 */
export const reverberant = (distance: number) => Math.min(4, Math.sqrt(Math.max(NEAREST, distance) / REFERENCE));
