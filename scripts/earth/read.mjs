// Readers for what scripts/earth/fetch.mjs brings, with Node alone: a classic netCDF file's variable; a GeoTIFF's first picture (strips or tiles, none,
// LZW or deflate packing, with or without the horizontal predictor; of 8 bits, or of 32-bit numbers with either predictor); a netCDF-4 (HDF5) file's variable; a zip's file.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { inflateSync } from 'node:zlib';

/** One variable of a classic (version 1 or 2) netCDF file: its shape and its numbers, as a typed list. */
export function netcdfVariable(path, wanted) {
  const b = readFileSync(path);
  if (b.toString('latin1', 0, 3) !== 'CDF') throw new Error(`${path}: not a classic netCDF file`);
  const wide = b[3] === 2;
  let at = 8;
  const u32 = () => ((at += 4), b.readUInt32BE(at - 4));
  const offset = () => (wide ? ((at += 8), Number(b.readBigUInt64BE(at - 8))) : u32());
  const name = () => {
    const n = u32();
    const s = b.toString('utf8', at, at + n);
    at += Math.ceil(n / 4) * 4;
    return s;
  };
  const size = { 1: 1, 2: 1, 3: 2, 4: 4, 5: 4, 6: 8 };
  const attributes = () => {
    const tag = u32();
    const n = u32();
    if (tag === 0 && n === 0) return;
    for (let k = 0; k < n; k++) {
      name();
      const type = u32();
      const many = u32();
      at += Math.ceil((many * size[type]) / 4) * 4;
    }
  };
  const dims = [];
  u32();
  const many = u32();
  for (let k = 0; k < many; k++) dims.push({ name: name(), length: u32() });
  attributes();
  u32();
  const count = u32();
  for (let k = 0; k < count; k++) {
    const vname = name();
    const ids = Array.from({ length: u32() }, () => u32());
    attributes();
    const type = u32();
    u32();
    const begin = offset();
    if (vname !== wanted) continue;
    const shape = ids.map((d) => dims[d].length);
    const n = shape.reduce((a, s) => a * s, 1);
    const read = { 3: (i) => b.readInt16BE(begin + 2 * i), 4: (i) => b.readInt32BE(begin + 4 * i), 5: (i) => b.readFloatBE(begin + 4 * i), 6: (i) => b.readDoubleBE(begin + 8 * i) }[type];
    if (!read) throw new Error(`${path}: ${wanted} of a type not read here (${type})`);
    return { shape, values: Float64Array.from({ length: n }, (_, i) => read(i)) };
  }
  throw new Error(`${path}: no ${wanted}`);
}

function lzw(input, expected) {
  const out = new Uint8Array(expected);
  let o = 0;
  let table = [];
  let width = 9;
  let bit = 0;
  const next = () => {
    let v = 0;
    for (let k = 0; k < width; k++) {
      const byte = input[(bit + k) >> 3] ?? 0;
      v = (v << 1) | ((byte >> (7 - ((bit + k) & 7))) & 1);
    }
    bit += width;
    return v;
  };
  const reset = () => {
    table = Array.from({ length: 258 }, (_, k) => (k < 256 ? [k] : []));
    width = 9;
  };
  reset();
  let old = null;
  while (bit + width <= input.length * 8 && o < expected) {
    const code = next();
    if (code === 257) break;
    if (code === 256) {
      reset();
      old = null;
      continue;
    }
    let entry;
    if (code < table.length) entry = table[code];
    else if (old !== null) entry = [...old, old[0]];
    else throw new Error('LZW: bad code');
    for (const v of entry) if (o < expected) out[o++] = v;
    if (old !== null) table.push([...old, entry[0]]);
    old = entry;
    if (table.length + 1 >= 1 << width && width < 12) width++;
  }
  return out;
}

