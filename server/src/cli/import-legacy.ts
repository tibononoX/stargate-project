// npm run import:legacy -w @stargate/server -- --dump <stargate.sql[.gz]> [--out <file.db>] [--force]
//
// Builds a fresh SQLite database from a mysqldump of the old app. The old database is never touched
// (the importer only reads the file). The new file is written next to the target and renamed into place
// at the end, so a failed import leaves nothing half-written. Re-runnable: at cutover, run it again on a
// fresh dump with --force.
import fs from 'node:fs';
import path from 'node:path';
import { parseArgs } from 'node:util';
import { fromCaller } from './paths.js';
import zlib from 'node:zlib';
import { loadConfig } from '../config.js';
import { DB_FILE_NAME, openDatabase } from '../db/database.js';
import { formatReport, importLegacy } from '../import/legacy.js';

const { values } = parseArgs({
  options: {
    dump: { type: 'string' },
    out: { type: 'string' },
    database: { type: 'string' },
    force: { type: 'boolean', default: false },
  },
});

if (!values.dump) {
  console.error('usage: import:legacy -- --dump <file.sql[.gz]> [--out <file.db>] [--database stargate_db] [--force]');
  process.exit(2);
}

const out = values.out ? fromCaller(values.out) : path.join(loadConfig().dataDir, DB_FILE_NAME);
if (fs.existsSync(out) && !values.force) {
  console.error(`${out} already exists. Pass --force to replace it (the current file is deleted).`);
  process.exit(1);
}

const dumpFile = fromCaller(values.dump);
const bytes = fs.readFileSync(dumpFile);
const sql = (dumpFile.endsWith('.gz') ? zlib.gunzipSync(bytes) : bytes).toString('utf8');

fs.mkdirSync(path.dirname(out), { recursive: true });
const temp = `${out}.importing`;
removeDatabase(temp);
const db = openDatabase(temp);
try {
  const report = importLegacy(db, sql, values.database ? { database: values.database } : {});
  db.pragma('wal_checkpoint(TRUNCATE)');
  db.close();
  removeDatabase(out);
  fs.renameSync(temp, out);
  console.log(formatReport(report));
  console.log(`\nWrote ${out}`);
} catch (error) {
  db.close();
  removeDatabase(temp);
  console.error(`Import failed, nothing written: ${error instanceof Error ? error.message : String(error)}`);
  process.exit(1);
}

function removeDatabase(file: string): void {
  for (const suffix of ['', '-wal', '-shm']) fs.rmSync(file + suffix, { force: true });
}
