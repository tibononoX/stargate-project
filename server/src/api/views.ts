// What the API sends back. Password hashes never leave the server; other players' emails and planet
// owners aren't listed.
import { LORE_GONE, biomeColors, loreAbout, planetEnvironment, type Environment } from '@stargate/shared';
import { isSuperAdmin } from '../access.js';
import type { Planet, Repositories, User } from '../db/repositories.js';

export type MeView = {
  id: number;
  username: string;
  email: string;
  role: User['role'];
  createdAt: string;
  currentPlanetId: number;
  /** The player's own planet, or null (some old accounts never got one). */
  planetId: number | null;
  /** The super admin (SUPER_ADMIN): whatever is possible, on every planet (access.ts). */
  superAdmin: boolean;
};

export type PlanetView = {
  id: number;
  name: string;
  seed: number;
  colors: { front: string; mid: string; sky: string };
  address: string;
  poo: number;
  dialMode: Planet['dialMode'];
  hasIris: boolean;
  alarm: boolean;
  /** The stored environment, or the one derived from the seed and colours (the planet's day runs on it either way). */
  environment: Environment;
  /** Whether the owner has chosen it (false: derived). */
  environmentChosen: boolean;
  /** The iris of a player's planet: only its owner and the super admin work it (Earth's: anyone logged in). */
  privateIris: boolean;
  /** A canon world of the franchise (shared loreWorlds.ts): its name there; null for a player's planet. */
  lore: string | null;
  /** Its gate is gone: dialling it fails. */
  gone: boolean;
  /** A canon world's description (shared lore.ts notes, in our own words), or null. */
  about: string | null;
  /** Why its gate is gone (shared loreWorlds.ts LORE_GONE), or null. */
  goneWhy: string | null;
};

export function meView(repos: Repositories, user: User, superAdmin: number | null = null): MeView {
  return {
    id: user.id,
    username: user.username,
    email: user.email,
    role: user.role,
    createdAt: user.createdAt,
    currentPlanetId: user.currentPlanetId,
    planetId: repos.planets.findByOwner(user.id)?.id ?? null,
    superAdmin: isSuperAdmin(superAdmin, user),
  };
}

/**
 * The hills and ground are the biome's colours (they are no longer picked by hand). A planet that never
 * chose an environment gets the biome its old colours suggest, then that biome's colours; the old colour
 * columns stay in the database untouched.
 */
export function planetView(planet: Planet): PlanetView {
  // A world set by hand (`world: 'chosen'`, an admin's) is shown as it is; any other, rolled by the seed.
  const environment = planetEnvironment({ seed: planet.seed, colors: { front: planet.frontColor, mid: planet.midColor, sky: planet.skyColor }, environment: planet.environment });
  return {
    id: planet.id,
    name: planet.name,
    seed: planet.seed,
    colors: { ...biomeColors(environment, planet.seed), sky: planet.skyColor },
    address: planet.gateAddress,
    poo: planet.pooGlyphId,
    dialMode: planet.dialMode,
    hasIris: planet.hasIris,
    privateIris: planet.hasIris && planet.ownerId !== null,
    alarm: planet.alarm,
    environment,
    environmentChosen: planet.environment !== null,
    lore: planet.lore,
    gone: planet.gone,
    about: loreAbout(planet.lore),
    goneWhy: planet.gone && planet.lore !== null ? (LORE_GONE[planet.lore] ?? null) : null,
  };
}
