// Imports the old MySQL database (as a mysqldump file) into a fresh SQLite database, in one transaction.
// Ids are kept, so users, planets and locations stay linked. Every row is checked with zod and the rules
// of @stargate/shared; what is fixed or rejected is reported by id and reason only (never names, emails
// or hashes), so the report can be read and shared safely.
import { OWN_ORIGIN, checkAddress, seededRandom } from '@stargate/shared';
import { z } from 'zod';
import { BUILTIN_PLANETS } from '../db/builtins.js';
import type { Db } from '../db/database.js';
import { createRepositories } from '../db/repositories.js';
import { readDump, type DumpRow } from './mysqlDump.js';

export const LEGACY_DATABASE = 'stargate_db';
/** The old app's hard-coded Earth: id 1 had the iris and the SGC alarms. */
const EARTH_ID = 1;

const userRow = z.object({
  id: z.number().int().positive(),
  username: z.string().min(1).max(255),
  email: z.string().min(1).max(255),
  password: z.string(),
  creationDate: z.string().nullable(),
  current_location_id: z.number().int(),
  role: z.enum(['Admin', 'User']),
});

const planetRow = z.object({
  id: z.number().int().positive(),
  seed: z.number().int(),
  frontColor: z.string(),
  midColor: z.string(),
  skyColor: z.string(),
  planetName: z.string(),
  gateAddress: z.string(),
  poo: z.number().int(),
  dialMode: z.enum(['EARTH', 'DHD']),
  userId: z.number().int().nullable(),
});

const glyphRow = z.object({ id: z.number().int(), letter: z.string().nullable(), label: z.string().nullable() });

type Count = { read: number; imported: number; rejected: number };

export type ImportReport = {
  counts: { users: Count; planets: Count; glyphs: { read: number; differ: number[] } };
  /** reason -> ids of rows that were imported after a change. */
  fixed: Record<string, number[]>;
  /** reason -> ids of rows that were left out. */
  rejected: Record<string, number[]>;
  /** Facts worth knowing that need no change. */
  notes: Record<string, number>;
};

export type ImportOptions = { database?: string; now?: Date };

/**
 * Imports `sql` (the text of a mysqldump) into `db`, which must be freshly migrated and empty, or hold only what the
 * server seeds itself on an empty database (the built-in planets and the canon worlds, no account): those are
 * cleared first, and the next start adds the canon worlds again (db/lore.ts).
 */
