// npm run seed:dev -w @stargate/server [-- --db <file.db>]
//
// Gives an empty development database the three built-in planets (Earth, Abydos, Tollan), so signup
// works without importing the old data, then the canon worlds (db/lore.ts, as the server adds them at startup).
// Adds no built-in planets if the database already has planets.
import path from 'node:path';
import { parseArgs } from 'node:util';
import { fromCaller } from './paths.js';
import { loadConfig } from '../config.js';
import { seedBuiltinPlanets } from '../db/builtins.js';
import { DB_FILE_NAME, openDatabase } from '../db/database.js';
import { ensureLorePlanets } from '../db/lore.js';
import { createRepositories } from '../db/repositories.js';

const { values } = parseArgs({ options: { db: { type: 'string' } } });
const file = values.db ? fromCaller(values.db) : path.join(loadConfig().dataDir, DB_FILE_NAME);
const db = openDatabase(file);
const repos = createRepositories(db);
const added = seedBuiltinPlanets(repos);
const lore = ensureLorePlanets(repos);
db.close();
console.log(added > 0 ? `Added ${added} built-in planets to ${file}` : `${file} already has planets: no built-in ones added`);
console.log(`Canon worlds: ${lore.added.length} added, ${lore.reseeded.length} given their canon seed`);
