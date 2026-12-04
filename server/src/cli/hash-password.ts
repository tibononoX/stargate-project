// npm run hash-password -w @stargate/server [-- --id <account id>]
//
// Hashes a new password typed at a hidden prompt (twice, never as an argument: it would land in the shell
// history) and prints the hash, to set a password by hand: for a player locked out of the old live app, which
// has no password recovery. With --id, also prints the statement for the old app's MySQL database. The hash
// alone can't log anyone in; still, keep it out of chats and the repository.
import { parseArgs } from 'node:util';
import argon2 from 'argon2';
import { hashPassword, newPasswordProblem } from '../auth/passwords.js';
import { legacyPasswordUpdate } from '../import/legacy.js';
import { promptHidden } from './prompt.js';

const { values } = parseArgs({ options: { id: { type: 'string' } } });
const id = values.id === undefined ? null : Number(values.id);
if (id !== null && (!Number.isSafeInteger(id) || id < 1)) {
  console.error('usage: hash-password [-- --id <account id>]');
  process.exit(2);
}

const password = await promptHidden('New password: ');
const problem = newPasswordProblem(password, await promptHidden('Once more: '));
if (problem) {
  console.error(problem);
  process.exit(1);
}
const hash = await hashPassword(password);
if (!(await argon2.verify(hash, password))) throw new Error('the new hash does not verify');

console.log(`\nargon2id hash:\n${hash}`);
if (id !== null) {
  console.log(`\nFor the old live app, at the mysql> prompt of its database (stargate_db):\n${legacyPasswordUpdate(id, hash)}`);
  console.log('\nPaste it there as it is: inside a shell\'s double quotes, the $ signs would be read as variables.');
}
