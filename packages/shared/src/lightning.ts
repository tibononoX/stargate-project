// A storm's lightning: when each flash comes, where it strikes, whether it reaches the ground. From the planet's seed
// and the server's time alone, so every player sees and hears the same flash. Pure.
//
// A storm is a few cells, each a place in it for some minutes, drifting with the wind. Its flashes come in episodes: one
// alone, or a cell breaking out, 3 to 14 of them seconds apart and within a kilometre or two of each other, the pace
// rising then falling, their thunders running into one long rumble; then a lull (the owner's request, 2026-12-06:
// "sometimes a lightning can be isolated, but sometimes a whole cell will break out very close in time and space").
import { seededRandom } from './random.js';

export type Flash = {
  id: number;
  /** When it starts (server time, ms). */
  at: number;
  /** Where in the view (0 left to 1 right): what is behind the viewer shows at the same side in front. */
  x: number;
  /** How far from the gate (km), and whether it strikes the ground or stays in its cloud. */
  distance: number;
  ground: boolean;
  /** Its place in its cell's outbreak (0 the first) and how many flashes it has; 1: alone. */
  nth: number;
  of: number;
};

/** An episode may start in each slot of this length (ms); it lasts at most LONGEST. */
const SLOT = 8000;
const LONGEST = 45_000;
/** The most flashes in an outbreak, the fewest. */
const MOST = 14;
const FEWEST = 3;
/**
 * No two flashes start closer than this (ms): each flickers twice, and more than three flickers in a second can harm a
 * viewer with photosensitive epilepsy.
 */
export const FLASHES_APART = 900;
/** How many cells a storm has at a time, how long each lasts (ms), how fast they drift with the wind (km a ms). */
const CELLS = 3;
const CELL_LIFE = 360_000;
const DRIFT = 8e-6;

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

/** A storm as its flashes need it: its middle `middle` km off upwind, its cells up to `spread` km round it, `rate` flashes a second at full strength; `strikes`, the share more of them that reach the ground. */
export type Storm = { seed: number; salt: number; strength: number; direction: number; middle: number; spread: number; rate: number; strikes?: number };

/** The share of episodes that are outbreaks, and how many flashes one may have over the fewest: more in a strong storm. */
const outbreakShare = (strength: number) => 0.25 + 0.25 * strength;
const outbreakRange = (strength: number) => 2 + (MOST - FEWEST - 1) * strength;
/** An episode's flashes on average (an outbreak's extra ones the floor of its range times a square: their mean). */
function meanSize(strength: number): number {
  const range = outbreakRange(strength);
  let extra = 0;
  for (let n = 1; n < range; n++) extra += 1 - Math.sqrt(n / range);
  const q = outbreakShare(strength);
  return 1 - q + q * (FEWEST + extra);
}

/**
 * An outbreak of `n` flashes: each one's moment after the first (ms: a few seconds apart at first, about one and a
 * half at its height, then slowing) and its place round the cell's middle (km), a walk through the cell.
 */
export function outbreak(random: () => number, n: number, radius = 1.2): { after: number; dx: number; dy: number }[] {
  const flashes: { after: number; dx: number; dy: number }[] = [];
  let after = 0;
  let dx = radius * (random() - 0.5);
  let dy = radius * (random() - 0.5);
  for (let k = 0; k < n; k++) {
    if (k > 0) {
      const edge = n > 2 ? Math.abs((2 * (k - 0.5)) / (n - 1) - 1) : 0;
      after += 1000 * (1 + (0.5 + 1.8 * edge ** 1.5) * Math.min(3, -Math.log(1 - random())));
      // A step to a neighbouring part of the cell, held near its middle.
      dx = 0.6 * dx + radius * (random() - 0.5) * 1.3;
      dy = 0.6 * dy + radius * (random() - 0.5) * 1.3;
    }
    if (after > LONGEST) break;
    flashes.push({ after, dx, dy });
  }
  return flashes;
}

/** A place in the storm (km from the gate: x to the right, y away from the viewer), more often near its middle than at its edge. */
function placeIn(storm: Storm, random: () => number): [number, number] {
  const rho = storm.spread * random() ** 0.7;
  const theta = 2 * Math.PI * random();
  return [-storm.middle * Math.cos(storm.direction) + rho * Math.cos(theta), -storm.middle * Math.sin(storm.direction) + rho * Math.sin(theta)];
}

/** Where one of the storm's cells is at `t`. */
function cellAt(storm: Storm, cell: number, t: number): [number, number] {
  // (Each begins its life at its own time.)
  const age = t / CELL_LIFE + cell / CELLS;
  const life = Math.floor(age);
  const [x, y] = placeIn(storm, seededRandom(Math.imul(storm.seed, 7919) ^ Math.imul(life * CELLS + cell, 0x85ebca6b), 73 + storm.salt));
  const gone = DRIFT * CELL_LIFE * (age - life - 0.5);
  return [x + gone * Math.cos(storm.direction), y + gone * Math.sin(storm.direction)];
}

