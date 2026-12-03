import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createApp, type AppDeps } from '../src/app.js';
import { loadConfig, type Config } from '../src/config.js';
import { seedBuiltinPlanets } from '../src/db/builtins.js';
import { openDatabase } from '../src/db/database.js';
import { createRepositories } from '../src/db/repositories.js';

/** A fake web build: the page and one hashed asset. */
export function fakeWebBuild(): { dir: string; remove: () => void } {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'stargate-web-'));
  fs.writeFileSync(path.join(dir, 'index.html'), '<!doctype html><title>Stargate</title>');
  fs.mkdirSync(path.join(dir, 'assets'));
  fs.writeFileSync(path.join(dir, 'assets', 'app-abc123.js'), 'console.log(1)');
  return { dir, remove: () => fs.rmSync(dir, { recursive: true, force: true }) };
}

/** An app on a fresh in-memory database holding the built-in planets, with a clock tests can move. */
export function testApp(options: { config?: Partial<Config>; limits?: AppDeps['limits'] } = {}) {
  const db = openDatabase(':memory:');
  const repos = createRepositories(db);
  seedBuiltinPlanets(repos);
  const clock = { now: new Date('2026-12-03T12:00:00.000Z') };
  const config = { ...loadConfig({}), webDir: path.join(os.tmpdir(), 'stargate-no-web'), ...options.config };
  const changes = { count: 0 };
  const app = createApp(config, {
    repos,
    now: () => clock.now,
    limits: { login: 1000, signup: 1000, api: 100_000, edit: 1000, ...options.limits },
    onPlanetsChanged: () => changes.count++,
  });
  return { app, db, repos, clock, changes };
}
