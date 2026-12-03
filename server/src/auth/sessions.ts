// Sessions: a random token in an httpOnly cookie; the database keeps only its SHA-256, so a copy of the
// database can't be used to log in. Logging out deletes the row, so a stolen cookie stops working too.
import crypto from 'node:crypto';
import type { Request, Response } from 'express';
import type { Repositories, User } from '../db/repositories.js';

export const SESSION_COOKIE = 'sg_session';
export const SESSION_DAYS = 30;

export type SessionOptions = { secure: boolean };

export function hashToken(token: string): string {
  return crypto.createHash('sha256').update(token).digest('hex');
}

/** Creates a session for `userId` and sets its cookie. */
export function startSession(repos: Repositories, res: Response, userId: number, now: Date, options: SessionOptions): void {
  const token = crypto.randomBytes(32).toString('base64url');
  const expires = new Date(now.getTime() + SESSION_DAYS * 86_400_000);
  repos.sessions.deleteExpired(now.toISOString());
  repos.sessions.create({
    tokenHash: hashToken(token),
    userId,
    createdAt: now.toISOString(),
    expiresAt: expires.toISOString(),
  });
  res.cookie(SESSION_COOKIE, token, {
    httpOnly: true,
    sameSite: 'strict',
    secure: options.secure,
    path: '/',
    expires,
  });
}

/** Deletes the request's session row, if any (before a new login replaces the cookie). */
export function dropSession(repos: Repositories, req: Request): void {
  const token = readCookie(req, SESSION_COOKIE);
  if (token) repos.sessions.delete(hashToken(token));
}

/** Deletes the request's session (if any) and clears its cookie. */
export function endSession(repos: Repositories, req: Request, res: Response, options: SessionOptions): void {
  dropSession(repos, req);
  res.clearCookie(SESSION_COOKIE, { httpOnly: true, sameSite: 'strict', secure: options.secure, path: '/' });
}

/** The logged-in user, or `undefined` for a guest (no cookie, unknown or expired token). Works for HTTP
 * requests and for socket.io handshakes (both carry the Cookie header). */
export function sessionUser(repos: Repositories, req: Pick<Request, 'headers'>, now: Date): User | undefined {
  const token = readCookie(req, SESSION_COOKIE);
  if (!token) return undefined;
  const session = repos.sessions.findValid(hashToken(token), now.toISOString());
  return session ? repos.users.findById(session.userId) : undefined;
}

/** Reads one cookie from the Cookie header (no cookie-parser needed for a single value). */
export function readCookie(req: Pick<Request, 'headers'>, name: string): string | undefined {
  const header = req.headers.cookie;
  if (!header) return undefined;
  for (const part of header.split(';')) {
    const index = part.indexOf('=');
    if (index === -1 || part.slice(0, index).trim() !== name) continue;
    const value = part.slice(index + 1).trim();
    try {
      return decodeURIComponent(value);
    } catch {
      return undefined;
    }
  }
  return undefined;
}
