import fs from 'node:fs';
import argon2 from 'argon2';
import { describe, expect, it } from 'vitest';
import { openDatabase } from '../src/db/database.js';
import { seedBuiltinPlanets } from '../src/db/builtins.js';
import { ensureLorePlanets } from '../src/db/lore.js';
import { createRepositories } from '../src/db/repositories.js';
import { formatReport, importLegacy, mysqlTimestampToIso } from '../src/import/legacy.js';
import { readDump } from '../src/import/mysqlDump.js';

const dump = fs.readFileSync(new URL('./fixtures/legacy-dump.sql', import.meta.url), 'utf8');
const NOW = new Date('2026-12-03T12:00:00.000Z');

function run(sql = dump) {
  const db = openDatabase(':memory:');
  const report = importLegacy(db, sql, { now: NOW });
  return { db, report, repos: createRepositories(db) };
}

describe('readDump', () => {
  it('reads only the requested database of an all-databases dump', () => {
    const { tables, utcTimestamps } = readDump(dump, 'stargate_db');
    expect(utcTimestamps).toBe(true);
    expect(tables.get('user')?.map((u) => u.id)).toEqual([1, 2, 3, 4, 5]); // not mysql.user
    expect(tables.get('planet')).toHaveLength(8); // two INSERT statements
    expect(readDump(dump, 'mysql').tables.get('user')).toEqual([
      { Host: 'localhost', User: 'root' },
      { Host: '%', User: 'root' },
    ]);
    expect(() => readDump(dump, 'nope')).toThrow(/no database "nope"/);
  });

  it('decodes mysqldump escapes, NULL and negative numbers', () => {
    const users = readDump(dump, 'stargate_db').tables.get('user')!;
    expect(users.map((u) => u.username)).toEqual(['Hammond', "O'Neill", 'Carter', 'Teal\\c', 'Daniel\nJackson']);
    expect(users[4]!.creationDate).toBeNull();
    expect(readDump(dump, 'stargate_db').tables.get('planet')![3]!.seed).toBe(-9);
  });

  it('reads a one-database dump with column lists and doubled quotes', () => {
    const sql = "INSERT INTO `t` (`a`, `b`) VALUES (1,'it''s'),(2.5,NULL);\n";
    expect(readDump(sql, 'whatever').tables.get('t')).toEqual([
      { a: 1, b: "it's" },
      { a: 2.5, b: null },
    ]);
    expect(() => readDump('INSERT INTO `t` VALUES (1);\n', 'x')).toThrow(/without a column list/);
    expect(() => readDump('INSERT INTO `t` (`a`) VALUES (0x41);\n', 'x')).toThrow(/unsupported value 0x41/);
    expect(() => readDump("INSERT INTO `t` (`a`) VALUES ('open);\n", 'x')).toThrow(/unterminated/);
  });

  it('reads a phpMyAdmin export: spaces after commas, one row per line, its UTC line', () => {
    const sql = [
      '-- phpMyAdmin SQL Dump',
      'SET SQL_MODE = "NO_AUTO_VALUE_ON_ZERO";',
      'START TRANSACTION;',
      'SET time_zone = "+00:00";',
      'CREATE TABLE `t` (',
      '  `a` int NOT NULL,',
      '  `b` varchar(9) DEFAULT NULL',
      ') ENGINE=InnoDB;',
      'INSERT INTO `t` (`a`, `b`) VALUES',
      "(1, 'x, y'),",
      '(2, NULL),',
      "(-3, 'it''s');",
      'COMMIT;',
    ].join('\r\n');
    const { tables, utcTimestamps } = readDump(sql, 'stargate_db');
    expect(utcTimestamps).toBe(true);
    expect(tables.get('t')).toEqual([
      { a: 1, b: 'x, y' },
      { a: 2, b: null },
      { a: -3, b: "it's" },
    ]);
    expect(readDump("SET time_zone = '+01:00';\n", 'x').utcTimestamps).toBe(false);
    expect(readDump('SET time_zone = "+00:00\';\n', 'x').utcTimestamps).toBe(false);
  });
});

