// The REST API under /api: health, contact, glyphs, planets (and the planet editor), signup, login, logout, me,
// password recovery (forgot, reset).
// Realtime (gates, presence, chat, travel) is socket.io, from Phase 5.
import { PROTOCOL_VERSION, biomeColors, resolveEnvironment } from '@stargate/shared';
import express, { type Request } from 'express';
import { rateLimit } from 'express-rate-limit';
import { hashPassword, verifyPassword } from '../auth/passwords.js';
import { newResetToken, recoveryMail, resetLink, RESET_TTL_MS, RESETS_PER_HOUR } from '../auth/recovery.js';
import { dropSession, endSession, hashToken, sessionUser, startSession, type SessionOptions } from '../auth/sessions.js';
import type { Repositories, User } from '../db/repositories.js';
import { HttpError, parseBody } from '../http.js';
import type { Mailer } from '../mail/mailer.js';
import { isSendableAddress } from '../mail/smtp.js';
import { forgotInput, loginInput, planetInput, planetLookInput, resetInput, signupInput, type PlanetInput } from './schemas.js';
import { meView, planetView } from './views.js';

export type RateLimits = {
  /** Failed logins per IP per 15 minutes. */
  login: number;
  /** Signups (and planet creations) per IP per hour. */
  signup: number;
  /** Any API request per IP per minute. */
  api: number;
  /** Planet edits per IP per minute. */
  edit: number;
  /** Recovery emails asked for per IP per hour (each account also gets at most RESETS_PER_HOUR). */
  recovery: number;
};

export const DEFAULT_LIMITS: RateLimits = { login: 10, signup: 5, api: 300, edit: 20, recovery: 5 };

export type ApiDeps = {
  repos: Repositories;
  now: () => Date;
  session: SessionOptions;
  /** Where new players arrive (the old app: Earth, id 1). */
  startPlanetId: number;
  limits: RateLimits;
  /** A planet was created or changed (realtime reloads the planet list and tells the clients). */
  onPlanetsChanged?: () => void;
  /** The legal page's contact address (CONTACT_EMAIL), or null. */
  contactEmail: string | null;
  /** Password recovery: the site's address for the links, and how emails leave. Null: this server sends none. */
  recovery: { publicUrl: string; mailer: Mailer } | null;
  /** Every session of this account was ended (a new password): realtime disconnects its sockets. */
  onSignedOut?: (userId: number) => void;
};

