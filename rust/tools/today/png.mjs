// A picture written by `desk --shot=`, as a PNG: node tools/today/png.mjs out/a.rgba 1600 900
import { readFileSync, writeFileSync } from 'node:fs';
import { png } from './compare.mjs';

const [file, w, h] = [process.argv[2], Number(process.argv[3]), Number(process.argv[4])];
const raw = readFileSync(file);
const rgb = Buffer.alloc(3 * w * h);
for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) raw.copy(rgb, 3 * (y * w + x), 4 * ((h - 1 - y) * w + x), 4 * ((h - 1 - y) * w + x) + 3);
writeFileSync(file.replace(/\.\w+$/, '.png'), png(w, h, rgb));
