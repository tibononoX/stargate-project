// Writes the game's own copy of the lore (docs/lore/in-the-game.json) from the docs, by the site's own reader: no word of it is written by hand.
//   npx tsx scripts/loreInGame.mjs                     this folder's docs
//   npx tsx scripts/loreInGame.mjs --docs=<folder>     another's, as scripts/mergeDocs.mjs does with each merge that changes the lore
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { gameLore } from '../lore/game.js';
import { loreOf } from '../server/src/lore.ts';

const docs = path.resolve(process.argv.find((a) => a.startsWith('--docs='))?.slice(7) ?? fileURLToPath(new URL('../docs', import.meta.url)));
const lore = loreOf(docs);
writeFileSync(path.join(docs, 'lore', 'in-the-game.json'), gameLore(lore));
console.log(`The game's copy of the lore is made: ${lore.entries.length} entries, ${lore.volumes.length} volumes, ${lore.times.flatMap((t) => t.rows).length} events.`);
