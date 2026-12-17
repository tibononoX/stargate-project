// The numbers and pictures of a view written out (writeOut.mjs), as the Rust program gives them to the card: <view>/card/ and its `view.txt`.
//   node tools/today/cards.mjs [worlds/1km ...: all there are]
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { items } from './items.mjs';

const root = resolve(import.meta.dirname, '../..');
const views = process.argv.length > 2 ? process.argv.slice(2).map((a) => resolve(a)) : readdirSync(join(root, 'worlds')).map((d) => join(root, 'worlds', d));
const LISTS = new Set(['u_slopes', 'u_atlas', 'u_where']);
const FORMATS = { 0x8814: 'rgba32float', 0x881a: 'rgba16float', 0x8058: 'rgba8unorm', 0x8c43: 'rgba8unorm-srgb', 0x822e: 'r32float' };
const PICTURES = ['u_map', 'u_water', 'u_climate', 'u_tiles', 'u_where', 'u_slopes', 'u_atlas', 'u_skyView', 'u_through', 'u_manyTimes', 'u_skyLight', 'u_landMap', 'u_gateWaves', 'u_farAirs', 'u_aurora', 'u_planetAirs', 'u_planetGrounds', 'u_planetNear', 'u_starCells', 'u_sunMap', 'u_sunMap2', 'u_sunMap3', 'u_ground'];

/** The frame's block, as its shaders tell it: each number's place. */
export function places() {
  const text = items(readFileSync(join(root, 'world/rules/made/blocks.wgsl'), 'utf8')).get('Frame').text;
  let at = 0;
  const out = [];
  for (const [, name, type] of text.matchAll(/^\s*(\w+): ([^\n]+?),?$/gm)) {
    const [, each, n] = /^array<(\w+), (\d+)>$/.exec(type) ?? [null, type, 1];
    const list = type.startsWith('array');
    const matrix = /^mat(\d)/.exec(each);
    const wide = matrix ? 4 * Number(matrix[1]) : { f32: 1, i32: 1, u32: 1 }[each] ?? Number(each[3]);
    const align = list || matrix || wide > 2 ? 16 : 4 * wide;
    at = Math.ceil(at / align) * align;
    out.push({ name, at, n: Number(n), columns: matrix ? Number(matrix[1]) : 1, rows: matrix ? Number(matrix[1]) : wide, whole: /i32|u32|vec\di|vec\du/.test(each) });
    at += list || matrix ? (matrix ? 16 * Number(matrix[1]) : 16) * Number(n) : 4 * wide;
  }
  return { all: out, bytes: Math.ceil(at / 16) * 16 };
}
const FRAME = places();

if (process.argv[1] === import.meta.filename) for (const dir of views) if (existsSync(join(dir, 'frame.json'))) written(dir);

function written(dir) {
  const frame = JSON.parse(readFileSync(join(dir, 'frame.json'), 'utf8'));
  const card = join(dir, 'card');
  mkdirSync(card, { recursive: true });
  const put = (name, data) => void writeFileSync(join(card, name), data);
  // (Ours, where the ground's textures end: a little past their reach, from high enough.)
  for (const { uniforms: u } of frame.draws) if (u.u_nearGround) u.u_nearTo = { size: 1, v: [1.25 * u.u_nearGround.v[1]] };
  const of = (name) => frame.draws.map((d) => d.uniforms[name]).find((u) => u)?.v;
  const airless = frame.draws.some((d) => d.kind === 'colour') && !readFileSync(join(dir, `program${frame.draws.find((d) => d.kind === 'colour').program}.frag`), 'utf8').includes('airLight(u_frame[1]');
  const lines = [`size ${frame.size.join(' ')}`, `kind ${airless ? 'airless' : 'living'}`];
  const block = new DataView(new ArrayBuffer(FRAME.bytes));
  for (const p of FRAME.all) {
    const v = of(p.name);
    // (What its programs do not read was not given: 0.)
    if (!v) continue;
    const each = v.length / Math.max(1, frame.draws.map((d) => d.uniforms[p.name]).find((u) => u).size) / p.columns;
    for (let i = 0; i < Math.min(p.n, v.length / each / p.columns) * p.columns; i++)
      for (let r = 0; r < each; r++) block[p.whole ? 'setInt32' : 'setFloat32'](p.at + 16 * i + 4 * r, v[i * each + r], true);
  }
  put('frame.bin', Buffer.from(block.buffer));
  const lattices = Buffer.alloc(23 * 32 + 16);
  for (let i = 0; i < 23; i++)
    for (let k = 0; k < 3; k++) {
      lattices.writeInt32LE(of('u_cell')[3 * i + k], 16 * i + 4 * k);
      lattices.writeFloatLE(of('u_in')[3 * i + k], 23 * 16 + 16 * i + 4 * k);
    }
  put('Lattices.bin', lattices);
  for (const name of ['World_', 'Gate_', 'Torch_', 'Mounds_']) {
    const b = frame.draws.map((d) => d.blocks[name]).find((b) => b);
    // (A world's trees, after the rest of its numbers: not in what its land's programs were given; nor what was added since: 0 there, `as_far`.)
    if (b) put(`${name}.bin`, name === 'World_' ? readFileSync(join(dir, b.file)).subarray(0, 208) : readFileSync(join(dir, b.file)));
  }
  for (const n of PICTURES) lines.push(picture(dir, frame, n, put));
  lines.push(...pieces(dir, frame, put));
  put('view.txt', `${lines.join('\n')}\n`);
  console.log(`${dir}: ${lines[1]}`);
}

