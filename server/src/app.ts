// The HTTP app: security headers, the API under /api, the built web app everywhere else.
import fs from 'node:fs';
import path from 'node:path';
import express from 'express';
import helmet from 'helmet';
import { apiRouter, DEFAULT_LIMITS, type RateLimits } from './api/router.js';
import type { Config } from './config.js';
import type { Repositories } from './db/repositories.js';
import { errorHandler, HttpError } from './http.js';
import { consoleMailer, smtpMailer, type Mailer } from './mail/mailer.js';

export type AppDeps = {
  repos: Repositories;
  /** The clock (tests move it). */
  now?: () => Date;
  limits?: Partial<RateLimits>;
  onPlanetsChanged?: () => void;
  /** An account's sessions all ended (a password reset): realtime disconnects its sockets. */
  onSignedOut?: (userId: number) => void;
  /** Sends the emails instead of the configured mail server (tests). */
  mailer?: Mailer;
  /** An account's role changed (the super admin's Accounts tab): realtime shows it. */
  onAccountChanged?: (userId: number) => void;
};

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

export function createApp(config: Config, deps: AppDeps) {
  const app = express();
  app.disable('x-powered-by');
  if (config.trustProxy) app.set('trust proxy', 1); // only CapRover's nginx in front
  app.use(helmet({ contentSecurityPolicy: { useDefaults: false, directives: CSP } }));
  app.use(express.json({ limit: '16kb' }));

  app.use(
    '/api',
    apiRouter({
      repos: deps.repos,
      now: deps.now ?? (() => new Date()),
      session: { secure: config.cookieSecure },
      startPlanetId: config.startPlanetId,
      contactEmail: config.contactEmail,
      limits: { ...DEFAULT_LIMITS, ...deps.limits },
      recovery: config.recovery && {
        publicUrl: config.recovery.publicUrl,
        mailer: deps.mailer ?? (config.recovery.smtp ? smtpMailer(config.recovery.smtp) : consoleMailer()),
      },
      ...(deps.onPlanetsChanged ? { onPlanetsChanged: deps.onPlanetsChanged } : {}),
      ...(deps.onSignedOut ? { onSignedOut: deps.onSignedOut } : {}),
      superAdmin: config.superAdmin,
      ...(deps.onAccountChanged ? { onAccountChanged: deps.onAccountChanged } : {}),
    }),
  );

  serveAssetLinks(app, config.android);
  serveWeb(app, config.webDir);

  app.use(errorHandler);
  return app;
}

// The Android app (mobile/) is a Trusted Web Activity: Chrome shows the site full screen, without its address
// bar, only if the site names the app and the keys it is signed with (Digital Asset Links). None set: 404.
function serveAssetLinks(app: express.Express, android: Config['android']) {
  app.get('/.well-known/assetlinks.json', (_req, res, next) => {
    if (android.certFingerprints.length === 0) return next(new HttpError(404, 'not_found', 'No Android app is configured'));
    res.setHeader('Cache-Control', 'public, max-age=3600');
    res.json([
      {
        relation: ['delegate_permission/common.handle_all_urls'],
        target: { namespace: 'android_app', package_name: android.package, sha256_cert_fingerprints: android.certFingerprints },
      },
    ]);
  });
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