export function apiRouter(deps: ApiDeps) {
  const { repos, now } = deps;
  const api = express.Router();

  api.use((_req, res, next) => {
    res.setHeader('Cache-Control', 'no-store');
    next();
  });
  api.use(limiter(60_000, deps.limits.api));
  api.use(sameOriginWrites);

  api.get('/health', (_req, res) => {
    res.json({ ok: true, protocol: PROTOCOL_VERSION });
  });

  // The legal page's contact: from the server's settings, so it is never in the public repository.
  api.get('/contact', (_req, res) => {
    res.json({ email: deps.contactEmail });
  });

  api.get('/glyphs', (_req, res) => {
    res.json({ glyphs: repos.glyphs.list() });
  });

  api.get('/planets', (_req, res) => {
    res.json({ planets: repos.planets.list().map(planetView) });
  });

  api.get('/planets/:id', (req, res) => {
    const id = Number(req.params.id);
    const planet = Number.isSafeInteger(id) ? repos.planets.findById(id) : undefined;
    if (!planet) throw new HttpError(404, 'not_found', 'No such planet');
    res.json({ planet: planetView(planet) });
  });

  api.get('/me', (req, res) => {
    const user = sessionUser(repos, req, now());
    res.json({ user: user ? meView(repos, user) : null });
  });

  api.post(
    '/auth/signup',
    limiter(3_600_000, deps.limits.signup),
    async (req, res) => {
      const input = parseBody(signupInput, req.body);
      const conflicts: Record<string, string> = {};
      if (repos.users.findByEmail(input.email)) conflicts.email = 'An account already uses this email';
      Object.assign(conflicts, planetConflicts(repos, input.planet));
      if (Object.keys(conflicts).length > 0) throw conflict(conflicts);

      const passwordHash = await hashPassword(input.password);
      const createdAt = now().toISOString();
      const user = createOrConflict(() =>
        repos.transaction(() => {
          const created = repos.users.create({
            username: input.username,
            email: input.email,
            passwordHash,
            createdAt,
            currentPlanetId: deps.startPlanetId,
          });
          createPlanet(repos, input.planet, created.id);
          return created;
        }),
      );
      deps.onPlanetsChanged?.();
      dropSession(repos, req);
      startSession(repos, res, user.id, now(), deps.session);
      res.status(201).json({ user: meView(repos, user) });
    },
  );

  api.post(
    '/auth/login',
    limiter(15 * 60_000, deps.limits.login, true),
    async (req, res) => {
      const input = parseBody(loginInput, req.body);
      const user = repos.users.findByEmail(input.email);
      const { ok, needsRehash } = await verifyPassword(user?.passwordHash, input.password);
      if (!user || !ok) throw new HttpError(401, 'invalid_credentials', 'Wrong email or password');
      // Old hashes (the old app's lighter settings) are upgraded now that we have the password.
      if (needsRehash) repos.users.setPasswordHash(user.id, await hashPassword(input.password));
      dropSession(repos, req);
      startSession(repos, res, user.id, now(), deps.session);
      res.json({ user: meView(repos, user) });
    },
  );

  api.post('/auth/logout', (req, res) => {
    endSession(repos, req, res, deps.session);
    res.status(204).end();
  });

  // Password recovery (auth/recovery.ts). Whether this server can send the emails (the login page's link).
  api.get('/auth/recovery', (_req, res) => {
    res.json({ available: deps.recovery !== null });
  });

  // A link by email. The answer is the same, and as quick, whether an account uses the address or not (the email
  // leaves after it): nobody learns from it who plays here.
  api.post('/auth/forgot', limiter(3_600_000, deps.limits.recovery), (req, res) => {
    const recovery = deps.recovery;
    if (!recovery) throw new HttpError(503, 'unavailable', "This server can't send emails");
    const input = parseBody(forgotInput, req.body);
    const at = now();
    repos.passwordResets.deleteExpired(at.toISOString());
    const user = repos.users.findByEmail(input.email);
    const since = new Date(at.getTime() - RESET_TTL_MS).toISOString();
    if (user && isSendableAddress(user.email) && repos.passwordResets.countSince(user.id, since) < RESETS_PER_HOUR) {
      const { token, tokenHash } = newResetToken();
      repos.passwordResets.create({
        tokenHash,
        userId: user.id,
        createdAt: at.toISOString(),
        expiresAt: new Date(at.getTime() + RESET_TTL_MS).toISOString(),
      });
      const mail = recoveryMail(user.username, user.email, resetLink(recovery.publicUrl, token));
      recovery.mailer.send(mail).catch((error: unknown) => {
        console.error('[mail] a recovery email was not sent:', error instanceof Error ? error.message : 'unknown error');
      });
    }
    res.status(202).json({ ok: true });
  });

  // A new password with the emailed link. The link is used up, and with the old password go the account's other
  // links and every session (a thief still logged in is logged out); this browser is logged in.
  api.post(
    '/auth/reset',
    limiter(15 * 60_000, deps.limits.login, true),
    async (req, res) => {
      const input = parseBody(resetInput, req.body);
      const tokenHash = hashToken(input.token);
      const expired = () => new HttpError(400, 'invalid_token', 'This link has expired or was already used: ask for a new one');
      if (repos.passwordResets.findValid(tokenHash, now().toISOString()) === undefined) throw expired();
      const passwordHash = await hashPassword(input.password);
      // Checked again as it is used up: of two requests with one link, only one changes the password.
      const user = repos.transaction(() => {
        const userId = repos.passwordResets.consume(tokenHash, now().toISOString());
        if (userId === undefined) return undefined;
        repos.users.setPasswordHash(userId, passwordHash);
        repos.passwordResets.deleteForUser(userId);
        repos.sessions.deleteForUser(userId);
        return repos.users.findById(userId);
      });
      if (!user) throw expired();
      deps.onSignedOut?.(user.id);
      dropSession(repos, req);
      startSession(repos, res, user.id, now(), deps.session);
      res.json({ user: meView(repos, user) });
    },
  );

  // For accounts without a planet (old signups whose second request failed).
  api.post('/me/planet', limiter(3_600_000, deps.limits.signup), (req, res) => {
    const user = requireUser(req);
    if (repos.planets.findByOwner(user.id)) throw new HttpError(409, 'has_planet', 'You already have a planet');
    const input = parseBody(planetInput, req.body);
    const conflicts = planetConflicts(repos, input);
    if (Object.keys(conflicts).length > 0) throw conflict(conflicts);
    const planet = createOrConflict(() => repos.transaction(() => createPlanet(repos, input, user.id)));
    deps.onPlanetsChanged?.();
    res.status(201).json({ planet: planetView(planet), user: meView(repos, user) });
  });

  // The planet editor: its owner (or an admin) changes the seed, colours and environment. The name and
  // address stay: they're in other players' address books.
  api.put('/planets/:id', limiter(60_000, deps.limits.edit), (req, res) => {
    const user = requireUser(req);
    const id = Number(req.params.id);
    const planet = Number.isSafeInteger(id) ? repos.planets.findById(id) : undefined;
    if (!planet) throw new HttpError(404, 'not_found', 'No such planet');
    if (planet.ownerId !== user.id && user.role !== 'admin') throw new HttpError(403, 'not_yours', 'This planet is not yours');
    const input = parseBody(planetLookInput, req.body);
    // The player chooses the biome, bedrock, mount and detail; the air, sky, star, day and moons come from
    // the seed, whatever is sent. The hills and ground follow the biome (and the star, for plants).
    const environment = resolveEnvironment(input.environment, input.seed);
    const land = biomeColors(environment, input.seed);
    const updated = repos.planets.updateLook(planet.id, {
      seed: input.seed,
      frontColor: land.front,
      midColor: land.mid,
      skyColor: input.colors.sky,
      environment,
    })!;
    deps.onPlanetsChanged?.();
    res.json({ planet: planetView(updated) });
  });

  api.use((_req, _res, next) => next(new HttpError(404, 'not_found', 'Not found')));
  return api;

  function requireUser(req: Request): User {
    const user = sessionUser(repos, req, now());
    if (!user) throw new HttpError(401, 'not_logged_in', 'Log in first');
    return user;
  }
}

