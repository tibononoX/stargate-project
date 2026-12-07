// Writes the game's own characters (src/tuner/people) as packed glTF files (lib/character/pack.ts), from web/: npx tsx scripts/people.ts [man|woman]
import { mkdirSync } from 'node:fs';
import { LOOKS, sculpt } from '../src/tuner/people/person.ts';
import { writeGlb } from '../src/tuner/people/write.ts';
import { writePacked } from './pack.ts';

const which = process.argv[2];
mkdirSync('src/assets/characters', { recursive: true });
for (const look of Object.values(LOOKS)) {
  if (which && which !== look.name) continue;
  const t = performance.now();
  const { parts, joints, extra } = sculpt(look);
  const { file, tables } = writeGlb(look.name, joints, extra, parts, { name: look.name });
  const sent = writePacked(`src/assets/characters/${look.name}.pack`, file, tables);
  const sum = new Map<string, number>();
  for (const p of parts) sum.set(p.name, (sum.get(p.name) ?? 0) + p.triangles.length / 3);
  console.log(look.name, `${parts.reduce((n, p) => n + p.vertices.length, 0)} corners, ${parts.reduce((n, p) => n + p.triangles.length / 3, 0)} triangles, ${Math.round(sent / 1024)} KB (${Math.round(file.length / 1024)} unpacked), ${Math.round(performance.now() - t)} ms`, Object.fromEntries(sum));
}
