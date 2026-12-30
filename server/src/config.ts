// Server settings, read once from the environment (.env in development). Every variable is in .env.example.
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseAddress, type SmtpSettings } from './mail/smtp.js';

export type Config = {
  port: number;
  dataDir: string; // the SQLite database (a CapRover persistent volume in production)
  webDir: string; // the built web app (web/dist) served at /
  trustProxy: boolean; // behind CapRover's nginx: use the real client address for rate limits
  cookieSecure: boolean; // session cookie only over HTTPS (production)
  startPlanetId: number; // where new players and guests arrive (Earth)
  /** The Android app (a Trusted Web Activity, mobile/): its package and signing keys, for /.well-known/assetlinks.json. */
  android: { package: string; certFingerprints: string[] };
  /**
   * The address the legal page gives for questions and privacy requests (/api/contact), or null. Set in
   * CapRover, not in the repository (it is public: no emails in it).
   */
  contactEmail: string | null;
  /**
   * Password recovery by email: the site's address (the links in the emails start with it) and the mail server
   * (null: onto the console, in development only). Null: no recovery (production without SMTP_HOST).
   */
  recovery: { publicUrl: string; smtp: SmtpSettings | null } | null;
  /** The super admin's account id (SUPER_ADMIN, set in CapRover): whatever is possible (access.ts). Null: none. */
  superAdmin: number | null;
  /** The key of whoever sends the friends' page its list (friends.ts), by its SHA-256 alone (FRIENDS_KEY_SHA256, set in CapRover). Null: there is no such page. */
  friendsKey: string | null;
  /** The public half of the key the game's releases are signed with (releases.ts): the repository's releases.pub, or RELEASES_KEY in its place (a server for tries). Null: this
   *  site takes and gives none. */
  releasesKey: string | null;
};

/** A plausible email address (no spaces, one @, a dot in the domain). */
const EMAIL = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

function contactEmail(value: string | undefined): string | null {
  const email = (value ?? '').trim();
  if (!email) return null;
  if (!EMAIL.test(email)) throw new Error(`CONTACT_EMAIL: "${email}" is not an email address`);
  return email;
}

/** A signing certificate's SHA-256 fingerprint, as `keytool` prints it: 32 hex bytes joined by colons. */
const FINGERPRINT = /^([0-9A-F]{2}:){31}[0-9A-F]{2}$/;

function fingerprints(value: string | undefined): string[] {
  const list = (value ?? '').split(/[\s,]+/).filter(Boolean).map((f) => f.toUpperCase());
  const bad = list.find((f) => !FINGERPRINT.test(f));
  if (bad) throw new Error(`ANDROID_CERT_SHA256: "${bad}" is not a SHA-256 fingerprint (AA:BB:... 32 bytes)`);
  return list;
}

/** The site's own address, nothing after it: https://stargate.tibuntu.fr. */
function publicUrl(value: string | undefined): string | null {
  const text = (value ?? '').trim();
  if (!text) return null;
  let url: URL;
  try {
    url = new URL(text);
  } catch {
    throw new Error(`PUBLIC_URL: "${text}" is not an address`);
  }
  if ((url.protocol !== 'https:' && url.protocol !== 'http:') || url.pathname !== '/' || url.search || url.hash || url.username) {
    throw new Error(`PUBLIC_URL: "${text}" should be the site's address only, like https://stargate.tibuntu.fr`);
  }
  return url.origin;
}

/**
 * The mail server, from SMTP_HOST, SMTP_PORT (587, or 465 with SMTP_SECURE=1), SMTP_USER, SMTP_PASS and MAIL_FROM.
 * Without SMTP_HOST: the console in development, no recovery in production. A half-set one stops the server.
 */
function recovery(env: NodeJS.ProcessEnv): Config['recovery'] {
  const host = (env.SMTP_HOST ?? '').trim();
  const url = publicUrl(env.PUBLIC_URL);
  if (!host) return env.NODE_ENV === 'production' ? null : { publicUrl: url ?? 'http://localhost:5180', smtp: null };
  if (!url) throw new Error('PUBLIC_URL: needed with SMTP_HOST (the links in the emails start with it), like https://stargate.tibuntu.fr');
  const from = parseAddress(env.MAIL_FROM ?? '');
  if (!from) throw new Error('MAIL_FROM: needed with SMTP_HOST, as "Stargate <no-reply@example.com>" or an address');
  const port = Number(env.SMTP_PORT) || (env.SMTP_SECURE === '1' ? 465 : 587);
  if (!Number.isInteger(port) || port < 1 || port > 65_535) throw new Error(`SMTP_PORT: "${env.SMTP_PORT}" is not a port`);
  const user = (env.SMTP_USER ?? '').trim() || null;
  const pass = env.SMTP_PASS || null;
  if (user && !pass) throw new Error('SMTP_PASS: needed with SMTP_USER');
  const secure = env.SMTP_SECURE ? env.SMTP_SECURE === '1' : port === 465;
  return { publicUrl: url, smtp: { host, port, secure, user, pass, from } };
}

function superAdmin(value: string | undefined): number | null {
  const text = (value ?? '').trim();
  if (!text) return null;
  const id = Number(text);
  if (!Number.isSafeInteger(id) || id < 1) throw new Error(`SUPER_ADMIN: "${text}" is not an account id`);
  return id;
}

function friendsKey(value: string | undefined): string | null {
  const text = (value ?? '').trim().toLowerCase();
  if (!text) return null;
  if (!/^[0-9a-f]{64}$/.test(text)) throw new Error('FRIENDS_KEY_SHA256: a SHA-256, 64 letters and figures (node scripts/progress.mjs --setup=<address>)');
  return text;
}

// server/src or server/dist -> the repo's web/dist
const defaultWebDir = fileURLToPath(new URL('../../web/dist', import.meta.url));

// The same file the launcher is built with, so that the two never part.
const RELEASES_PUB = fileURLToPath(new URL('../../releases.pub', import.meta.url));

function releasesKey(value: string | undefined): string | null {
  const text = (value ?? '').trim() || (existsSync(RELEASES_PUB) ? readFileSync(RELEASES_PUB, 'utf8').trim() : '');
  return text || null;
}

export function loadConfig(env: NodeJS.ProcessEnv = process.env): Config {
  return {
    port: Number(env.PORT) || 8000,
    dataDir: path.resolve(env.DATA_DIR || './data'),
    webDir: path.resolve(env.WEB_DIR || defaultWebDir),
    trustProxy: env.TRUST_PROXY === '1',
    cookieSecure: env.COOKIE_SECURE ? env.COOKIE_SECURE === '1' : env.NODE_ENV === 'production',
    startPlanetId: Number(env.START_PLANET_ID) || 1,
    android: { package: env.ANDROID_PACKAGE || 'fr.tibuntu.stargate', certFingerprints: fingerprints(env.ANDROID_CERT_SHA256) },
    contactEmail: contactEmail(env.CONTACT_EMAIL),
    recovery: recovery(env),
    superAdmin: superAdmin(env.SUPER_ADMIN),
    friendsKey: friendsKey(env.FRIENDS_KEY_SHA256),
    releasesKey: releasesKey(env.RELEASES_KEY),
  };
}
