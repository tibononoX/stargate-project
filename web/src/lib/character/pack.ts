// The characters' files as they are sent (docs/CHARACTER_PLAN.md, "Light files"): gzipped, their tables of numbers first laid
// out so that they shrink far more: each number as what it adds to the one a row above (or, for what moves, to where the two
// above lead), a column at a time, low bytes and high bytes apart; a mesh's triangles as how far back each of their corners
// is from the newest. Undone exactly, in the reader's worker (reader.ts); a file that isn't packed (any other .glb) is left
// as it is. Pure.

/** A table in a file: `rows` of `width` numbers of `bytes` bytes. `corners`: a mesh's, its triangles' corners in the order they are first met; `moves`: what moves from row to row. */
export type Table = { at: number; rows: number; width: number; bytes: 1 | 2; corners?: boolean; moves?: boolean };

const MAGIC = 0x4b434150;
const zigzag = (v: number) => ((v << 1) ^ (v >> 31)) & 0xffff;
const unzigzag = (v: number) => (v >>> 1) ^ -(v & 1);

/** Every column of the tables, in the order they are laid out: where its first number is, how far each is from the last, how many. */
function columns(tables: readonly Table[], visit: (t: Table, at: number, step: number, count: number) => void) {
  for (const t of tables) {
    if (t.corners) visit(t, t.at, 2, t.rows * t.width);
    else for (let c = 0; c < t.width; c++) visit(t, t.at + c * t.bytes, t.width * t.bytes, t.rows);
  }
}
/** What a number is guessed to be from those above it. */
const guess = (t: Table, i: number, above: number, over: number) => (!i ? 0 : t.moves && i > 1 ? 2 * above - over : above);
/** What lies between the tables, as it is: from, to. */
function between(tables: readonly Table[], size: number): [number, number][] {
  const out: [number, number][] = [];
  let at = 0;
  for (const t of tables) {
    out.push([at, t.at]);
    at = t.at + t.rows * t.width * t.bytes;
  }
  return [...out, [at, size]];
}

/** A file laid out to be gzipped (scripts/pack.ts), its tables in the order they come. */
export function laidOut(file: Uint8Array, tables: readonly Table[]): Uint8Array {
  const from = new DataView(file.buffer, file.byteOffset, file.byteLength);
  const head = new TextEncoder().encode(JSON.stringify({ size: file.length, tables }));
  const out = new Uint8Array(8 + head.length + file.length);
  const v = new DataView(out.buffer);
  v.setUint32(0, MAGIC, true);
  v.setUint32(4, head.length, true);
  out.set(head, 8);
  let o = 8 + head.length;
  for (const [a, b] of between(tables, file.length)) {
    out.set(file.subarray(a, b), o);
    o += b - a;
  }
  columns(tables, (t, at, step, count) => {
    let [above, over, newest] = [0, 0, 0];
    for (let i = 0; i < count; i++, at += step) {
      const n = t.bytes === 1 ? file[at]! : from.getUint16(at, true);
      let code: number;
      if (t.corners) {
        if (n > newest) throw new Error('Corners not in the order they are met');
        code = newest - n;
        if (!code) newest++;
      } else code = t.bytes === 1 ? n - guess(t, i, above, over) : zigzag(((n - guess(t, i, above, over)) << 16) >> 16);
      [above, over] = [n, above];
      out[o + i] = code & 255;
      if (t.bytes === 2) out[o + count + i] = code >> 8;
    }
    o += count * t.bytes;
  });
  return out;
}

/** `laidOut` undone. */
export function putBack(packed: Uint8Array): ArrayBuffer {
  const v = new DataView(packed.buffer, packed.byteOffset, packed.byteLength);
  const long = v.getUint32(4, true);
  const { size, tables } = JSON.parse(new TextDecoder().decode(packed.subarray(8, 8 + long))) as { size: number; tables: Table[] };
  const out = new Uint8Array(size);
  const to = new DataView(out.buffer);
  let o = 8 + long;
  for (const [a, b] of between(tables, size)) {
    out.set(packed.subarray(o, o + b - a), a);
    o += b - a;
  }
  columns(tables, (t, at, step, count) => {
    let [above, over, newest] = [0, 0, 0];
    for (let i = 0; i < count; i++, at += step) {
      const code = packed[o + i]! | (t.bytes === 2 ? packed[o + count + i]! << 8 : 0);
      let n: number;
      if (t.corners) {
        n = newest - code;
        if (!code) newest++;
      } else n = guess(t, i, above, over) + (t.bytes === 1 ? code : unzigzag(code));
      if (t.bytes === 1) out[at] = n &= 255;
      else to.setUint16(at, (n &= 0xffff), true);
      over = above;
      above = n;
    }
    o += count * t.bytes;
  });
  return out.buffer;
}

/** A file as it was made, whether it came packed or not. */
export async function unpacked(file: ArrayBuffer): Promise<ArrayBuffer> {
  const b = new Uint8Array(file);
  if (b[0] !== 0x1f || b[1] !== 0x8b) return file;
  const out = await new Response(new Blob([file]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
  return out.byteLength > 8 && new DataView(out).getUint32(0, true) === MAGIC ? putBack(new Uint8Array(out)) : out;
}
