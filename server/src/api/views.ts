// What the API sends back. Password hashes never leave the server; other players' emails and planet
// owners aren't listed.
import { planetEnvironment, type Environment } from '@stargate/shared';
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
};

export function meView(repos: Repositories, user: User): MeView {
  return {
    id: user.id,
    username: user.username,
    email: user.email,
    role: user.role,
    createdAt: user.createdAt,
    currentPlanetId: user.currentPlanetId,
    planetId: repos.planets.findByOwner(user.id)?.id ?? null,
  };
}

export function planetView(planet: Planet): PlanetView {
  return {
    id: planet.id,
    name: planet.name,
    seed: planet.seed,
    colors: { front: planet.frontColor, mid: planet.midColor, sky: planet.skyColor },
    address: planet.gateAddress,
    poo: planet.pooGlyphId,
    dialMode: planet.dialMode,
    hasIris: planet.hasIris,
    alarm: planet.alarm,
    environment: planetEnvironment({ seed: planet.seed, colors: { front: planet.frontColor, mid: planet.midColor, sky: planet.skyColor }, environment: planet.environment }),
    environmentChosen: planet.environment !== null,
  };
}
