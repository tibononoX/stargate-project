// Writes a characters' file as it is sent (lib/character/pack.ts): for scripts/people.ts and scripts/motion.ts.
import { writeFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { laidOut, putBack, type Table } from '../src/lib/character/pack.ts';

export function writePacked(path: string, file: Uint8Array, tables: readonly Table[]): number {
  const laid = laidOut(file, tables);
  if (!Buffer.from(putBack(laid)).equals(file)) throw new Error(`${path}: packed wrong`);
  const out = gzipSync(laid, { level: 9, memLevel: 9 });
  writeFileSync(path, out);
  return out.length;
}
