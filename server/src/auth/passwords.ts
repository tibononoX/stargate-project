// Passwords: argon2id at OWASP's recommended settings. The old app's hashes (m=4096, t=3, p=1) still
// verify; after a successful login they are replaced by a hash at these settings.
import { PASSWORD_MAX, PASSWORD_MIN } from '@stargate/shared';
import argon2 from 'argon2';

export const HASH_OPTIONS = { type: argon2.argon2id, memoryCost: 19_456, timeCost: 2, parallelism: 1 } as const;

export function hashPassword(password: string): Promise<string> {
  return argon2.hash(password, HASH_OPTIONS);
}

/** What is wrong with a new password typed twice (the rules of signup), or null. */
export function newPasswordProblem(password: string, again: string): string | null {
  if (password.length < PASSWORD_MIN) return `At least ${PASSWORD_MIN} characters`;
  if (password.length > PASSWORD_MAX) return `At most ${PASSWORD_MAX} characters`;
  if (password !== again) return "The two passwords don't match";
  return null;
}

/** A hash of nothing in particular: verifying against it costs as much as against a real one. */
let dummyHash: Promise<string> | undefined;

/**
 * Checks `password` against `hash`. With no hash (unknown email) it still runs a verification, so the
 * answer takes the same time and doesn't tell whether the email has an account.
 */
export async function verifyPassword(
  hash: string | undefined,
  password: string,
): Promise<{ ok: boolean; needsRehash: boolean }> {
  if (hash === undefined) {
    dummyHash ??= hashPassword('no account has this password');
    await argon2.verify(await dummyHash, password).catch(() => false);
    return { ok: false, needsRehash: false };
  }
  const ok = await argon2.verify(hash, password).catch(() => false);
  return { ok, needsRehash: ok && argon2.needsRehash(hash, HASH_OPTIONS) };
}