/** The episode that starts in a slot, if one does: its flashes, in order. */
function episode(storm: Storm, slot: number): Flash[] {
  const strength = clamp01(storm.strength);
  const random = seededRandom(Math.imul(storm.seed, 31) ^ Math.imul(slot, 0x9e3779b1), 62 + storm.salt);
  if (random() * meanSize(strength) >= (storm.rate * strength * SLOT) / 1000) return [];
  const start = (slot + random()) * SLOT;
  const breaks = random() < outbreakShare(strength);
  const cell = Math.floor(random() * CELLS);
  // An outbreak is a cell's; a flash alone, a cell's or anywhere in the storm.
  const [cx, cy] = breaks || random() < 0.5 ? cellAt(storm, cell, start) : placeIn(storm, random);
  const size = breaks ? FEWEST + Math.floor(outbreakRange(strength) * random() ** 2) : 1;
  const flashes = outbreak(random, size, 0.8 + 0.8 * random());
  const grounds = 0.33 - 0.23 * strength + (storm.strikes ?? 0);
  return flashes.map(({ after, dx, dy }, nth) => {
    const [x, y] = [cx + dx, cy + dy];
    // A cell flashes within itself first, then strikes the ground more.
    const late = size > 1 ? 0.5 + nth / (size - 1) : 1;
    return {
      id: (slot * 16 + nth) % 0x7fffffff,
      at: start + after,
      x: 0.5 + (0.8 * Math.atan2(x, Math.abs(y))) / Math.PI,
      distance: Math.max(0.15, Math.hypot(x, y)),
      ground: random() < grounds * late,
      nth,
      of: flashes.length,
    };
  });
}

/** A storm's flashes that start in [from, to) (server time, ms), in order. */
export function flashesOf(storm: Storm, from: number, to: number): Flash[] {
  if (storm.strength <= 0 || to <= from) return [];
  const all: Flash[] = [];
  for (let slot = Math.floor((from - LONGEST - FLASHES_APART) / SLOT); slot * SLOT < to; slot++) all.push(...episode(storm, slot));
  all.sort((a, b) => a.at - b.at);
  // (Two episodes at once: one of two flashes too close goes.)
  return all.filter((f, i) => f.at >= from && f.at < to && (i === 0 || f.at - all[i - 1]!.at >= FLASHES_APART));
}

/** The way a planet's weather comes from: its prevailing wind (as weather.ts windAt's, radians in the view's frame). */
export const prevailingWind = (seed: number) => seededRandom(seed, 90)() * Math.PI * 2;

/** How much oftener a world's storms flash than an ordinary one's, by how violent they are (weather.ts `stormPower`): up to about twice. */
export const flashPace = (power: number) => Math.min(2.2, Math.max(0.5, power) ** 0.5);

/**
 * The flashes over the gate in [from, to), at the weather's lightning `strength` on a world of that storm `power`: about
 * ten a minute at full on an ordinary one. A storm
 * at full strength stands over the gate, a weaker one farther off upwind (its middle 9 km away at half strength), its
 * cells within 4.5 km of its middle: a strong storm strikes close as often as not, a weak one only far. Most flashes
 * never leave their cloud (worldwide 10 to 33 % reach the ground, the violent storms flashing most within themselves):
 * a third of a weak storm's do, a tenth of the strongest's. A violent world's storm (`power` past 1.5, all of it at 4) is tighter and
 * strikes: its cells within 1.7 km, more than a third of its flashes to the ground.
 */
export function stormFlashes(seed: number, from: number, to: number, strength: number, power = 1): Flash[] {
  const violent = clamp01((power - 1.5) / 2.5);
  return flashesOf({ seed, salt: 0, strength, direction: prevailingWind(seed), middle: 18 * Math.max(0, 1 - strength) * (1 - 0.4 * violent), spread: 4.5 - 2.8 * violent, rate: 0.18 * flashPace(power), strikes: 0.28 * violent }, from, to);
}

const NONE = { brightness: 0, x: 0, id: 0, distance: 0, ground: false };
/** How long a flash shows (ms). */
const SHOWS = 260;

/**
 * The flash seen at `now`: its brightness (0 between flashes: a bright stroke, a flicker after it), where in the sky
 * it is (0 left to 1 right), its distance, whether it strikes the ground.
 */
export function lightningAt(_env: unknown, seed: number, now: number, strength: number, power = 1): { brightness: number; x: number; id: number; distance: number; ground: boolean } {
  const flash = stormFlashes(seed, now - SHOWS, now + 1, strength, power).filter((f) => f.at <= now).at(-1);
  if (!flash) return NONE;
  const dt = now - flash.at;
  const brightness = dt < 110 ? 1 - dt / 160 : dt >= 170 && dt < SHOWS ? 0.55 * (1 - (dt - 170) / 90) : 0;
  return brightness > 0 ? { brightness, x: flash.x, id: flash.id, distance: flash.distance, ground: flash.ground } : NONE;
}

/** When the next flash starts after `now` (ms), within the next 30 s; null if none. */
export function nextLightning(_env: unknown, seed: number, now: number, strength: number, power = 1): number | null {
  return stormFlashes(seed, now, now + 30_000, strength, power).find((f) => f.at > now)?.at ?? null;
}