/** A row of 32-bit numbers as it was before its packing's predictor: 3 (each number's four bytes apart, the greatest first, each the step from the one before), or none. */
function numbers(row, pw, predictor) {
  if (predictor !== 3) return (x) => row.readFloatLE(4 * x);
  for (let k = 1; k < 4 * pw; k++) row[k] = (row[k] + row[k - 1]) & 255;
  const four = Buffer.alloc(4);
  return (x) => {
    for (let k = 0; k < 4; k++) four[k] = row[k * pw + x];
    return four.readFloatBE(0);
  };
}

/** A GeoTIFF's first picture, one number a pixel: its width, height, the numbers, and its place (top left corner, degrees a pixel along and down). */
export function geotiff(path) {
  const b = readFileSync(path);
  const little = b.toString('latin1', 0, 2) === 'II';
  const u16 = (at) => (little ? b.readUInt16LE(at) : b.readUInt16BE(at));
  const u32 = (at) => (little ? b.readUInt32LE(at) : b.readUInt32BE(at));
  if (u16(2) !== 42) throw new Error(`${path}: not a classic TIFF`);
  const ifd = u32(4);
  const tags = {};
  for (let k = 0; k < u16(ifd); k++) {
    const e = ifd + 2 + 12 * k;
    const [tag, type, n] = [u16(e), u16(e + 2), u32(e + 4)];
    const one = { 1: 1, 2: 1, 3: 2, 4: 4, 11: 4, 12: 8, 16: 8 }[type] ?? 1;
    const at = n * one <= 4 ? e + 8 : u32(e + 8);
    const read = (i) =>
      ({ 1: () => b[at + i], 2: () => b[at + i], 3: () => u16(at + 2 * i), 4: () => u32(at + 4 * i), 12: () => (little ? b.readDoubleLE(at + 8 * i) : b.readDoubleBE(at + 8 * i)) })[type]?.();
    tags[tag] = Array.from({ length: n }, (_, i) => read(i));
  }
  const [wide, high] = [tags[256][0], tags[257][0]];
  const bits = tags[258]?.[0] ?? 8;
  const float = bits === 32 && tags[339]?.[0] === 3 && little;
  if (bits !== 8 && !float) throw new Error(`${path}: ${bits} bits a pixel, only 8 and little-endian floats read here`);
  const packing = tags[259]?.[0] ?? 1;
  const predictor = tags[317]?.[0] ?? 1;
  const tiled = tags[322] !== undefined;
  const [pw, ph] = tiled ? [tags[322][0], tags[323][0]] : [wide, tags[278]?.[0] ?? high];
  const offsets = tiled ? tags[324] : tags[273];
  const counts = tiled ? tags[325] : tags[279];
  const across = Math.ceil(wide / pw);
  const out = new (float ? Float32Array : Uint8Array)(wide * high);
  const size = pw * ph * (bits / 8);
  offsets.forEach((start, k) => {
    const raw = b.subarray(start, start + counts[k]);
    const piece = packing === 1 ? raw : packing === 5 ? lzw(raw, size) : packing === 8 || packing === 32946 ? inflateSync(raw) : null;
    if (!piece) throw new Error(`${path}: packing ${packing} not read here`);
    const [x0, y0] = tiled ? [(k % across) * pw, Math.floor(k / across) * ph] : [0, k * ph];
    if (float && predictor === 2) throw new Error(`${path}: predictor 2 of floats not read here`);
    for (let y = 0; y < ph && y0 + y < high; y++) {
      if (float) {
        const of = numbers(Buffer.from(piece.subarray(4 * y * pw, 4 * (y + 1) * pw)), pw, predictor);
        for (let x = 0; x < pw && x0 + x < wide; x++) out[(y0 + y) * wide + x0 + x] = of(x);
        continue;
      }
      let left = 0;
      for (let x = 0; x < pw; x++) {
        let v = piece[y * pw + x] ?? 0;
        if (predictor === 2) v = left = (left + v) & 255;
        if (x0 + x < wide) out[(y0 + y) * wide + x0 + x] = v;
      }
    }
  });
  const [tie, scale] = [tags[33922], tags[33550]];
  return { wide, high, values: out, west: tie?.[3], north: tie?.[4], step: scale?.[0], stepDown: scale?.[1] };
}

