// What the person wears, made and packed (`forms/src/person/worn/man.pack`, `woman.pack`: the light meshes; `man.dots`, `woman.dots`: the picture they wear), from rust/, in a turn:
//   node tools/garments.mjs [him|her] [<a folder for its quick pictures>]
// The making is the program `tailor`'s; this packs what it writes, the meshes as every figure's file is (`body.mjs`, `packed`), the picture by each dot's difference from the one before it.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import zlib from 'node:zlib';
import { packed } from './body.mjs';

/** The picture packed: how many dots a metre (a 32-bit float), then its four numbers a dot, each kind by itself, every one told from the one before it in its row (`worn/picture.rs` reads it). */
export function pictured(raw) {
  const dots = raw.subarray(4);
  const side = Math.sqrt(dots.length / 4);
  const out = Buffer.alloc(dots.length);
  for (let k = 0, o = 0; k < 4; k++) {
    for (let y = 0; y < side; y++) {
      for (let x = 0, was = 0; x < side; x++) {
        const v = dots[(y * side + x) * 4 + k];
        out[o++] = v - was;
        was = v;
      }
    }
  }
  return zlib.gzipSync(Buffer.concat([raw.subarray(0, 4), out]), { level: 9 });
}
function pack(who, room) {
  const raw = fs.readFileSync(path.join(room, `${who}.raw`));
  const long = raw.readUInt32LE(0);
  const head = JSON.parse(raw.toString('utf8', 4, 4 + long));
  const count = head.parts.reduce((n, p) => n + p[1], 0);
  let at = 4 + long;
  const tables = head.tables.map(([width, bytes, corners], k) => {
    const many = (corners ? count : head.corners * width);
    const numbers = Array.from({ length: many }, (_, i) => (bytes === 2 ? raw.readUInt16LE(at + 2 * i) : raw[at + i]));
    at += many * bytes;
    return { name: String(k), width, bytes, corners, numbers };
  });
  const to = `forms/src/person/worn/${who}`;
  const file = packed(tables, raw.subarray(4, 4 + long));
  fs.writeFileSync(`${to}.pack`, file);
  const picture = pictured(fs.readFileSync(path.join(room, `${who}.dots`)));
  fs.writeFileSync(`${to}.dots`, picture);
  console.log(`${to}: ${(file.length / 1024).toFixed(0)} KB and a picture of ${(picture.length / 1024).toFixed(0)} KB; ${head.corners} corners, ${head.parts.map(([n, c]) => `${n} ${c / 3}`).join(', ')} triangles`);
}

const [who, folder] = [process.argv.find((a) => a === 'him' || a === 'her'), process.argv.slice(2).find((a) => a !== 'him' && a !== 'her')];
const room = folder ?? fs.mkdtempSync(path.join(os.tmpdir(), 'garments-'));
try {
  for (const one of who ? [who] : ['him', 'her']) {
    execFileSync('cargo', ['run', '--profile', 'live', '-p', 'tailor', '--', room, one], { stdio: 'inherit' });
    pack(one === 'him' ? 'man' : 'woman', room);
  }
} finally {
  if (!folder) fs.rmSync(room, { recursive: true, force: true });
}
