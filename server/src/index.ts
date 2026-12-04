// Starts the server: reads .env (if present), listens, stops cleanly on Ctrl+C or a CapRover redeploy.
import fs from 'node:fs';
import { loadConfig } from './config.js';
import { createApp } from './app.js';
import path from 'node:path';
import { DB_FILE_NAME, openDatabase } from './db/database.js';
import { createRepositories } from './db/repositories.js';
import { attachRealtime, type Realtime } from './realtime/server.js';

if (fs.existsSync('.env')) process.loadEnvFile('.env');

const config = loadConfig();
fs.mkdirSync(config.dataDir, { recursive: true });
// Opening the database brings its schema up to date (migrations).
const db = openDatabase(path.join(config.dataDir, DB_FILE_NAME));
const repos = createRepositories(db);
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
realtime = attachRealtime(server, { repos, startPlanetId: config.startPlanetId, superAdmin: config.superAdmin });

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