export function importLegacy(db: Db, sql: string, options: ImportOptions = {}): ImportReport {
  const dump = readDump(sql, options.database ?? LEGACY_DATABASE);
  if (!dump.utcTimestamps) throw new Error("the dump doesn't say its timestamps are UTC (mysqldump --tz-utc)");
  const repos = createRepositories(db);
  const seededOnly = repos.users.count() === 0 && repos.planets.list().every((p) => p.ownerId === null && (p.id <= 3 || p.lore !== null || p.hidden));
  if (!seededOnly) throw new Error('the target database is not empty');
  db.prepare('DELETE FROM planets').run();

  const importedAt = (options.now ?? new Date()).toISOString();
  const report: ImportReport = {
    counts: {
      users: { read: 0, imported: 0, rejected: 0 },
      planets: { read: 0, imported: 0, rejected: 0 },
      glyphs: { read: 0, differ: [] },
    },
    fixed: {},
    rejected: {},
    notes: {},
  };
  const fix = (reason: string, id: number) => (report.fixed[reason] ??= []).push(id);
  const reject = (reason: string, id: number) => (report.rejected[reason] ??= []).push(id);
  const note = (reason: string) => (report.notes[reason] = (report.notes[reason] ?? 0) + 1);

  // Glyphs come from the first migration; the dump's table is only compared with it.
  const catalog = new Map(repos.glyphs.list().map((g) => [g.id, g]));
  for (const raw of dump.tables.get('glyph') ?? []) {
    report.counts.glyphs.read++;
    const parsed = glyphRow.safeParse(raw);
    const known = parsed.success ? catalog.get(parsed.data.id) : undefined;
    if (!parsed.success || !known || known.letter !== parsed.data.letter || known.label !== parsed.data.label) {
      report.counts.glyphs.differ.push(parsed.success ? parsed.data.id : -1);
    }
  }

  // --- planets, checked first: users need to know which planets exist
  type PlanetIn = z.infer<typeof planetRow> & { name: string };
  const planets: PlanetIn[] = [];
  const names = new Set<string>();
  const addresses = new Set<string>();
  for (const raw of rows(dump.tables.get('planet'))) {
    report.counts.planets.read++;
    const parsed = planetRow.safeParse(raw.row);
    if (!parsed.success) {
      reject('planet_unreadable', raw.id);
      continue;
    }
    const p = parsed.data;
    const name = p.planetName.trim();
    const problems = checkAddress(p.gateAddress, p.poo, { allowExclusivePoo: true });
    if (name.length === 0) reject('planet_name_empty', p.id);
    else if (name.length > 255) reject('planet_name_length', p.id);
    else if (names.has(name.toLowerCase())) reject('planet_name_duplicate', p.id);
    else if (problems.length > 0) reject(`planet_address_${problems.join('+')}`, p.id);
    else if (addresses.has(p.gateAddress)) reject('planet_address_duplicate', p.id);
    else if ([p.frontColor, p.midColor, p.skyColor].some((c) => c.length === 0 || c.length > 255)) {
      reject('planet_colour_length', p.id);
    } else {
      if (name !== p.planetName) fix('planet_name_trimmed', p.id);
      names.add(name.toLowerCase());
      addresses.add(p.gateAddress);
      planets.push({ ...p, name });
    }
  }
  const planetIds = new Set(planets.map((p) => p.id));
  if (!planetIds.has(EARTH_ID)) throw new Error('planet 1 (Earth) is missing or was rejected: nowhere to place players');
  // Seeds are unique (the owner's rule, 2026-12-04): where two planets share one, the older keeps it and the newer
  // gets one nobody has, the same at every import (drawn from its id).
  planets.sort((a, b) => a.id - b.id);
  const seeds = new Set<number>();
  const inDump = new Set(planets.map((p) => p.seed)); // a new seed takes none of them, not even a later planet's
  for (const p of planets) {
    if (seeds.has(p.seed)) {
      const draw = seededRandom(p.id, 99);
      let seed = p.seed;
      while (seeds.has(seed) || inDump.has(seed)) seed = Math.floor(draw() * 1_000_000);
      p.seed = seed;
      fix('planet_seed_shared_rerolled', p.id);
    }
    seeds.add(p.seed);
  }

  // --- users
  type UserIn = z.infer<typeof userRow>;
  const users: UserIn[] = [];
  const emails = new Set<string>();
  for (const raw of rows(dump.tables.get('user'))) {
    report.counts.users.read++;
    const parsed = userRow.safeParse(raw.row);
    if (!parsed.success) {
      reject('user_unreadable', raw.id);
      continue;
    }
    const u = parsed.data;
    const emailKey = u.email.toLowerCase();
    if (emails.has(emailKey)) {
      reject('user_email_duplicate', u.id);
      continue;
    }
    emails.add(emailKey);
    users.push(u);
  }
  const userIds = new Set(users.map((u) => u.id));

  repos.transaction(() => {
    for (const u of users) {
      let createdAt = importedAt;
      if (u.creationDate === null) fix('user_created_at_missing', u.id);
      else {
        const parsedDate = mysqlTimestampToIso(u.creationDate);
        if (parsedDate) createdAt = parsedDate;
        else fix('user_created_at_unreadable', u.id);
      }
      let location = u.current_location_id;
      if (!planetIds.has(location)) {
        fix('user_location_missing', u.id);
        location = EARTH_ID;
      }
      if (!u.password.startsWith('$argon2')) note('user_password_not_argon2');
      if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(u.email)) note('user_email_not_an_address');
      repos.users.create({
        id: u.id,
        username: u.username,
        email: u.email,
        passwordHash: u.password,
        role: u.role === 'Admin' ? 'admin' : 'user',
        createdAt,
        currentPlanetId: location,
      });
      report.counts.users.imported++;
    }

    const owners = new Set<number>();
    for (const p of planets) {
      let ownerId = p.userId;
      if (ownerId !== null && !userIds.has(ownerId)) {
        fix('planet_owner_missing', p.id);
        ownerId = null;
      } else if (ownerId !== null && owners.has(ownerId)) {
        fix('planet_owner_has_another_planet', p.id);
        ownerId = null;
      }
      if (ownerId !== null) owners.add(ownerId);
      repos.planets.create({
        id: p.id,
        name: p.name,
        seed: p.seed,
        frontColor: p.frontColor,
        midColor: p.midColor,
        skyColor: p.skyColor,
        gateAddress: p.gateAddress,
        // (A point of origin of its own, but for the built-in planets: shared origin.ts.)
        pooGlyphId: BUILTIN_PLANETS.some((b) => b.id === p.id) ? p.poo : OWN_ORIGIN,
        dialMode: p.dialMode === 'EARTH' ? 'earth' : 'dhd',
        ownerId,
        hasIris: p.id === EARTH_ID,
        alarm: p.id === EARTH_ID,
      });
      report.counts.planets.imported++;
    }
    for (const u of users) if (!owners.has(u.id)) note('user_without_planet');
  });

  const fk = db.pragma('foreign_key_check') as unknown[];
  if (fk.length > 0) throw new Error(`foreign key check failed on ${fk.length} rows after import`);
  const integrity = db.pragma('integrity_check', { simple: true });
  if (integrity !== 'ok') throw new Error(`integrity check failed: ${String(integrity)}`);

  report.counts.users.rejected = report.counts.users.read - report.counts.users.imported;
  report.counts.planets.rejected = report.counts.planets.read - report.counts.planets.imported;
  return report;
}

