import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createApp, type AppDeps } from '../src/app.js';
import { loadConfig, type Config } from '../src/config.js';
import { seedBuiltinPlanets } from '../src/db/builtins.js';
import { openDatabase } from '../src/db/database.js';
import { createRepositories } from '../src/db/repositories.js';
import type { Mail } from '../src/mail/mailer.js';

/** A fake web build: the page, one hashed asset and one of the tools' (shared tools.ts TOOL_CODE). */
export function fakeWebBuild(): { dir: string; remove: () => void } {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'stargate-web-'));
  fs.writeFileSync(path.join(dir, 'index.html'), '<!doctype html><title>Stargate</title>');
  fs.mkdirSync(path.join(dir, 'assets'));
  fs.writeFileSync(path.join(dir, 'assets', 'app-abc123.js'), 'console.log(1)');
  fs.mkdirSync(path.join(dir, 'assets', 'tools'));
  fs.writeFileSync(path.join(dir, 'assets', 'tools', 'Hub-abc123.js'), 'console.log("a tool")');
  return { dir, remove: () => fs.rmSync(dir, { recursive: true, force: true }) };
}

/**
 * An app on a fresh in-memory database holding the built-in planets, with a clock tests can move. Its emails are
 * kept in `mails` (a failing mailer: `mailFails`), the accounts it signed out in `signedOut`.
 */
export function testApp(options: { config?: Partial<Config>; limits?: AppDeps['limits']; mailFails?: boolean } = {}) {
  const db = openDatabase(':memory:');
  const repos = createRepositories(db);
  seedBuiltinPlanets(repos);
  const clock = { now: new Date('2026-12-03T12:00:00.000Z') };
  const config = { ...loadConfig({}), webDir: path.join(os.tmpdir(), 'stargate-no-web'), ...options.config };
  const changes = { count: 0 };
  const mails: Mail[] = [];
  const signedOut: number[] = [];
  const accountsChanged: number[] = [];
  const app = createApp(config, {
    repos,
    now: () => clock.now,
    limits: { login: 1000, signup: 1000, api: 100_000, edit: 1000, recovery: 1000, ...options.limits },
    onPlanetsChanged: () => changes.count++,
    onSignedOut: (userId) => signedOut.push(userId),
    onAccountChanged: (userId) => accountsChanged.push(userId),
    mailer: {
      send: async (mail) => {
        mails.push(mail);
        if (options.mailFails) throw new Error('SMTP: RCPT TO refused (550)');
      },
    },
  });
  return { app, db, repos, clock, changes, mails, signedOut, accountsChanged };
}
