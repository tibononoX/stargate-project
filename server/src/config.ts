// Server settings, read once from the environment (.env in development). Every variable is in .env.example.
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export type Config = {
  port: number;
  dataDir: string; // the SQLite database (a CapRover persistent volume in production)
  webDir: string; // the built web app (web/dist) served at /
  trustProxy: boolean; // behind CapRover's nginx: use the real client address for rate limits
  cookieSecure: boolean; // session cookie only over HTTPS (production)
  startPlanetId: number; // where new players and guests arrive (Earth)
};

// server/src or server/dist -> the repo's web/dist
const defaultWebDir = fileURLToPath(new URL('../../web/dist', import.meta.url));

export function loadConfig(env: NodeJS.ProcessEnv = process.env): Config {
  return {
    port: Number(env.PORT) || 8000,
    dataDir: path.resolve(env.DATA_DIR || './data'),
    webDir: path.resolve(env.WEB_DIR || defaultWebDir),
    trustProxy: env.TRUST_PROXY === '1',
    cookieSecure: env.COOKIE_SECURE ? env.COOKIE_SECURE === '1' : env.NODE_ENV === 'production',
    startPlanetId: Number(env.START_PLANET_ID) || 1,
  };
}
