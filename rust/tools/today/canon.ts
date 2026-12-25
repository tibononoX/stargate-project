// The address book's worlds as today's game has them (docs/webgl-features/03-dialling.md: the canon worlds of the series, with the world one is on): those
// the server's own code puts in a new database (db/builtins.ts, then db/lore.ts), Earth first, each its seed, its address, its point of origin, whether its
// gate is gone and why, what the game says of it. What `rules/src/canon.rs` holds, the same for every player. Made again, if today's changes, by:
//   npx tsx --conditions=development rust/tools/today/canon.ts
import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { LORE_GONE, loreAbout } from '@stargate/shared';
import { seedBuiltinPlanets } from '../../../server/src/db/builtins.ts';
import { openDatabase } from '../../../server/src/db/database.ts';
import { ensureLorePlanets } from '../../../server/src/db/lore.ts';
import { createRepositories } from '../../../server/src/db/repositories.ts';
import { oursOf } from './ours.ts';

const db = openDatabase(':memory:');
const repos = createRepositories(db);
seedBuiltinPlanets(repos);
ensureLorePlanets(repos);
// (Today's `isCanon`: a canon world, or Earth.)
const canon = repos.planets.list().filter((p) => (p.lore !== null || p.id === 1) && !p.hidden).sort((a, b) => a.id - b.id);
db.close();
const text = (s: string | null) => (s === null ? 'None' : `Some(${JSON.stringify(s)})`);
const rows = canon.map((p) => {
  const gone = p.lore !== null && p.lore in LORE_GONE ? LORE_GONE[p.lore]! : p.gone ? 'it leads nowhere now.' : null;
  return `    Canon { name: ${JSON.stringify(p.name)}, seed: ${oursOf(p.lore)?.seed ?? p.seed}, address: ${JSON.stringify(p.gateAddress)}, poo: ${p.pooGlyphId}, gone: ${text(gone)}, about: ${text(oursOf(p.lore)?.about ?? loreAbout(p.lore))} },`;
});
const out = `//! The address book's worlds as today's game has them: the canon worlds of the series and Earth, as the server's own code gives a new database them
//! (\`server/src/db/builtins.ts\`, \`lore.ts\`), each with its seed, its address and point of origin (its own, 41, but where the show tells), whether its gate
//! is gone and why, and what the game says of it. Made by \`rust/tools/today/canon.ts\` (what this game has
//! otherwise: \`ours.ts\` beside it): not to be changed by hand.
#![allow(clippy::too_many_lines)]

use crate::glyphs::GlyphId;

/// A world of the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Canon {
    pub name: &'static str,
    pub seed: u32,
    pub address: &'static str,
    pub poo: GlyphId,
    /// Its gate is gone, and why: dialling it fails.
    pub gone: Option<&'static str>,
    /// What the game says of it.
    pub about: Option<&'static str>,
}

/// Earth first, then the others as the server makes them.
pub const CANON: [Canon; ${rows.length}] = [
${rows.join('\n')}
];

/// The world of a seed, if it is one of them.
pub fn canon_of(seed: u32) -> Option<&'static Canon> {
    CANON.iter().find(|c| c.seed == seed)
}
`;
writeFileSync(resolve(import.meta.dirname, '../../rules/src/canon.rs'), out);
console.log(`${rows.length} worlds`);
