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
  /** The Android app (a Trusted Web Activity, mobile/): its package and signing keys, for /.well-known/assetlinks.json. */
  android: { package: string; certFingerprints: string[] };
  /**
   * The address the legal page gives for questions and privacy requests (/api/contact), or null. Set in
   * CapRover, not in the repository (it is public: no emails in it).
   */
  contactEmail: string | null;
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
    android: { package: env.ANDROID_PACKAGE || 'fr.tibuntu.stargate', certFingerprints: fingerprints(env.ANDROID_CERT_SHA256) },
    contactEmail: contactEmail(env.CONTACT_EMAIL),
  };
}
