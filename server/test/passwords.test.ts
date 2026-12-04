import argon2 from 'argon2';
import { PASSWORD_MIN } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { hashPassword, newPasswordProblem } from '../src/auth/passwords.js';
import { legacyPasswordUpdate } from '../src/import/legacy.js';

describe('setting a password by hand (npm run hash-password)', () => {
  it('asks for a password as signup does, typed the same twice', () => {
    expect(newPasswordProblem('x'.repeat(PASSWORD_MIN - 1), 'x'.repeat(PASSWORD_MIN - 1))).toBe(`At least ${PASSWORD_MIN} characters`);
    expect(newPasswordProblem('x'.repeat(300), 'x'.repeat(300))).toMatch(/At most/);
    expect(newPasswordProblem('correct horse battery', 'correct horse batterY')).toBe("The two passwords don't match");
    expect(newPasswordProblem('correct horse battery', 'correct horse battery')).toBeNull();
  });

  it("prints the old app's MySQL statement for a hash that argon2 verifies, whatever its settings", async () => {
    const hash = await hashPassword('correct horse battery');
    expect(await argon2.verify(hash, 'correct horse battery')).toBe(true);
    expect(legacyPasswordUpdate(4, hash)).toBe(`UPDATE \`user\` SET \`password\` = '${hash}' WHERE \`id\` = 4;`);
    // The old app's own hashes have the same form.
    const old = '$argon2id$v=19$m=4096,t=3,p=1$qPgz8WW/uJmACNf5R/n+HQ$Rub97ZSLD5ebkupjRs/0yoUbtaStHAQqFAT6auuDqqA';
    expect(legacyPasswordUpdate(1, old)).toContain(`'${old}'`);
  });

  it('refuses anything that is not an account id or an argon2id hash (nothing can break out of the quotes)', async () => {
    const hash = await hashPassword('correct horse battery');
    for (const id of [0, -1, 1.5, Number.NaN]) expect(() => legacyPasswordUpdate(id, hash)).toThrow(/account id/);
    for (const bad of ["x' OR '1'='1", `${hash}'; DROP TABLE user; --`, '$2b$10$abcdefghijklmnopqrstuv', '']) {
      expect(() => legacyPasswordUpdate(4, bad)).toThrow(/argon2id/);
    }
  });
});