/** Four numbers a point, 32 pieces a row, as a picture has them: each piece's own rows together. */
function pieceByPiece(raw, side) {
  const [each, row] = [16 * side, 32 * 16 * side];
  const out = Buffer.alloc(raw.length);
  const pieces = raw.length / (each * side);
  for (let p = 0, at = 0; p < pieces; p++) for (let y = 0; y < side; y++, at += each) raw.copy(out, at, (Math.floor(p / 32) * side + y) * row + (p % 32) * each, (Math.floor(p / 32) * side + y) * row + (p % 32) * each + each);
  return out;
}

function picture(dir, frame, n, put) {
  const given = frame.draws.map((d) => d.textures[n]).find((t) => t);
  const t = given && frame.textures[given.tex];
  if (!t?.files.length) return `none ${n}`;
  const read = (f) => readFileSync(join(dir, f));
  if (LISTS.has(n)) {
    const raw = read(t.files[0]);
    // (A byte each, kept as 32 bits when it was read back.)
    // (Piece after piece, each its own rows together: bound.wgsl `pieceAt_`.)
    const side = { u_atlas: 35, u_slopes: 65 }[n];
    if (side) {
      put(`${n}.bin`, pieceByPiece(raw, side));
      return `list ${n}`;
    }
    put(`${n}.bin`, n === 'u_where' ? Buffer.from(Uint8Array.from(new Uint32Array(raw.buffer, raw.byteOffset, raw.byteLength / 4))) : raw);
    return `list ${n}`;
  }
  const format = t.depth ? 'depth' : FORMATS[t.format];
  if (!format) throw new Error(`${dir}: ${n}: format 0x${t.format.toString(16)}`);
  t.files.forEach((f, level) => {
    const raw = read(f);
    put(`${n}.${level}.bin`, format === 'rgba16float' ? Buffer.from(Float16Array.from(new Float32Array(raw.buffer, raw.byteOffset, raw.byteLength / 4)).buffer) : raw);
  });
  return `picture ${n} ${format} ${t.w} ${t.h} ${t.d} ${t.files.length}`;
}

/** The land's pieces: one list, drawn in one or two parts of the depth. */
function pieces(dir, frame, put) {
  const packs = frame.draws.filter((d) => d.kind === 'pack');
  const nears = frame.draws.filter((d) => d.kind === 'land' && 'u_ground' in d.textures);
  const file = (d, a) => readFileSync(join(dir, d.attributes.find((x) => x.name === a).file));
  put('index.bin', readFileSync(join(dir, packs[0].index)));
  put('grid.bin', file(packs[0], 'a_grid'));
  const lists = new Set(packs.map((d) => createHash('sha1').update(file(d, 'a_middle')).digest('hex')));
  if (lists.size > 1) throw new Error(`${dir}: its pieces are not one list`);
  put('pieces.bin', file(packs[0], 'a_middle'));
  return [...new Set(packs.map((d) => d.state.range.join(' ')))].map((range) => {
    const mine = (d) => d.state.range.join(' ') === range;
    const all = packs.filter(mine);
    return `half ${range} ${nears.find(mine)?.call.args[4] ?? 0} ${all.reduce((n, d) => n + d.call.args[4], 0)} ${all[0].uniforms.u_see.v.join(' ')}`;
  });
}
