// Starts the server: reads .env (if present), listens, stops cleanly on Ctrl+C or a CapRover redeploy.
import fs from 'node:fs';
import { loadConfig } from './config.js';
import { createApp } from './app.js';
import path from 'node:path';
import { DB_FILE_NAME, openDatabase } from './db/database.js';
import { seedBuiltinPlanets } from './db/builtins.js';
import { ensureHiddenGates } from './db/hidden.js';
import { ensureLorePlanets } from './db/lore.js';
import { createRepositories } from './db/repositories.js';
import { attachRealtime, type Realtime } from './realtime/server.js';

if (fs.existsSync('.env')) process.loadEnvFile('.env');

const config = loadConfig();
fs.mkdirSync(config.dataDir, { recursive: true });
// Opening the database brings its schema up to date (migrations).
const db = openDatabase(path.join(config.dataDir, DB_FILE_NAME));
const repos = createRepositories(db);
// The base planets: an empty database (a fresh development one) gets the built-in planets, then the canon worlds
// (db/lore.ts), added to any database once the built-in planets are there and then left as they are. (The legacy
// import still takes a database the server only seeded: import/legacy.ts.)
if (repos.planets.count() === 0 && repos.users.count() === 0) seedBuiltinPlanets(repos);
const lore = ensureLorePlanets(repos);
if (lore.added.length + lore.reseeded.length + lore.renamed.length + lore.readdressed.length + lore.gone.length > 0) {
  console.log(
    `[server] canon worlds: ${lore.added.length} added, ${lore.reseeded.length} given their canon seed, ` +
      `${lore.gone.length} whose gate is now gone or back, ${lore.renamed.length} players' planets renamed, ` +
      `${lore.readdressed.length} given a new address`,
  );
}
if (lore.skipped.length) console.warn(`[server] canon worlds left out (their seeds taken): ${lore.skipped.join(', ')}`);
// The hidden worlds (db/hidden.ts): drawn once, then only put right.
const hidden = ensureHiddenGates(repos);
if (hidden.added + hidden.dropped > 0) console.log(`[server] hidden worlds: ${hidden.added} added, ${hidden.dropped} dropped for another planet's address or seed`);
if (!repos.planets.findById(config.startPlanetId)) {
  console.warn(
    `[server] planet ${config.startPlanetId} (START_PLANET_ID) doesn't exist: signup will fail. ` +
      'Import the old database (npm run import:legacy) or seed a dev one (npm run seed:dev).',
  );
}
let realtime: Realtime | undefined;
const app = createApp(config, {
  repos,
  onPlanetsChanged: () => realtime?.planetsChanged(),
  onSignedOut: (userId) => realtime?.signOut(userId),
  onAccountChanged: (userId) => realtime?.accountChanged(userId),
});
if (config.superAdmin === null) console.warn('[server] no SUPER_ADMIN: nobody edits other planets or makes admins');
if (config.recovery?.smtp === null) console.log('[server] no SMTP_HOST: recovery emails are printed here instead of sent');
else if (!config.recovery) console.warn('[server] no SMTP_HOST: password recovery is off');

const server = app.listen(config.port, () => {
  console.log(`[server] Stargate server on http://localhost:${config.port}`);
});
// socket.io on the same server and port: /socket.io
realtime = attachRealtime(server, { repos, startPlanetId: config.startPlanetId, superAdmin: config.superAdmin, trustProxy: config.trustProxy });

const stop = () => {
  void realtime?.close().finally(() => {
    server.close(() => {
      db.close();
      process.exit(0);
    });
  });
};
process.on('SIGINT', stop);
process.on('SIGTERM', stop);
