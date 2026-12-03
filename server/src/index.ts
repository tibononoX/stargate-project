// Starts the server: reads .env (if present), listens, stops cleanly on Ctrl+C or a CapRover redeploy.
import fs from 'node:fs';
import { loadConfig } from './config.js';
import { createApp } from './app.js';

if (fs.existsSync('.env')) process.loadEnvFile('.env');

const config = loadConfig();
fs.mkdirSync(config.dataDir, { recursive: true });
const app = createApp(config);

const server = app.listen(config.port, () => {
  console.log(`[server] Stargate server on http://localhost:${config.port}`);
});

const stop = () => {
  server.close(() => process.exit(0));
};
process.on('SIGINT', stop);
process.on('SIGTERM', stop);
