// The sky's own stars (docs/real-sky-plan/12, the night sky's first): the galaxy's round the system, where its gate's address puts it as the galaxy map
// does (lib/galaxy/places.ts), as bright as they are from there (galaxyStars.ts), the canon worlds' own suns among them where theirs put them; turned into
// the system's ways by its own turn (galaxyTurn), baked into the sky's cells (glSky360.ts starsAt) once a page; and the Milky Way's light from there, in
// rows under them (milkyAt, the night sky's second), the turn with it; the galaxies near enough to be seen (galaxies.ts, the night sky's third). A world of
// another galaxy's (shared lore.ts: Pegasus, Ida, Destiny) at a place of its own there, its stars and band as ours are made, the Milky Way among the
// galaxies; one whose address is nowhere, none (its sky keeps the stars it had).
// Some two seconds of work: made aside (galaxyWorker.ts) from the page's first moment, while its planet is made (cameraMain.tsx); made as the 3D view
// started, it held the page (docs/frame-rate-plan/05, the owner: "why it takes so long to load initially").
import { LORE_SEEDS, LORE_WORLDS, loreAddress, seededPlanet, starSystem } from '@stargate/shared';
import { addressPlace } from '../../lib/galaxy/places.ts';
import { STAR_CELLS, galaxyPicture, galaxyTurn, milkyFrom, starCells, starsFrom, sunSeen, turned, type GalaxyStar } from './galaxyStars.ts';
import { GALAXIES, galaxiesFrom, placeIn, type GalaxySeen } from './galaxies.ts';

export type GalaxySky = { picture: Uint8Array; turn: number[]; galaxies: GalaxySeen[] };
/** Which system's: its seed, its gate's address. */
export type GalaxyAsked = { seed: number; address: string };

/** It, worked out here. */
export function galaxySkyOf({ seed: system, address }: GalaxyAsked): GalaxySky | null {
  // (A world of another galaxy's (shared lore.ts) at a place of its own there, its galaxy made as ours is: the night sky's third.)
  const lore = LORE_WORLDS.find((w) => LORE_SEEDS[w.name]?.[0] === system);
  const home = GALAXIES.find((g) => g.id === (lore?.galaxy ?? 'milky-way')) ?? GALAXIES[0]!;
  const place = home.id === 'milky-way' ? addressPlace(address) : placeIn(system);
  if (!place) return null;
  const stars: GalaxyStar[] = starsFrom(place);
  for (const w of LORE_WORLDS) {
    if (home.id !== 'milky-way') break;
    const seed = LORE_SEEDS[w.name]?.[0];
    if (w.galaxy !== 'milky-way' || seed === undefined || seed === system) continue;
    const at = addressPlace(loreAddress(w, seed).address);
    if (!at) continue;
    const { star } = starSystem(seededPlanet(seed), seed);
    const seen = sunSeen(place, at, star.luminosity, star.temperature);
    if (seen) stars.push(seen);
  }
  const turn = galaxyTurn(system);
  // (And the Milky Way's light from there, in the galaxy's own ways: the night sky's second.)
  const cells = starCells(stars.map((s) => ({ ...s, way: turned(turn, s.way) })), STAR_CELLS);
  // (And the galaxies near enough to be seen from there, in the system's ways.)
  const galaxies = galaxiesFrom(home, place).map((g) => ({ ...g, way: turned(turn, g.way), axis: turned(turn, g.axis) }));
  return { picture: galaxyPicture(cells, STAR_CELLS, milkyFrom(place)), turn, galaxies };
}

// (The system's: kept when another world of it is placed in the page's stead, planet.ts setWorld.)
let held: GalaxySky | null | undefined;
let worker: Worker | null = null;
/** Asked of its worker, as early as can be; nothing where it is held, on its way, or there are no workers. */
export function askGalaxySky(asked: GalaxyAsked): void {
  if (held !== undefined || worker || typeof Worker === 'undefined') return;
  const mine = (worker = new Worker(new URL('./galaxyWorker.ts', import.meta.url), { type: 'module' }));
  const done = () => {
    mine.terminate();
    worker = null;
  };
  mine.onmessage = (e: MessageEvent<GalaxySky | null>) => {
    held = e.data;
    done();
  };
  // (Failed: worked out here when it is next asked for.)
  mine.onerror = done;
  mine.postMessage(asked);
}
/** It (null: none from there); undefined while its worker is at it. Never asked of one: worked out here. */
export function galaxySkyNow(asked: GalaxyAsked): GalaxySky | null | undefined {
  if (held === undefined && !worker) held = galaxySkyOf(asked);
  return held;
}
