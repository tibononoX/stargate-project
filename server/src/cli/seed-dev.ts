// npm run seed:dev -w @stargate/server [-- --db <file.db>]
//
// Gives an empty development database the three built-in planets (Earth, Abydos, Tollan), so signup
// works without importing the old data. Does nothing if the database already has planets.
import path from 'node:path';
import { parseArgs } from 'node:util';
import { fromCaller } from './paths.js';
import { loadConfig } from '../config.js';
import { seedBuiltinPlanets } from '../db/builtins.js';
import { DB_FILE_NAME, openDatabase } from '../db/database.js';
import { createRepositories } from '../db/repositories.js';

const { values } = parseArgs({ options: { db: { type: 'string' } } });
const file = values.db ? fromCaller(values.db) : path.join(loadConfig().dataDir, DB_FILE_NAME);
const db = openDatabase(file);
const added = seedBuiltinPlanets(createRepositories(db));
db.close();
console.log(added > 0 ? `Added ${added} built-in planets to ${file}` : `${file} already has planets: nothing added`);
