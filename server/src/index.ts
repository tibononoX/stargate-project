// Starts the server: reads .env (if present), listens, stops cleanly on Ctrl+C or a CapRover redeploy.
import fs from 'node:fs';
import { loadConfig } from './config.js';
import { createApp } from './app.js';
import path from 'node:path';
import { DB_FILE_NAME, openDatabase } from './db/database.js';

if (fs.existsSync('.env')) process.loadEnvFile('.env');

const config = loadConfig();
fs.mkdirSync(config.dataDir, { recursive: true });
// Opening the database brings its schema up to date (migrations). Routes use it from Phase 4.
const db = openDatabase(path.join(config.dataDir, DB_FILE_NAME));
const app = createApp(config);

const server = app.listen(config.port, () => {
  console.log(`[server] Stargate server on http://localhost:${config.port}`);
});

const stop = () => {
  server.close(() => {
    db.close();
    process.exit(0);
  });
};
process.on('SIGINT', stop);
process.on('SIGTERM', stop);
