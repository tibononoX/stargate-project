// How much of a window of ground is steep, from what rust/world/examples/heights/main.rs `ground` wrote of it (docs/rust-plan/25-erosion/03-the-steps.md, ER0, e).
//   node scripts/mountains/steep.mjs <folder> <name>...
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const [folder, ...names] = process.argv.slice(2);
for (const name of names) {
  const told = readFileSync(join(folder, `ground_${name}.txt`), 'utf8').trim();
  const [n, step] = [Number(/ n=(\d+)/.exec(told)[1]), Number(/ step_m=([\d.]+)/.exec(told)[1])];
  const b = readFileSync(join(folder, `ground_${name}.f32`));
  const h = new Float32Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength));
  let [land, over35, over45] = [0, 0, 0];
  for (let j = 1; j < n - 1; j++) for (let i = 1; i < n - 1; i++) {
    const k = j * n + i;
    if (h[k] <= 0) continue;
    const slope = Math.hypot(h[k + 1] - h[k - 1], h[k + n] - h[k - n]) / (2 * step);
    land++;
    if (slope > Math.tan((35 * Math.PI) / 180)) over35++;
    if (slope > 1) over45++;
  }
  const share = (v) => `${((100 * v) / land).toFixed(1)} %`;
  console.log(`${name}: ${land} points of land, over 35 degrees ${share(over35)}, over 45 ${share(over45)}   (${told})`);
}
