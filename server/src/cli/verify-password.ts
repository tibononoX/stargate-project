// npm run verify-password -w @stargate/server -- --email <email> [--db <file.db>]
//
// Checks that an account's password still works against an imported database. The password is typed
// at a hidden prompt, never passed as an argument (it would land in the shell history).
import fs from 'node:fs';
import path from 'node:path';
import { parseArgs } from 'node:util';
import { fromCaller } from './paths.js';
import argon2 from 'argon2';
import { loadConfig } from '../config.js';
import { DB_FILE_NAME, openDatabase } from '../db/database.js';
import { createRepositories } from '../db/repositories.js';

const { values } = parseArgs({ options: { email: { type: 'string' }, db: { type: 'string' } } });
if (!values.email) {
  console.error('usage: verify-password -- --email <email> [--db <file.db>]');
  process.exit(2);
}

const file = values.db ? fromCaller(values.db) : path.join(loadConfig().dataDir, DB_FILE_NAME);
if (!fs.existsSync(file)) {
  console.error(`No database at ${file}: run import:legacy first, or pass --db.`);
  process.exit(1);
}
const db = openDatabase(file);
const user = createRepositories(db).users.findByEmail(values.email);
db.close();
if (!user) {
  console.log('No account with that email in', file);
  process.exit(1);
}

const password = await promptHidden('Password: ');
const ok = await argon2.verify(user.passwordHash, password).catch(() => false);
console.log(ok ? `OK: the password matches account ${user.id}.` : `No match for account ${user.id}.`);
process.exit(ok ? 0 : 1);

function promptHidden(question: string): Promise<string> {
  const stdin = process.stdin;
  if (!stdin.isTTY) throw new Error('run this in a terminal: the password is read from the keyboard');
  process.stdout.write(question);
  stdin.setRawMode(true);
  stdin.resume();
  stdin.setEncoding('utf8');
  return new Promise((resolve) => {
    let typed = '';
    const onData = (chunk: string) => {
      for (const ch of chunk) {
        if (ch === '\r' || ch === '\n') {
          stdin.setRawMode(false);
          stdin.pause();
          stdin.off('data', onData);
          process.stdout.write('\n');
          resolve(typed);
          return;
        }
        if (ch === '\u0003') process.exit(130); // Ctrl+C
        if (ch === '\u0008' || ch === '\u007f') typed = typed.slice(0, -1);
        else typed += ch;
      }
    };
    stdin.on('data', onData);
  });
}