/** An argon2id hash as argon2 writes it: nothing in it can end a quoted SQL string. */
const ARGON2ID = /^\$argon2id\$v=19\$m=\d+,t=\d+,p=\d+\$[A-Za-z0-9+/]+\$[A-Za-z0-9+/]+$/;

/**
 * The statement that sets an account's password in the old app's MySQL database (table `user`, column `password`;
 * the old app verifies any argon2id hash, whatever its settings), for `npm run hash-password -- --id <id>`.
 */
export function legacyPasswordUpdate(userId: number, hash: string): string {
  if (!Number.isSafeInteger(userId) || userId < 1) throw new Error(`not an account id: ${userId}`);
  if (!ARGON2ID.test(hash)) throw new Error('not an argon2id hash');
  return `UPDATE \`user\` SET \`password\` = '${hash}' WHERE \`id\` = ${userId};`;
}

/** `2022-11-09 10:12:33` (UTC in the dump) -> `2022-11-09T10:12:33.000Z`. */
export function mysqlTimestampToIso(value: string): string | null {
  const m = /^(\d{4})-(\d{2})-(\d{2}) (\d{2}):(\d{2}):(\d{2})$/.exec(value);
  if (!m) return null;
  const date = new Date(`${m[1]}-${m[2]}-${m[3]}T${m[4]}:${m[5]}:${m[6]}.000Z`);
  return Number.isNaN(date.getTime()) ? null : date.toISOString();
}

function* rows(list: DumpRow[] | undefined): Generator<{ id: number; row: DumpRow }> {
  for (const row of list ?? []) yield { id: typeof row.id === 'number' ? row.id : -1, row };
}

/** The report as text, for the command line. */
export function formatReport(report: ImportReport): string {
  const { users, planets, glyphs } = report.counts;
  const line = (label: string, c: Count) =>
    `  ${label.padEnd(8)} ${String(c.read).padStart(5)} read, ${String(c.imported).padStart(5)} imported, ${c.rejected} rejected`;
  const ids = (list: number[]) => (list.length > 12 ? `${list.slice(0, 12).join(', ')}, ...` : list.join(', '));
  const out = [
    'Counts',
    line('users', users),
    line('planets', planets),
    `  glyphs   ${String(glyphs.read).padStart(5)} in the dump, ${glyphs.differ.length === 0 ? 'same as the catalog' : `differ from the catalog: ids ${ids(glyphs.differ)}`}`,
  ];
  const section = (title: string, entries: Record<string, number[]>) => {
    const keys = Object.keys(entries);
    out.push(title + (keys.length === 0 ? ': none' : ''));
    for (const key of keys) out.push(`  ${key}: ${entries[key]!.length} (ids ${ids(entries[key]!)})`);
  };
  section('Fixed', report.fixed);
  section('Rejected', report.rejected);
  const notes = Object.entries(report.notes);
  out.push('Notes' + (notes.length === 0 ? ': none' : ''));
  for (const [key, n] of notes) out.push(`  ${key}: ${n}`);
  return out.join('\n');
}
