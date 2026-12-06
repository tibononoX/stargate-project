// Typed access to the tables. Statements are prepared once per database; rows are mapped to camelCase.
// Times are ISO-8601 strings passed in by the caller, so the repositories never read the clock.
import { environmentSchema, type DialMode, type Environment, type PlanetInfo } from '@stargate/shared';
import type { Db } from './database.js';

export type Role = 'admin' | 'user';

export type User = {
  id: number;
  username: string;
  email: string;
  passwordHash: string;
  role: Role;
  createdAt: string;
  currentPlanetId: number;
};

export type NewUser = Omit<User, 'id' | 'role'> & { id?: number; role?: Role };

export type Planet = {
  id: number;
  name: string;
  seed: number;
  frontColor: string;
  midColor: string;
  skyColor: string;
  gateAddress: string;
  pooGlyphId: number;
  dialMode: DialMode;
  ownerId: number | null;
  hasIris: boolean;
  alarm: boolean;
  /** Null: never chosen (derived from the seed and colours when shown). */
  environment: Environment | null;
  /** The canon world it is (its name in shared lore.ts), or null: a player's planet. */
  lore: string | null;
  /** Its gate is gone: dialling it fails. */
  gone: boolean;
  /** A hidden world (db/hidden.ts): listed only for the accounts that have been there. */
  hidden: boolean;
};

export type NewPlanet = Omit<Planet, 'id' | 'hasIris' | 'alarm' | 'environment' | 'lore' | 'gone' | 'hidden'> & {
  id?: number;
  hasIris?: boolean;
  alarm?: boolean;
  environment?: Environment | null;
  lore?: string | null;
  gone?: boolean;
  hidden?: boolean;
};

/** A hidden world nobody has dialled yet. */
export type HiddenGate = { address: string; seed: number; poo: number };

/** What a planet's owner may change: not its name or address (they're in other players' address books). */
export type PlanetLook = Pick<Planet, 'seed' | 'frontColor' | 'midColor' | 'skyColor'> & { environment: Environment };

export type GlyphRow = { id: number; letter: string; label: string; ringSlot: number; exclusive: boolean };

export type Session = { tokenHash: string; userId: number; createdAt: string; expiresAt: string };
/** A password reset link (only its token's hash is kept). */
export type PasswordReset = Session;

type UserRow = {
  id: number;
  username: string;
  email: string;
  password_hash: string;
  role: Role;
  created_at: string;
  current_planet_id: number;
};

type PlanetRow = {
  id: number;
  name: string;
  seed: number;
  front_color: string;
  mid_color: string;
  sky_color: string;
  gate_address: string;
  poo_glyph_id: number;
  dial_mode: DialMode;
  owner_id: number | null;
  has_iris: number;
  alarm: number;
  environment: string | null;
  lore: string | null;
  gone: number;
  hidden: number;
};

const toUser = (r: UserRow): User => ({
  id: r.id,
  username: r.username,
  email: r.email,
  passwordHash: r.password_hash,
  role: r.role,
  createdAt: r.created_at,
  currentPlanetId: r.current_planet_id,
});

const toPlanet = (r: PlanetRow): Planet => ({
  id: r.id,
  name: r.name,
  seed: r.seed,
  frontColor: r.front_color,
  midColor: r.mid_color,
  skyColor: r.sky_color,
  gateAddress: r.gate_address,
  pooGlyphId: r.poo_glyph_id,
  dialMode: r.dial_mode,
  ownerId: r.owner_id,
  hasIris: r.has_iris === 1,
  alarm: r.alarm === 1,
  environment: readEnvironment(r.environment),
  lore: r.lore,
  gone: r.gone === 1,
  hidden: r.hidden === 1,
});

/** A stored environment that no longer fits the schema is treated as none (the derived one shows). */
function readEnvironment(json: string | null): Environment | null {
  if (json === null) return null;
  try {
    const parsed = environmentSchema.safeParse(JSON.parse(json));
    return parsed.success ? parsed.data : null;
  } catch {
    return null;
  }
}