function createPlanet(repos: Repositories, input: PlanetInput, ownerId: number) {
  // With an environment, the hills and ground are its biome's colours; without one (old clients), the
  // colours given choose the biome later, as for imported planets.
  const environment = input.environment ? resolveEnvironment(input.environment, input.seed) : null;
  const land = environment ? biomeColors(environment, input.seed) : input.colors;
  return repos.planets.create({
    name: input.name,
    seed: input.seed,
    frontColor: land.front,
    midColor: land.mid,
    skyColor: input.colors.sky,
    gateAddress: input.address,
    pooGlyphId: input.poo,
    dialMode: input.dialMode,
    ownerId,
    environment,
  });
}

function planetConflicts(repos: Repositories, planet: PlanetInput): Record<string, string> {
  const conflicts: Record<string, string> = {};
  if (repos.planets.isNameTaken(planet.name)) conflicts['planet.name'] = 'A planet already has this name';
  if (repos.planets.isAddressTaken(planet.address)) conflicts['planet.address'] = 'A planet already has this address';
  return conflicts;
}

const conflict = (fields: Record<string, string>) => new HttpError(409, 'taken', 'Already taken', fields);

/** Two signups racing for the same email, name or address: the loser gets the same 409 as a checked conflict. */
function createOrConflict<T>(create: () => T): T {
  try {
    return create();
  } catch (error) {
    const message = error instanceof Error ? error.message : '';
    if ((error as { code?: string }).code !== 'SQLITE_CONSTRAINT_UNIQUE') throw error;
    if (message.includes('users.email')) throw conflict({ email: 'An account already uses this email' });
    if (message.includes('planets.name')) throw conflict({ 'planet.name': 'A planet already has this name' });
    if (message.includes('planets.gate_address')) throw conflict({ 'planet.address': 'A planet already has this address' });
    throw error;
  }
}

function limiter(windowMs: number, limit: number, onlyFailures = false) {
  return rateLimit({
    windowMs,
    limit,
    standardHeaders: 'draft-8',
    legacyHeaders: false,
    skipSuccessfulRequests: onlyFailures,
    handler: (_req, _res, next) => next(new HttpError(429, 'rate_limited', 'Too many requests, try again later')),
  });
}

/**
 * Refuses writes sent from another site. The session cookie is SameSite=Strict already; this also stops
 * a cross-site form from logging someone in or out (those need no cookie).
 */
function sameOriginWrites(req: Request, _res: express.Response, next: express.NextFunction) {
  if (req.method === 'GET' || req.method === 'HEAD' || req.method === 'OPTIONS') return next();
  const origin = req.get('origin');
  if (origin === undefined) return next(); // not a browser, or a same-origin request from an old browser
  let host: string | undefined;
  try {
    host = new URL(origin).host;
  } catch {
    host = undefined;
  }
  if (host !== req.get('host')) return next(new HttpError(403, 'bad_origin', 'Requests must come from this site'));
  next();
}
