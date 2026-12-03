// The HTTP app: security headers, the API under /api, the built web app everywhere else.
import fs from 'node:fs';
import path from 'node:path';
import express from 'express';
import helmet from 'helmet';
import { PROTOCOL_VERSION } from '@stargate/shared';
import type { Config } from './config.js';
import { errorHandler, HttpError } from './http.js';

// One origin for the page, the API and the socket: everything is 'self'. Sounds are files (media-src).
export const CSP = {
  defaultSrc: ["'self'"],
  connectSrc: ["'self'"],
  imgSrc: ["'self'", 'data:', 'blob:'],
  mediaSrc: ["'self'", 'blob:'],
  styleSrc: ["'self'"],
  scriptSrc: ["'self'"],
  fontSrc: ["'self'"],
  objectSrc: ["'none'"],
  frameAncestors: ["'none'"],
  baseUri: ["'none'"],
  formAction: ["'self'"],
};

export function createApp(config: Config) {
  const app = express();
  app.disable('x-powered-by');
  if (config.trustProxy) app.set('trust proxy', 1); // only CapRover's nginx in front
  app.use(helmet({ contentSecurityPolicy: { useDefaults: false, directives: CSP } }));
  app.use(express.json({ limit: '16kb' }));

  const api = express.Router();
  api.get('/health', (_req, res) => {
    res.json({ ok: true, protocol: PROTOCOL_VERSION });
  });
  api.use((_req, _res, next) => next(new HttpError(404, 'not_found', 'Not found')));
  app.use('/api', api);

  serveWeb(app, config.webDir);

  app.use(errorHandler);
  return app;
}

// Vite's hashed files (assets/) are kept a year; the page itself is checked every time, so a new
// version shows on the next visit. Any other address gets the page (the web app has its own routes).
function serveWeb(app: express.Express, webDir: string) {
  const index = path.join(webDir, 'index.html');
  app.use(
    '/assets',
    express.static(path.join(webDir, 'assets'), { immutable: true, maxAge: '1y', fallthrough: false }),
  );
  app.use(express.static(webDir, { index: false, maxAge: 0 }));
  app.get('/{*path}', (_req, res, next) => {
    if (!fs.existsSync(index)) return next(new HttpError(404, 'no_web_build', 'The web app is not built (npm run build)'));
    res.setHeader('Cache-Control', 'no-cache');
    res.sendFile(index);
  });
}