/** What the gate engine needs to know about a planet. */
export function toPlanetInfo(planet: Planet): PlanetInfo {
  return {
    id: planet.id,
    address: planet.gateAddress,
    poo: planet.pooGlyphId,
    dialMode: planet.dialMode,
    hasIris: planet.hasIris,
    ...(planet.hidden ? { hidden: true } : {}),
  };
}

export function createRepositories(db: Db) {
  const user = {
    byId: db.prepare<[number], UserRow>('SELECT * FROM users WHERE id = ?'),
    byEmail: db.prepare<[string], UserRow>('SELECT * FROM users WHERE email = ?'),
    insert: db.prepare<[number | null, string, string, string, Role, string, number], UserRow>(
      `INSERT INTO users (id, username, email, password_hash, role, created_at, current_planet_id)
       VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING *`,
    ),
    setPlanet: db.prepare<[number, number]>('UPDATE users SET current_planet_id = ? WHERE id = ?'),
    setPassword: db.prepare<[string, number]>('UPDATE users SET password_hash = ? WHERE id = ?'),
    setRole: db.prepare<[Role, number]>('UPDATE users SET role = ? WHERE id = ?'),
    // By name (any part, ignoring case) or id, with the planet each owns; admins first, then by name.
    search: db.prepare<[string, string, number], { id: number; username: string; role: Role; planet_id: number | null; planet_name: string | null }>(
      `SELECT u.id, u.username, u.role, p.id AS planet_id, p.name AS planet_name
       FROM users u LEFT JOIN planets p ON p.owner_id = u.id
       WHERE instr(lower(u.username), lower(?)) > 0 OR CAST(u.id AS TEXT) = ?
       ORDER BY u.role = 'admin' DESC, lower(u.username), u.id LIMIT ?`,
    ),
    count: db.prepare<[], { n: number }>('SELECT count(*) AS n FROM users'),
  };

  const planet = {
    all: db.prepare<[], PlanetRow>('SELECT * FROM planets ORDER BY id'),
    known: db.prepare<[number], PlanetRow>('SELECT * FROM planets WHERE hidden = 0 OR id IN (SELECT planet_id FROM discoveries WHERE user_id = ?) ORDER BY id'),
    byId: db.prepare<[number], PlanetRow>('SELECT * FROM planets WHERE id = ?'),
    byOwner: db.prepare<[number], PlanetRow>('SELECT * FROM planets WHERE owner_id = ?'),
    nameTaken: db.prepare<[string], { id: number }>('SELECT id FROM planets WHERE name = ?'),
    // (A hidden gate nobody has dialled yet has its address and its seed too: no planet, so no id.)
    addressTaken: db.prepare<[string, string], { id: number }>('SELECT id FROM planets WHERE gate_address = ? UNION ALL SELECT -2 FROM hidden_gates WHERE address = ?'),
    byAddress: db.prepare<[string], PlanetRow>('SELECT * FROM planets WHERE gate_address = ?'),
    byName: db.prepare<[string], PlanetRow>('SELECT * FROM planets WHERE name = ?'),
    insert: db.prepare<
      [number | null, string, number, string, string, string, string, number, DialMode, number | null, number, number, string | null, string | null, number, number],
      PlanetRow
    >(
      `INSERT INTO planets (id, name, seed, front_color, mid_color, sky_color, gate_address, poo_glyph_id, dial_mode,
                            owner_id, has_iris, alarm, environment, lore, gone, hidden)
       VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING *`,
    ),
    rename: db.prepare<[string, number]>('UPDATE planets SET name = ? WHERE id = ?'),
    setIris: db.prepare<[number, number]>('UPDATE planets SET has_iris = ? WHERE id = ?'),
    setAddress: db.prepare<[string, number, number]>('UPDATE planets SET gate_address = ?, poo_glyph_id = ? WHERE id = ?'),
    seedTaken: db.prepare<[number, number, number], { id: number }>('SELECT id FROM planets WHERE seed = ? AND id != ? UNION ALL SELECT -2 FROM hidden_gates WHERE seed = ?'),
    updateLook: db.prepare<[number, string, string, string, string, number], PlanetRow>(
      `UPDATE planets SET seed = ?, front_color = ?, mid_color = ?, sky_color = ?, environment = ? WHERE id = ? RETURNING *`,
    ),
    count: db.prepare<[], { n: number }>('SELECT count(*) AS n FROM planets'),
    setGone: db.prepare<[number, number]>('UPDATE planets SET gone = ? WHERE id = ?'),
    setLore: db.prepare<[string, number]>('UPDATE planets SET lore = ? WHERE id = ?'),
    reseed: db.prepare<[number, string, string, number]>('UPDATE planets SET seed = ?, front_color = ?, mid_color = ?, environment = NULL WHERE id = ?'),
  };

  const hidden = {
    insert: db.prepare<[string, number, number]>('INSERT INTO hidden_gates (address, seed, poo_glyph_id) VALUES (?, ?, ?)'),
    take: db.prepare<[string], { address: string; seed: number; poo_glyph_id: number }>('DELETE FROM hidden_gates WHERE address = ? RETURNING *'),
    count: db.prepare<[], { n: number }>('SELECT count(*) AS n FROM hidden_gates'),
    dropTaken: db.prepare<[]>('DELETE FROM hidden_gates WHERE address IN (SELECT gate_address FROM planets) OR seed IN (SELECT seed FROM planets)'),
  };

  const discovery = {
    insert: db.prepare<[number, number, string]>('INSERT OR IGNORE INTO discoveries (user_id, planet_id, found_at) VALUES (?, ?, ?)'),
    has: db.prepare<[number, number], { planet_id: number }>('SELECT planet_id FROM discoveries WHERE user_id = ? AND planet_id = ?'),
  };

  const glyph = {
    all: db.prepare<[], { id: number; letter: string; label: string; ring_slot: number; exclusive: number }>(
      'SELECT * FROM glyphs ORDER BY id',
    ),
  };

  const session = {
    insert: db.prepare<[string, number, string, string]>(
      'INSERT INTO sessions (token_hash, user_id, created_at, expires_at) VALUES (?, ?, ?, ?)',
    ),
    valid: db.prepare<[string, string], { token_hash: string; user_id: number; created_at: string; expires_at: string }>(
      'SELECT * FROM sessions WHERE token_hash = ? AND expires_at > ?',
    ),
    delete: db.prepare<[string]>('DELETE FROM sessions WHERE token_hash = ?'),
    deleteForUser: db.prepare<[number]>('DELETE FROM sessions WHERE user_id = ?'),
    deleteExpired: db.prepare<[string]>('DELETE FROM sessions WHERE expires_at <= ?'),
  };

  const reset = {
    insert: db.prepare<[string, number, string, string]>(
      'INSERT INTO password_resets (token_hash, user_id, created_at, expires_at) VALUES (?, ?, ?, ?)',
    ),
    countSince: db.prepare<[number, string], { n: number }>(
      'SELECT count(*) AS n FROM password_resets WHERE user_id = ? AND created_at > ?',
    ),
    valid: db.prepare<[string, string], { user_id: number }>(
      'SELECT user_id FROM password_resets WHERE token_hash = ? AND expires_at > ?',
    ),
    consume: db.prepare<[string, string], { user_id: number }>(
      'DELETE FROM password_resets WHERE token_hash = ? AND expires_at > ? RETURNING user_id',
    ),
    deleteForUser: db.prepare<[number]>('DELETE FROM password_resets WHERE user_id = ?'),
    deleteExpired: db.prepare<[string]>('DELETE FROM password_resets WHERE expires_at <= ?'),
  };

  return {
    /** Runs `fn` in one transaction (nested calls join the outer one). */
    transaction<T>(fn: () => T): T {
      return db.transaction(fn)();
    },

    users: {
      findById: (id: number): User | undefined => mapOpt(user.byId.get(id), toUser),
      /** Case-insensitive, like the old MySQL collation. */
      findByEmail: (email: string): User | undefined => mapOpt(user.byEmail.get(email), toUser),
      create: (u: NewUser): User =>
        toUser(
          user.insert.get(u.id ?? null, u.username, u.email, u.passwordHash, u.role ?? 'user', u.createdAt, u.currentPlanetId)!,
        ),
      setCurrentPlanet: (userId: number, planetId: number): void => {
        user.setPlanet.run(planetId, userId);
      },
      setPasswordHash: (userId: number, hash: string): void => {
        user.setPassword.run(hash, userId);
      },
      setRole: (userId: number, role: Role): void => {
        user.setRole.run(role, userId);
      },
      /** Accounts whose name holds `query` (ignoring case), or whose id it is: at most `limit`, no emails. */
      search: (query: string, limit = 50): { id: number; username: string; role: Role; planet: { id: number; name: string } | null }[] =>
        user.search.all(query, query.trim(), limit).map((r) => ({
          id: r.id,
          username: r.username,
          role: r.role,
          planet: r.planet_id === null ? null : { id: r.planet_id, name: r.planet_name! },
        })),
      count: (): number => user.count.get()!.n,
    },

    planets: {
      list: (): Planet[] => planet.all.all().map(toPlanet),
      /** The planets an account knows (null: a guest): every one but the hidden worlds it hasn't been to. */
      listKnown: (userId: number | null): Planet[] => planet.known.all(userId ?? -1).map(toPlanet),
      findById: (id: number): Planet | undefined => mapOpt(planet.byId.get(id), toPlanet),
      findByOwner: (userId: number): Planet | undefined => mapOpt(planet.byOwner.get(userId), toPlanet),
      /** Case-insensitive. */
      isNameTaken: (name: string): boolean => planet.nameTaken.get(name) !== undefined,
      /** The planet with this name (case-insensitive). */
      findByName: (name: string): Planet | undefined => mapOpt(planet.byName.get(name), toPlanet),
      /** The planet with this gate address (case-sensitive). */
      findByAddress: (address: string): Planet | undefined => mapOpt(planet.byAddress.get(address), toPlanet),
      /** Case-sensitive: "a" and "A" are different glyphs. */
      isAddressTaken: (address: string, exceptId: number | null = null): boolean => {
        const row = planet.addressTaken.get(address, address);
        return row !== undefined && row.id !== exceptId;
      },
      create: (p: NewPlanet): Planet =>
        toPlanet(
          planet.insert.get(
            p.id ?? null,
            p.name,
            p.seed,
            p.frontColor,
            p.midColor,
            p.skyColor,
            p.gateAddress,
            p.pooGlyphId,
            p.dialMode,
            p.ownerId,
            p.hasIris ? 1 : 0,
            p.alarm ? 1 : 0,
            p.environment ? JSON.stringify(p.environment) : null,
            p.lore ?? null,
            p.gone ? 1 : 0,
            p.hidden ? 1 : 0,
          )!,
        ),
      /** Changes a planet's look; undefined if there is no such planet. */
      updateLook: (id: number, look: PlanetLook): Planet | undefined =>
        mapOpt(planet.updateLook.get(look.seed, look.frontColor, look.midColor, look.skyColor, JSON.stringify(look.environment), id), toPlanet),
      /** Renames a planet (its name is unique, ignoring case: a taken one throws SQLITE_CONSTRAINT_UNIQUE). */
      rename: (id: number, name: string): void => {
        planet.rename.run(name, id);
      },
      /** Its gate address and point of origin (unique: a taken address throws SQLITE_CONSTRAINT_UNIQUE). */
      setAddress: (id: number, address: string, poo: number): void => {
        planet.setAddress.run(address, poo, id);
      },
      setIris: (id: number, hasIris: boolean): void => {
        planet.setIris.run(hasIris ? 1 : 0, id);
      },
      /** Whether a planet other than `exceptId` (null: any) has this seed: seeds are unique. */
      isSeedTaken: (seed: number, exceptId: number | null = null): boolean => planet.seedTaken.get(seed, exceptId ?? -1, seed) !== undefined,
      count: (): number => planet.count.get()!.n,
      /** Makes a planet the canon world `lore` (db/lore.ts: the built-in Abydos and Tollan). */
      setLore: (id: number, lore: string): void => {
        planet.setLore.run(lore, id);
      },
      /** Whether a planet's gate is gone (a canon world's: dialling it fails). */
      setGone: (id: number, gone: boolean): void => {
        planet.setGone.run(gone ? 1 : 0, id);
      },
      /** Gives a canon world its canon seed and its land's colours, its world derived from the seed (db/lore.ts). */
      reseed: (id: number, seed: number, colors: { front: string; mid: string }): void => {
        planet.reseed.run(seed, colors.front, colors.mid, id);
      },
    },

    hiddenGates: {
      add: (gate: HiddenGate): void => {
        hidden.insert.run(gate.address, gate.seed, gate.poo);
      },
      /** Takes the gate at this address off the list (it becomes a planet), if there is one. */
      take: (address: string): HiddenGate | undefined => mapOpt(hidden.take.get(address), (r) => ({ address: r.address, seed: r.seed, poo: r.poo_glyph_id })),
      count: (): number => hidden.count.get()!.n,
      /** Drops those whose address or seed a planet has; how many. */
      dropTaken: (): number => hidden.dropTaken.run().changes,
    },

    discoveries: {
      /** This account has been to this hidden world (kept once: false if it was already). */
      add: (userId: number, planetId: number, at: string): boolean => discovery.insert.run(userId, planetId, at).changes > 0,
      has: (userId: number, planetId: number): boolean => discovery.has.get(userId, planetId) !== undefined,
    },

    glyphs: {
      list: (): GlyphRow[] =>
        glyph.all.all().map((r) => ({
          id: r.id,
          letter: r.letter,
          label: r.label,
          ringSlot: r.ring_slot,
          exclusive: r.exclusive === 1,
        })),
    },

    sessions: {
      create: (s: Session): void => {
        session.insert.run(s.tokenHash, s.userId, s.createdAt, s.expiresAt);
      },
      /** The session if it exists and hasn't expired at `now`. */
      findValid: (tokenHash: string, now: string): Session | undefined =>
        mapOpt(session.valid.get(tokenHash, now), (r) => ({
          tokenHash: r.token_hash,
          userId: r.user_id,
          createdAt: r.created_at,
          expiresAt: r.expires_at,
        })),
      delete: (tokenHash: string): void => {
        session.delete.run(tokenHash);
      },
      deleteForUser: (userId: number): number => session.deleteForUser.run(userId).changes,
      deleteExpired: (now: string): number => session.deleteExpired.run(now).changes,
    },

    passwordResets: {
      create: (r: PasswordReset): void => {
        reset.insert.run(r.tokenHash, r.userId, r.createdAt, r.expiresAt);
      },
      /** How many links the account was sent after `since` (that haven't been used or expired since). */
      countSince: (userId: number, since: string): number => reset.countSince.get(userId, since)!.n,
      /** The account a link opens, if it exists and hasn't expired at `now`. */
      findValid: (tokenHash: string, now: string): number | undefined => reset.valid.get(tokenHash, now)?.user_id,
      /** Uses a link up: deletes it and gives its account, at most once (two requests racing: one wins). */
      consume: (tokenHash: string, now: string): number | undefined => reset.consume.get(tokenHash, now)?.user_id,
      deleteForUser: (userId: number): number => reset.deleteForUser.run(userId).changes,
      deleteExpired: (now: string): number => reset.deleteExpired.run(now).changes,
    },
  };
}

export type Repositories = ReturnType<typeof createRepositories>;

function mapOpt<R, T>(row: R | undefined, map: (row: R) => T): T | undefined {
  return row === undefined ? undefined : map(row);
}