describe('importLegacy', () => {
  it('imports the rows, keeps the ids, and reports every fix and rejection by id', () => {
    const { report } = run();
    expect(report.counts).toEqual({
      users: { read: 5, imported: 4, rejected: 1 },
      planets: { read: 8, imported: 5, rejected: 3 },
      glyphs: { read: 3, differ: [2] },
    });
    expect(report.rejected).toEqual({
      planet_address_duplicate: [5],
      planet_address_length: [6],
      planet_name_duplicate: [8],
      user_email_duplicate: [3],
    });
    expect(report.fixed).toEqual({
      planet_name_trimmed: [4],
      user_location_missing: [4],
      user_created_at_missing: [5],
      planet_owner_missing: [7],
    });
    expect(report.notes).toEqual({ user_email_not_an_address: 1, user_without_planet: 3 });
  });

  it('converts the old columns to the new ones', () => {
    const { repos } = run();
    expect(repos.users.findById(1)).toMatchObject({
      role: 'admin',
      createdAt: '2022-11-09T10:12:33.000Z',
      currentPlanetId: 4,
    });
    expect(repos.users.findById(4)).toMatchObject({ username: 'Teal\\c', role: 'user', currentPlanetId: 1 });
    expect(repos.users.findById(5)?.createdAt).toBe(NOW.toISOString());
    expect(repos.planets.findById(1)).toMatchObject({ name: 'Earth', dialMode: 'earth', hasIris: true, alarm: true });
    expect(repos.planets.findById(2)).toMatchObject({ pooGlyphId: 40, dialMode: 'dhd', hasIris: false, alarm: false });
    expect(repos.planets.findById(4)).toMatchObject({ name: 'Chulak', seed: -9, ownerId: 1 });
    expect(repos.planets.findById(7)).toMatchObject({ seed: 1110110000, ownerId: null });
    expect(repos.planets.findById(1)?.skyColor).toBe('linear-gradient(0deg, #87ceeb 0%, #1e90ff 100%)');
  });

  it('keeps the argon2id hashes as they are: old passwords still verify', async () => {
    const { repos } = run();
    const user = repos.users.findByEmail('JACK@example.test')!; // case-insensitive, like MySQL
    expect(user.id).toBe(2);
    expect(await argon2.verify(user.passwordHash, 'legacy-test-password')).toBe(true);
    expect(await argon2.verify(user.passwordHash, 'wrong')).toBe(false);
  });

  it('prints a report with ids and counts only, no personal data', () => {
    const text = formatReport(run().report);
    expect(text).toContain('users        5 read,     4 imported, 1 rejected');
    expect(text).not.toMatch(/@|Hammond|O'Neill|argon2id\$/);
  });

  it('refuses dumps it cannot trust and databases that are not empty', () => {
    expect(() => run(dump.replace("SET TIME_ZONE='+00:00'", "SET TIME_ZONE='+02:00'"))).toThrow(/UTC/);
    expect(() => run(dump.replace("'Earth','bZEjKc',1", "'Earth','bZEjK',1"))).toThrow(/Earth/);
    const { db } = run();
    expect(() => importLegacy(db, dump, { now: NOW })).toThrow(/not empty/);
  });

  it('takes a database the server only seeded (built-in planets, canon worlds, no account), clearing it first', () => {
    const db = openDatabase(':memory:');
    const repos = createRepositories(db);
    seedBuiltinPlanets(repos);
    ensureLorePlanets(repos);
    expect(repos.planets.count()).toBeGreaterThan(100);
    const report = importLegacy(db, dump, { now: NOW });
    expect(repos.planets.count()).toBe(report.counts.planets.imported);
    // The next start makes the imported Abydos and Tollan the canon ones and adds the canon worlds back.
    const lore = ensureLorePlanets(repos);
    // (A player's planet with a canon world's name is renamed; never the built-in ones.)
    expect(lore.renamed.map((r) => r.from)).not.toContain('Abydos');
    expect(lore.renamed.map((r) => r.from)).not.toContain('Tollan');
    expect(repos.planets.findById(2)!.lore).toBe('Abydos');
    expect(repos.planets.list().filter((p) => p.name === 'Abydos')).toHaveLength(1);
    expect(lore.added.length).toBeGreaterThan(100);
  });

  it('is all or nothing', () => {
    // Make the database refuse the last planet: the users already inserted must go too.
    const db = openDatabase(':memory:');
    db.exec("CREATE TRIGGER refuse BEFORE INSERT ON planets WHEN NEW.id = 7 BEGIN SELECT RAISE(ABORT, 'refused'); END");
    expect(() => importLegacy(db, dump, { now: NOW })).toThrow(/refused/);
    const repos = createRepositories(db);
    expect(repos.users.count()).toBe(0);
    expect(repos.planets.count()).toBe(0);
  });

  it('gives the newer of two planets sharing a seed a new one, the same at every import; the older keeps its own', () => {
    // Orphan (7) takes Abydos's seed (2), and Chulak's (-9) is one a new seed must not take either.
    const shared = dump.replace('(7,1110110000,', '(7,12487,');
    const { report, repos } = run(shared);
    expect(report.fixed.planet_seed_shared_rerolled).toEqual([7]);
    expect(repos.planets.findById(2)!.seed).toBe(12487);
    const moved = repos.planets.findById(7)!.seed;
    expect(moved).not.toBe(12487);
    expect([0, 12487, 5268, -9, 8]).not.toContain(moved);
    expect(run(shared).repos.planets.findById(7)!.seed).toBe(moved);
  });

  it('rejects a planet name too long for the new schema instead of failing', () => {
    const { report } = run(dump.replace("'Tollan'", `'${'T'.repeat(256)}'`));
    expect(report.rejected.planet_name_length).toEqual([3]);
  });

  it('reads MySQL timestamps as UTC', () => {
    expect(mysqlTimestampToIso('2022-11-09 10:12:33')).toBe('2022-11-09T10:12:33.000Z');
    expect(mysqlTimestampToIso('0000-00-00 00:00:00')).toBeNull();
    expect(mysqlTimestampToIso('yesterday')).toBeNull();
  });
});
