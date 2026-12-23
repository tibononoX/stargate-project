// Answers written as they are: text a line each, whose numbers read back to the same bits; long lists of numbers in files of their own, as the machine
// holds them.
import { appendFileSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

type Typed = Float32Array | Float64Array | Int32Array | Uint32Array | Uint8Array | Int8Array | Uint16Array | Int16Array;
const KINDS = { Float32Array: 'f32', Float64Array: 'f64', Int32Array: 'i32', Uint32Array: 'u32', Uint8Array: 'u8', Int8Array: 'i8', Uint16Array: 'u16', Int16Array: 'i16' } as const;
const kindOf = (v: object) => KINDS[v.constructor.name as keyof typeof KINDS];

/** What is in a value that text holds: no function, no list of the machine's, numbers text has no word for by their names, a map by its pairs. */
function plain(v: unknown, deep = 0): unknown {
  if (typeof v === 'number') return Number.isFinite(v) ? (Object.is(v, -0) ? '-0' : v) : String(v);
  if (typeof v === 'bigint') return String(v);
  if (typeof v !== 'object' || v === null) return typeof v === 'function' ? undefined : v;
  if (deep > 12) throw new Error('a value goes round');
  if (ArrayBuffer.isView(v)) return Array.from(v as Typed, (x) => plain(x));
  if (v instanceof Map) return [...v].map((p) => plain(p, deep + 1));
  if (v instanceof Set) return [...v].map((p) => plain(p, deep + 1));
  if (Array.isArray(v)) return Array.from(v, (x) => plain(x, deep + 1) ?? null);
  return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, plain(x, deep + 1)]));
}

export class Out {
  constructor(readonly folder: string) {
    mkdirSync(folder, { recursive: true });
  }
  /** A file begun anew, then added to, a line an answer. */
  lines(name: string): (value: unknown) => void {
    const file = join(this.folder, `${name}.jsonl`);
    mkdirSync(dirname(file), { recursive: true });
    rmSync(file, { force: true });
    return (value) => appendFileSync(file, `${JSON.stringify(plain(value))}\n`);
  }
  raw(name: string, v: Typed): void {
    const file = join(this.folder, `${name}.${kindOf(v)}`);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, new Uint8Array(v.buffer, v.byteOffset, v.byteLength));
  }
  /** A value parted: every long list of the machine's numbers in it to a file named by its way there, the rest to `<name>.json`. */
  parted(name: string, value: unknown): void {
    const rest = (v: unknown, way: string, deep: number): unknown => {
      if (typeof v !== 'object' || v === null || v instanceof Map || v instanceof Set) return plain(v);
      if (ArrayBuffer.isView(v) && kindOf(v) && (v as Typed).length > 16) {
        this.raw(`${name}/${way}`, v as Typed);
        return `${way}.${kindOf(v)}`;
      }
      if (ArrayBuffer.isView(v) || deep > 6) return plain(v);
      if (Array.isArray(v)) return v.map((x, k) => rest(x, `${way}.${k}`, deep + 1) ?? null);
      return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, rest(x, way ? `${way}.${k}` : k, deep + 1)]));
    };
    const kept = rest(value, '', 0);
    mkdirSync(this.folder, { recursive: true });
    writeFileSync(join(this.folder, `${name}.json`), `${JSON.stringify(kept, null, 1)}\n`);
  }
}
