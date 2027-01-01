// The HTTP app: security headers, the API under /api, the built web app everywhere else.
import fs from 'node:fs';
import path from 'node:path';
import express from 'express';
import helmet from 'helmet';
import { GAME_PATH, isToolPath, TOOL_CODE } from '@stargate/shared';
import { isAdmin } from './access.js';
import { apiRouter, DEFAULT_LIMITS, type RateLimits } from './api/router.js';
import { readCookie, SESSION_COOKIE, sessionUser } from './auth/sessions.js';
import type { Config } from './config.js';
import type { Repositories } from './db/repositories.js';
import { downloadPages } from './download.js';
import { FRIENDS_PATH, friendsPage, noFriends } from './friends.js';
import { LORE_PATH, lorePage } from './lore.js';
import { errorHandler, HttpError } from './http.js';
import { consoleMailer, smtpMailer, type Mailer } from './mail/mailer.js';
import { givePage, publicKey, releases, RELEASES_PATH, type Branch, type Releases } from './releases.js';
import { runs } from './runs.js';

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

/**
 * Stargate Galaxy, the 3D game (rust/, docs/rust-plan/17-in-the-browser.md), took Play in 3D's address: a page of its own, all it loads in the tools'
 * code. WebAssembly runs only where the page says it may; the memory its threads share is given only to a page nothing from elsewhere is loaded in.
 */
const GALAXY_PATH = '/tools/camera';
const GALAXY_CODE = `${TOOL_CODE}galaxy`;
const GALAXY_CSP = { ...CSP, scriptSrc: ["'self'", "'wasm-unsafe-eval'"] };

export function createApp(config: Config, deps: AppDeps) {
  const app = express();
  app.disable('x-powered-by');
  if (config.trustProxy) app.set('trust proxy', 1); // only CapRover's nginx in front
  // (Before the site's own headers and its guard: it has its own.)
  app.use(FRIENDS_PATH, config.friendsKey ? friendsPage({ dir: path.join(config.dataDir, 'friends'), key: config.friendsKey }) : noFriends);
  app.use(helmet({ contentSecurityPolicy: { useDefaults: false, directives: CSP } }));
  app.use([GALAXY_PATH, GALAXY_CODE, RELEASES_PATH], helmet.contentSecurityPolicy({ useDefaults: false, directives: GALAXY_CSP }), helmet.crossOriginEmbedderPolicy());
  // (Before the site reads what is sent to it: a release's files are taken as they come.)
  const line = (branch: Branch, folder: string, key: string) => releases({ dir: path.join(config.dataDir, folder), key: publicKey(key), now: deps.now ?? (() => new Date()), branch });
  if (config.releasesKey) app.use(`${RELEASES_PATH}/runs`, runs({ dir: path.join(config.dataDir, 'runs'), key: publicKey(config.releasesKey), now: deps.now ?? (() => new Date()) }));
  if (config.releasesKey) app.use(`${RELEASES_PATH}/dev`, line('dev', 'releases-dev', config.releasesKey).router);
  const sent = config.releasesKey ? line('live', 'releases', config.releasesKey) : null;
  if (sent) app.use(RELEASES_PATH, sent.router, downloadPages({ sent }));
  app.use(LORE_PATH, lorePage());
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
  guardTools(app, config, deps);
  serveGalaxy(app, config.webDir, sent);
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

// The tools (shared tools.ts: the hub, which is the home page, the viewer, the galaxy explorer, /tools) are the admins' and
// the super admin's (the owner's rule, 2026-12-07): anyone else asking for one is sent to the game, and their code (the web
// build puts it in /assets/tools) isn't there for them. The browser asks for it again each time, so an account logged
// out, or no longer an admin's, has none of it left.
function guardTools(app: express.Express, config: Config, deps: AppDeps) {
  app.use((req, res, next) => {
    const code = fileAsked(req.path).startsWith(TOOL_CODE);
    if (!code && !isToolPath(req.path)) return next();
    const user = sessionUser(deps.repos, req, deps.now?.() ?? new Date());
    if (isAdmin(config.superAdmin, user ?? null)) {
      if (code) res.setHeader('Cache-Control', 'private, no-cache');
      return next();
    }
    // A link on another site: the browser holds the session's cookie back (SameSite=Strict), so who is asking isn't known
    // yet. The page is the same for all and holds no tool; it asks for the tool's code itself, with the cookie, and goes to
    // the game if there is none for it (web App.tsx).
    if (!code && req.get('Sec-Fetch-Site') === 'cross-site' && !readCookie(req, SESSION_COOKIE)) return next();
    res.setHeader('Cache-Control', 'no-store');
    if (code) return next(new HttpError(404, 'not_found', 'Not found'));
    res.redirect(GAME_PATH);
  });
}

/** The file an address leads to, however it is written (//, .., %2e, capitals): as express.static finds it. */
function fileAsked(address: string): string {
  try {
    return path.posix.normalize(decodeURIComponent(address).replaceAll('\\', '/')).toLowerCase();
  } catch {
    return ''; // (express.static refuses it too.)
  }
}

// Stargate Galaxy's page, and its large files as they were compressed when it was built (rust/tools/web.mjs): the game is 69 MB, 4.4 so.
// The current release's in its place once there is one (releases.ts).
// Not there (a site built without it, or one who came from another site, whose cookie the browser held back): the web app says so, or asks again.
function serveGalaxy(app: express.Express, webDir: string, sent: Releases | null) {
  const folder = path.join(webDir, GALAXY_CODE);
  app.get(GALAXY_PATH, (req, res, next) => {
    if (req.get('Sec-Fetch-Site') === 'cross-site' && !readCookie(req, SESSION_COOKIE)) return next();
    const html = sent?.page();
    if (html !== undefined) return givePage(res, html);
    if (!fs.existsSync(path.join(folder, 'index.html'))) return next();
    res.setHeader('Cache-Control', 'no-cache');
    res.sendFile('index.html', { root: folder });
  });
  app.get(`${GALAXY_CODE}/:file`, (req, res, next) => {
    const file = `${path.basename(req.params.file)}.br`;
    res.vary('Accept-Encoding');
    if (!req.acceptsEncodings('br') || !fs.existsSync(path.join(folder, file))) return next();
    res.type(path.extname(req.params.file));
    res.setHeader('Content-Encoding', 'br');
    res.sendFile(file, { root: folder });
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
