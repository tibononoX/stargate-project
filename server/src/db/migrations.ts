// Schema migrations, applied in order at startup and recorded in `schema_migrations`.
// APPEND-ONLY: the database file is the only copy of the data. Never edit or reorder a migration that
// has shipped; add a new one. Text comparisons are case-sensitive (BINARY) unless a column says NOCASE:
// glyph letters and gate addresses depend on case ("a" and "A" are different glyphs).

export type Migration = { version: number; name: string; sql: string };

export const MIGRATIONS: readonly Migration[] = [
  {
    version: 1,
    name: 'initial schema',
    sql: `
CREATE TABLE glyphs (
  id INTEGER PRIMARY KEY,
  letter TEXT NOT NULL UNIQUE CHECK (length(letter) = 1),
  label TEXT NOT NULL,
  ring_slot INTEGER NOT NULL CHECK (ring_slot BETWEEN 0 AND 38),
  exclusive INTEGER NOT NULL DEFAULT 0 CHECK (exclusive IN (0, 1))
) STRICT;

INSERT INTO glyphs (id, letter, label, ring_slot, exclusive) VALUES
  (1, 'A', 'Earth', 0, 1),
  (2, 'B', 'Crater', 1, 0),
  (3, 'C', 'Virgo', 2, 0),
  (4, 'D', 'Bootes', 3, 0),
  (5, 'E', 'Centaurus', 4, 0),
  (6, 'F', 'Libra', 5, 0),
  (7, 'G', 'Serpens Caput', 6, 0),
  (8, 'H', 'Norma', 7, 0),
  (9, 'I', 'Scorpio', 8, 0),
  (10, 'J', 'Cra', 9, 0),
  (11, 'K', 'Scutum', 10, 0),
  (12, 'L', 'Sagittarius', 11, 0),
  (13, 'M', 'Aquila', 12, 0),
  (14, 'N', 'Mic', 13, 0),
  (15, 'O', 'Capricorn', 14, 0),
  (16, 'P', 'Pisces Austrinus', 15, 0),
  (17, 'Q', 'Equuleus', 16, 0),
  (18, 'R', 'Aquarius', 17, 0),
  (19, 'S', 'Pegasus', 18, 0),
  (20, 'T', 'Sculptor', 19, 0),
  (21, 'U', 'Pisces', 20, 0),
  (22, 'V', 'Andromeda', 21, 0),
  (23, 'W', 'Triangulum', 22, 0),
  (24, 'X', 'Aries', 23, 0),
  (25, 'Y', 'Perseus', 24, 0),
  (26, 'Z', 'Cetus', 25, 0),
  (27, 'a', 'Taurus', 26, 0),
  (28, 'b', 'Auriga', 27, 0),
  (29, 'c', 'Eridanus', 28, 0),
  (30, 'd', 'Orion', 29, 0),
  (31, 'e', 'Canis Minor', 30, 0),
  (32, 'f', 'Monoceros', 31, 0),
  (33, 'g', 'Gemini', 32, 0),
  (34, 'h', 'Hydra', 33, 0),
  (35, 'i', 'Lynx', 34, 0),
  (36, 'j', 'Cancer', 35, 0),
  (37, 'k', 'Sextans', 36, 0),
  (38, 'l', 'Leo Minor', 37, 0),
  (39, 'm', 'Leo', 38, 0),
  (40, 'n', 'Abydos', 0, 1);

-- Usernames aren't unique: 49 production players share a name with someone else. Login uses the email.
-- current_planet_id is checked at commit time (users and planets point at each other).
CREATE TABLE users (
  id INTEGER PRIMARY KEY,
  username TEXT NOT NULL CHECK (length(username) BETWEEN 1 AND 255),
  email TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(email) BETWEEN 1 AND 255),
  password_hash TEXT NOT NULL,
  role TEXT NOT NULL DEFAULT 'user' CHECK (role IN ('admin', 'user')),
  created_at TEXT NOT NULL,
  current_planet_id INTEGER NOT NULL REFERENCES planets (id) DEFERRABLE INITIALLY DEFERRED
) STRICT;

-- Colours are CSS strings (gradients or rgba()). owner_id is NULL for the built-in planets, and a
-- player owns at most one planet. has_iris and alarm replace the old app's hard-coded Earth checks.
CREATE TABLE planets (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(name) BETWEEN 1 AND 255 AND name = trim(name)),
  seed INTEGER NOT NULL,
  front_color TEXT NOT NULL CHECK (length(front_color) BETWEEN 1 AND 255),
  mid_color TEXT NOT NULL CHECK (length(mid_color) BETWEEN 1 AND 255),
  sky_color TEXT NOT NULL CHECK (length(sky_color) BETWEEN 1 AND 255),
  gate_address TEXT NOT NULL UNIQUE CHECK (length(gate_address) = 6),
  poo_glyph_id INTEGER NOT NULL REFERENCES glyphs (id),
  dial_mode TEXT NOT NULL CHECK (dial_mode IN ('earth', 'dhd')),
  owner_id INTEGER UNIQUE REFERENCES users (id) ON DELETE SET NULL,
  has_iris INTEGER NOT NULL DEFAULT 0 CHECK (has_iris IN (0, 1)),
  alarm INTEGER NOT NULL DEFAULT 0 CHECK (alarm IN (0, 1))
) STRICT;

-- Only a SHA-256 of the session token is stored, so a copy of the database can't log anyone in.
CREATE TABLE sessions (
  token_hash TEXT PRIMARY KEY,
  user_id INTEGER NOT NULL REFERENCES users (id) ON DELETE CASCADE,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL
) STRICT;

CREATE INDEX sessions_user ON sessions (user_id);
CREATE INDEX sessions_expires ON sessions (expires_at);
`,
  },
  {
    version: 2,
    name: 'planet environment',
    // The planet's biome, atmosphere, star and day, as JSON (shared/src/environment.ts). NULL: none chosen
    // yet, the app derives one from the seed and colours (every imported planet starts that way).
    sql: `
ALTER TABLE planets ADD COLUMN environment TEXT CHECK (environment IS NULL OR (json_valid(environment) AND length(environment) <= 4096));
`,
  },
  {
    version: 3,
    name: 'password resets',
    // A link to choose a new password (POST /api/auth/forgot). As for sessions, only a SHA-256 of its token is
    // kept, so a copy of the database can't use one. Deleted once used or expired (an hour).
    sql: `
CREATE TABLE password_resets (
  token_hash TEXT PRIMARY KEY,
  user_id INTEGER NOT NULL REFERENCES users (id) ON DELETE CASCADE,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL
) STRICT;

CREATE INDEX password_resets_user ON password_resets (user_id);
CREATE INDEX password_resets_expires ON password_resets (expires_at);
`,
  },
  {
    version: 4,
    name: 'unique seeds',
    // A planet's seed is its own, for good (the owner's rule, 2026-12-04): no two planets share one, and only the
    // super admin changes one (access.ts). Where two planets already share a seed, the newer (higher id) gets a
    // new one first, out of the range the editor's Random button rolls (so never one a player picked).
    sql: `
UPDATE planets SET seed = 1000000 + abs(random() % 1000000000)
  WHERE EXISTS (SELECT 1 FROM planets older WHERE older.seed = planets.seed AND older.id < planets.id);
CREATE UNIQUE INDEX planets_seed ON planets (seed);
`,
  },
];
