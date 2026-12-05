// The REST API (server/src/api/router.ts). Same origin, so the session cookie goes along by itself.
import type { Environment, GlyphId } from '@stargate/shared';

export type Role = 'admin' | 'user';

export type Me = {
  id: number;
  username: string;
  email: string;
  role: Role;
  createdAt: string;
  currentPlanetId: number;
  planetId: number | null;
  /** The super admin (the server's SUPER_ADMIN): whatever is possible, on every planet (server access.ts). */
  superAdmin: boolean;
};

/** An account as the super admin's Accounts tab lists it (no email). */
export type AccountEntry = { id: number; username: string; role: Role; planet: { id: number; name: string } | null; superAdmin: boolean };

export type Planet = {
  id: number;
  name: string;
  seed: number;
  colors: { front: string; mid: string; sky: string };
  address: string;
  poo: GlyphId;
  dialMode: 'earth' | 'dhd';
  hasIris: boolean;
  alarm: boolean;
  /** Stored, or derived from the seed and colours (old planets). */
  environment: Environment;
  environmentChosen: boolean;
  /** The iris of a player's planet: only its owner and the super admin work it (Earth's: anyone logged in). */
  privateIris: boolean;
  /** A canon world of the franchise (shared loreWorlds.ts): its name there; null for a player's planet. */
  lore: string | null;
  /** Its gate is gone: dialling it fails. */
  gone: boolean;
  /** A canon world's description (shared lore.ts, in our own words), or null. */
  about: string | null;
  /** Why its gate is gone, or null. */
  goneWhy: string | null;
};

/** A new planet: no address, its seed's (the server draws it). */
export type PlanetInput = Omit<Planet, 'id' | 'hasIris' | 'alarm' | 'environment' | 'environmentChosen' | 'privateIris' | 'address' | 'poo' | 'lore' | 'gone' | 'about' | 'goneWhy'> & { environment?: Environment };
/**
 * What the planet editor saves; the name and iris for admins (their own planet) and the super admin. The seed is the
 * planet's own for good: only the super admin's save may change it.
 */
export type PlanetLookInput = Pick<Planet, 'seed' | 'colors' | 'environment'> & { name?: string; hasIris?: boolean };

export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
    readonly fields: Record<string, string> = {},
  ) {
    super(message);
  }
}

async function call<T>(method: 'GET' | 'POST' | 'PUT', path: string, body?: unknown): Promise<T> {
  const init: RequestInit = { method, credentials: 'same-origin', headers: { Accept: 'application/json' } };
  if (body !== undefined) {
    init.headers = { ...init.headers, 'Content-Type': 'application/json' };
    init.body = JSON.stringify(body);
  }
  let res: Response;
  try {
    res = await fetch(`/api${path}`, init);
  } catch {
    throw new ApiError(0, 'offline', "Can't reach the server");
  }
  if (res.status === 204) return undefined as T;
  const json = (await res.json().catch(() => ({}))) as { error?: { code: string; message: string; fields?: Record<string, string> } };
  if (!res.ok) {
    const e = json.error ?? { code: 'server_error', message: 'Something went wrong' };
    throw new ApiError(res.status, e.code, e.message, e.fields);
  }
  return json as T;
}

export const api = {
  me: () => call<{ user: Me | null }>('GET', '/me').then((r) => r.user),
  planets: () => call<{ planets: Planet[] }>('GET', '/planets').then((r) => r.planets),
  login: (email: string, password: string) =>
    call<{ user: Me }>('POST', '/auth/login', { email, password }).then((r) => r.user),
  logout: () => call<void>('POST', '/auth/logout'),
  /** Whether this server can send recovery emails. */
  recoveryAvailable: () => call<{ available: boolean }>('GET', '/auth/recovery').then((r) => r.available),
  forgotPassword: (email: string) => call<{ ok: true }>('POST', '/auth/forgot', { email }),
  resetPassword: (token: string, password: string) =>
    call<{ user: Me }>('POST', '/auth/reset', { token, password }).then((r) => r.user),
  signup: (input: { username: string; email: string; password: string; planet: PlanetInput }) =>
    call<{ user: Me }>('POST', '/auth/signup', input).then((r) => r.user),
  createPlanet: (planet: PlanetInput) => call<{ planet: Planet; user: Me }>('POST', '/me/planet', planet),
  contact: () => call<{ email: string | null }>('GET', '/contact').then((r) => r.email),
  updatePlanet: (id: number, look: PlanetLookInput) => call<{ planet: Planet }>('PUT', `/planets/${id}`, look).then((r) => r.planet),
  /** The super admin's: accounts by name or id. */
  accounts: (query: string) => call<{ accounts: AccountEntry[] }>('GET', `/accounts?q=${encodeURIComponent(query)}`).then((r) => r.accounts),
  setRole: (id: number, role: Role) => call<{ account: AccountEntry }>('PUT', `/accounts/${id}/role`, { role }).then((r) => r.account),
};
