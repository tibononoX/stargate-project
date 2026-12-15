// The land round the ear, as it answers sounds (docs/SOUND_PLAN.md, "The spatial sound engine"): every slope within a few kilometres that faces the ear
// and stands over it sends sound back, late and from its own side; a sound's early echoes are its ways to each slope and on to the ear (the image
// source's idea, one bounce, the slopes found by looking out along the land); how much they close round the ear sets the late echo, how long it rings
// on and how much of it there is (a valley among cliffs, against an open plain or the sea, where nothing answers). What the 2D game took from the
// ranges it draws (ambience/world.ts `landOf`) comes here from the land itself. Pure.
import { airCutoff } from '../ambience/thunder.ts';
import type { Land } from '../ambience/world.ts';
import { AS_THE_GATE, NEAREST, REFERENCE, blocking, screened, towards, type At, type Ear, type Heard, type Heights, type Medium, type Way } from './paths.ts';

/** A slope that answers: which way from the ear (radians, as the ear's yaw), how far to its face (m), how much it sends back (0 to 1), where on it. */
export type Answer = { bearing: number; distance: number; strength: number; at: At };

/**
 * How the land round the ear is looked at: in so many ways, out from so near to so far (m), in so many steps (each farther by a factor); not at all from
 * so high (m) over the ground under it: no land that near rises so far.
 */
export const LISTEN = { ways: 24, near: 25, far: 4000, steps: 40, over: 20_000 } as const;

/**
 * The slopes that answer the ear: along each way out to `LISTEN.far`, the first face that rises over the ear's level towards it (its strongest step),
 * as strong as the share of the view it fills against its distance and as steep, weaker the farther (spreading out and back). Past its ridge,
 * nothing more that way. Open ground, a plain, the sea: none.
 */
export function surroundings(ear: At, ground: Heights): Answer[] {
  const out: Answer[] = [];
  const base = ground(ear.x, ear.z);
  if (ear.y - base > LISTEN.over) return out;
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

/** How much land answers round the ear, 0 (open) to 1 (among cliffs): all of it, whichever way (the thunder's roll, `landHeard`). */
export const enclosureOf = (answers: readonly Answer[]) => Math.min(1, answers.reduce((a, e) => a + e.strength, 0) / 6);

/**
 * How much the land closes round the ear, 0 to 1, as a late echo needs it: land facing land, a sound going back and forth between them (a valley,
 * a gorge). Each slope counts only as much as what stands across from it (within an eighth of a turn of the way opposite): a lone cliff on one side
 * sends its echo back, and that is all.
 */
export function closedOf(answers: readonly Answer[]): number {
  let sum = 0;
  for (const a of answers) {
    let across = 0;
    for (const b of answers) {
      const off = ((((b.bearing - a.bearing - Math.PI) % (2 * Math.PI)) + 3 * Math.PI) % (2 * Math.PI)) - Math.PI;
      if (Math.abs(off) <= Math.PI / 4) across = Math.max(across, b.strength);
    }
    sum += Math.min(a.strength, across);
  }
  return Math.min(1, sum / 4);
}

/** The land a thunder rolls off, as the 2D game's mixer takes it (world.ts `Land`): the answering slopes (km), how much they close round. */
export function landHeard(answers: readonly Answer[]): Land {
  const echoes = answers.map((a) => ({ distance: a.distance / 1000, strength: 0.6 * a.strength })).filter((e) => e.strength > 0.004);
  return { echoes, enclosure: enclosureOf(answers) };
}

/** What a slope sends back of what reaches it (grass, rock, woods: on the whole). */
const SENDS_BACK = 0.5;

/** How far the land may stand over a way to a slope before it counts as in the way (m): the slope's own face, bulging where the way ends on it. */
const ON_THE_FACE = 1.5;
/** Where a way to a slope ends, to see what stands across it: on its face, over its ground (its echo comes back from under it, `Answer.at`). */
const onTheFace = (ground: Heights, at: At): At => ({ x: at.x, y: ground(at.x, at.z) + 1, z: at.z });

/** How far the land stands over a source's way to each slope and on to the ear, at its highest (m; 0 or less: clear): what its echoes are muffled by. */
export const waysOver = (from: At, ear: At, answers: readonly Answer[], ground: Heights): number[] =>
  answers.map((a) => {
    const face = onTheFace(ground, a.at);
    return Math.max(blocking(from, face, ground, 12), blocking(face, ear, ground, 12)) - ON_THE_FACE;
  });
/**
 * A source's early echoes off the slopes round the ear: its way to each and on to the ear, the strongest `most`; a ridge across either leg of it
 * muffles it as it does the straight way (`screened`): a gate behind a hill is not heard louder off the slopes that cannot see it. `ground`: the land, or
 * what stands over each way as last looked at (`waysOver`).
 */
export function echoesOf(from: At, ear: Ear, answers: readonly Answer[], air: Medium, most: number, ground?: Heights | readonly number[], heard: Heard = AS_THE_GATE): Way[] {
  const overs = typeof ground === 'function' ? waysOver(from, ear, answers, ground) : ground;
  return answers
    .map((a, i) => {
      const way = Math.hypot(a.at.x - from.x, a.at.y - from.y, a.at.z - from.z) + Math.hypot(a.at.x - ear.x, a.at.y - ear.y, a.at.z - ear.z);
      const screen = screened(overs?.[i] ?? 0);
      return {
        delay: way / Math.max(1, air.speed),
        gain: SENDS_BACK * a.strength * (heard.reference / Math.max(heard.nearest, way)) * 10 ** (-screen.loss / 20),
        cutoff: Math.min(6000, airCutoff((way / 1000) * air.absorb), screen.cutoff),
        towards: towards(ear, a.at),
      };
    })
    .sort((a, b) => b.gain - a.gain)
    .slice(0, most);
}

/**
/** Under this (`closedOf`) the land round the ear rings on with no late echo: the slopes' own echoes, each heard apart, are all there is. */
export const RINGS = 0.1;

/**
 * The late echo where the ear is: how long it rings on (s), how soon it starts (s, the nearest slope's way there and back), how bright, how much of
 * it. The open air has none (the owner, 2026-12-11: "in open space [it] sounds absurdly reverberated"): nothing round sends a sound back but the
 * slopes, each heard apart (`echoesOf`), and the sky takes all that goes up. Only as land faces land round the ear (`closedOf`: a valley, a
 * gorge) do their echoes run into one another and ring on, as long and as strong as it closes.
 */
export function lateOf(answers: readonly Answer[]): { decay: number; predelay: number; brightness: number; send: number } {
  const closed = closedOf(answers);
  if (closed < RINGS) return { decay: 0, predelay: 0, brightness: 0, send: 0 };
  const near = Math.min(...answers.map((a) => a.distance));
  return { decay: 0.8 + 2.4 * closed, predelay: (2 * near) / 343, brightness: 0.35 + 0.25 * closed, send: 0.25 * closed };
}

/**
 * How much of a late echo a source has against its direct sound, by its distance (m): the farther it is, the more of what is heard of it comes
 * round off the land, but gently outdoors (the land's echo falls with the distance too, unlike a room's even field), and twice and a half at most.
 */
export const reverberant = (distance: number) => Math.min(2.5, (Math.max(NEAREST, distance) / REFERENCE) ** 0.35);
