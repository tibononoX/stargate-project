// Where uniforms lie in one block, and the game's own blocks, in WGSL.
import { MAT, scalarOf, sizeOf, vecOf, wgslType } from './kinds.mjs';

// --- The blocks, and what reads the textures -----------------------------------------------------------------------------------------------------------------

/** Where each uniform lies in one block for them all, as WGSL lays it out (small numbers of a list four by four): its struct, and the list for the program. */
export function laidOut(name, uniforms) {
  let at = 0;
  const rows = [];
  const fields = [];
  for (const u of uniforms) {
    const size = u.n !== null ? 16 : u.type in MAT ? 16 : { 1: 4, 2: 8, 3: 16, 4: 16 }[sizeOf(u.type)];
    at = Math.ceil(at / size) * size;
    const columns = u.type in MAT ? MAT[u.type] : 1;
    const bytes = u.n !== null ? 16 * columns * u.n : u.type in MAT ? 16 * columns : 4 * sizeOf(u.type);
    rows.push({ name: u.name, type: u.type, n: u.n ?? 1, at });
    const each = u.n !== null && !(u.type in MAT) && sizeOf(u.type) < 3 ? vecOf(scalarOf(u.type), 4) : u.type;
    fields.push(`  ${u.name}: ${u.n === null ? wgslType(u.type) : `array<${wgslType(each)}, ${u.n}>`},`);
    at += bytes;
  }
  return { text: `struct ${name} {\n${fields.join('\n')}\n}`, rows, bytes: Math.ceil(at / 16) * 16 };
}

/** A block of the game's own (std140) as WGSL has it: the same places, as our blocks have no list but of fours. */
export const blockText = (b) => `struct ${b.name} {\n${b.fields.map((g) => `  ${g.name}: ${g.n === null ? wgslType(g.type) : `array<${wgslType(g.type)}, ${g.n.text}>`},`).join('\n')}\n}`;

