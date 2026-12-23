// Earth's land as today's star map draws it (web/src/lib/earthMap.ts): its coasts by hand, its deserts, its ice, its Caspian, as the outlines that file
// holds, put into draw/src/map/outlines.rs for draw/src/map/earth.rs to fill as today's `earthPicture` does; with the sum of today's own picture (720 by
// 360, FNV-1a of its bytes), which ours must have. Made again, if today's changes, by:
//   npx tsx --conditions=development rust/tools/today/earth.ts
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { earthPicture } from '../../../web/src/lib/earthMap.ts';

const root = resolve(import.meta.dirname, '../..');
const text = readFileSync(resolve(root, '../web/src/lib/earthMap.ts'), 'utf8');
const list = (name: string) => {
  const body = text.match(new RegExp(`const ${name} = \\[([\\s\\S]*?)\\n\\];`))?.[1];
  if (body === undefined) throw new Error(`no ${name}`);
  return [...body.matchAll(/^\s*'([^']*)',?$/gm)].map((m) => m[1]!);
};
const caspian = text.match(/const CASPIAN = '([^']*)';/)?.[1];
if (caspian === undefined) throw new Error('no CASPIAN');
let sum = 0xcbf29ce484222325n;
for (const b of earthPicture(720, 360)) sum = ((sum ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
const rust = (name: string, about: string, l: string[]) => `/// ${about}\npub const ${name}: &[&str] = &[\n${l.map((s) => `    "${s}",`).join('\n')}\n];\n`;
writeFileSync(
  resolve(root, 'draw/src/map/outlines.rs'),
  `//! Earth's outlines as today's star map has them (web/src/lib/earthMap.ts), each a list of places "degrees east,degrees north": made by
//! rust/tools/today/earth.ts, not to be changed by hand.

${rust('LAND', 'Its land: the Americas, Greenland, the old world, the islands worth a pixel.', list('LAND'))}
${rust('DRY', 'Its deserts.', list('DRY'))}
${rust('ICE', 'Its ice.', list('ICE'))}
/// The Caspian: a sea within the land.
pub const CASPIAN: &str = "${caspian}";
/// The sum of today's own picture of it, 720 by 360 (FNV-1a of its bytes).
#[cfg(test)]
pub const TODAY_S_SUM: u64 = 0x${sum.toString(16).padStart(16, '0')};
`,
);
console.log(`Earth's outlines written: ${list('LAND').length} of land, ${list('DRY').length} dry, ${list('ICE').length} of ice`);