/** The names in a zip, and one of them taken out into a folder: by Windows' own tar (bsdtar reads zips), elsewhere by unzip. */
const windows = process.platform === 'win32';
const TAR = `${process.env.SystemRoot ?? 'C:\\Windows'}\\System32\\tar.exe`;
export const zipNames = (zip) =>
  (windows ? execFileSync(TAR, ['-tf', zip], { encoding: 'utf8' }) : execFileSync('unzip', ['-Z1', zip], { encoding: 'utf8' })).split(/\r?\n/).filter(Boolean);
export const unzip = (zip, name, folder) => (windows ? execFileSync(TAR, ['-xf', zip, '-C', folder, name]) : execFileSync('unzip', ['-o', '-q', zip, name, '-d', folder]));

/** A netCDF-4 (HDF5) file's variables, as its root group links them: superblock 2 or 3, object headers 2, compact links, chunks under a version 1
 * B-tree (layout 3), deflate, shuffle and Fletcher's sum. Enough for the files fetched here, not for every HDF5 file. */
export function hdf5(path) {
  const b = readFileSync(path);
  if (b.toString('latin1', 1, 4) !== 'HDF' || b[8] < 2) throw new Error(`${path}: not an HDF5 file of superblock 2 or more`);
  const [so, sl] = [b[9], b[10]];
  const uint = (at, n) => (n === 8 ? Number(b.readBigUInt64LE(at)) : n === 4 ? b.readUInt32LE(at) : n === 2 ? b.readUInt16LE(at) : b[at]);
  const root = uint(12 + 3 * so, so);
  /** An object header's messages: its type, where its data is, how long. */
  const messages = (at) => {
    if (b.toString('latin1', at, at + 4) !== 'OHDR') throw new Error(`${path}: no object header at ${at}`);
    const flags = b[at + 5];
    let p = at + 6 + (flags & 0x20 ? 16 : 0) + (flags & 0x10 ? 4 : 0);
    const size = uint(p, 1 << (flags & 3));
    p += 1 << (flags & 3);
    const blocks = [[p, p + size]];
    const out = [];
    for (let k = 0; k < blocks.length; k++) {
      let [q, end] = blocks[k];
      while (q + 4 <= end) {
        const [type, length] = [b[q], b.readUInt16LE(q + 1)];
        q += 4 + (flags & 0x04 ? 2 : 0);
        if (type === 0x10) {
          const [c, n] = [uint(q, so), uint(q + so, sl)];
          blocks.push([c + 4, c + n - 4]);
        } else if (type !== 0) out.push({ type, at: q, length });
        q += length;
      }
    }
    return out;
  };
  const links = new Map();
  for (const m of messages(root).filter((m) => m.type === 6)) {
    const flags = b[m.at + 1];
    let p = m.at + 2 + (flags & 0x08 ? 1 : 0) + (flags & 0x04 ? 8 : 0) + (flags & 0x10 ? 1 : 0);
    const n = uint(p, 1 << (flags & 3));
    p += 1 << (flags & 3);
    links.set(b.toString('utf8', p, p + n), uint(p + n, so));
  }
  /** A dataset's shape and its numbers. */
  const read = (name) => {
    const at = links.get(name);
    if (at === undefined) throw new Error(`${path}: no ${name} (${[...links.keys()].join(', ')})`);
    const all = messages(at);
    const one = (type) => all.find((m) => m.type === type);
    const space = one(1);
    const rank = b[space.at + 1];
    const shape = Array.from({ length: rank }, (_, k) => uint(space.at + (b[space.at] === 1 ? 8 : 4) + k * sl, sl));
    const kind = one(3);
    const [cls, little, size] = [b[kind.at] & 15, (b[kind.at + 1] & 1) === 0, b.readUInt32LE(kind.at + 4)];
    const signed = (b[kind.at + 1] & 8) !== 0;
    const value = (buf, i) =>
      cls === 1
        ? size === 4
          ? little ? buf.readFloatLE(i * 4) : buf.readFloatBE(i * 4)
          : little ? buf.readDoubleLE(i * 8) : buf.readDoubleBE(i * 8)
        : size === 2
          ? signed ? buf.readInt16LE(i * 2) : buf.readUInt16LE(i * 2)
          : size === 4 ? (signed ? buf.readInt32LE(i * 4) : buf.readUInt32LE(i * 4)) : buf[i];
    const filters = [];
    const pipe = one(11);
    if (pipe) {
      const version = b[pipe.at];
      let p = pipe.at + (version === 1 ? 8 : 2);
      for (let k = 0; k < b[pipe.at + 1]; k++) {
        const id = b.readUInt16LE(p);
        const named = version === 1 || id >= 256 ? b.readUInt16LE(p + 2) : 0;
        p += version === 1 || id >= 256 ? 4 : 2;
        const values = b.readUInt16LE(p + 2);
        p += 4 + (version === 1 ? Math.ceil(named / 8) * 8 : named) + 4 * values + (version === 1 && values % 2 ? 4 : 0);
        filters.push(id);
      }
    }
    const layout = one(8);
    if (b[layout.at] !== 3) throw new Error(`${path}: ${name}'s layout of version ${b[layout.at]} not read here`);
    const n = shape.reduce((a, s) => a * s, 1);
    const values = new Float64Array(n);
    const unpack = (raw) => {
      let data = raw;
      for (const id of [...filters].reverse()) {
        if (id === 3) data = data.subarray(0, data.length - 4);
        else if (id === 1) data = inflateSync(data);
        else if (id === 2) {
          const out = Buffer.alloc(data.length);
          const count = data.length / size;
          for (let i = 0; i < count; i++) for (let j = 0; j < size; j++) out[i * size + j] = data[j * count + i];
          data = out;
        } else throw new Error(`${path}: filter ${id} not read here`);
      }
      return data;
    };
    if (b[layout.at + 1] === 1) {
      const [start, length] = [uint(layout.at + 2, so), uint(layout.at + 2 + so, sl)];
      const data = b.subarray(start, start + length);
      for (let i = 0; i < n; i++) values[i] = value(data, i);
      return { shape, values };
    }
    if (b[layout.at + 1] !== 2) throw new Error(`${path}: ${name}'s layout class ${b[layout.at + 1]} not read here`);
    const dims = b[layout.at + 2];
    const tree = uint(layout.at + 3, so);
    const chunk = Array.from({ length: dims - 1 }, (_, k) => b.readUInt32LE(layout.at + 3 + so + 4 * k));
    const walk = (node) => {
      if (b.toString('latin1', node, node + 4) !== 'TREE') throw new Error(`${path}: no B-tree node at ${node}`);
      const [level, used] = [b[node + 5], b.readUInt16LE(node + 6)];
      const key = 8 + 8 * dims;
      let p = node + 8 + 2 * so;
      for (let e = 0; e < used; e++) {
        const [bytes, start] = [b.readUInt32LE(p), Array.from({ length: dims - 1 }, (_, k) => Number(b.readBigUInt64LE(p + 8 + 8 * k)))];
        const child = uint(p + key, so);
        p += key + so;
        if (level > 0) {
          walk(child);
          continue;
        }
        const data = unpack(b.subarray(child, child + bytes));
        const inChunk = chunk.reduce((a, s) => a * s, 1);
        for (let i = 0; i < inChunk; i++) {
          let rest = i;
          let flat = 0;
          let inside = true;
          for (let k = dims - 2; k >= 0; k--) {
            const at = start[k] + (rest % chunk[k]);
            rest = Math.floor(rest / chunk[k]);
            if (at >= shape[k]) inside = false;
            flat += at * shape.slice(k + 1).reduce((a, s) => a * s, 1);
          }
          if (inside) values[flat] = value(data, i);
        }
      }
    };
    walk(tree);
    return { shape, values };
  };
  return { names: [...links.keys()], read };
}
