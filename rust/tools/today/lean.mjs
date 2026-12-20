// The air's steps along a ray, as the eye leaves the air (plan, part 11, B6: one air from outside to inside). Today's game leans them towards the eye
// inside the air (1.7) and towards the far end outside it (-1.7), and changes from the one to the other in a frame as the eye crosses the air's top: the
// whole picture changes tone there (the flight that tells pops: all of it, by 12 of 255, at 107 km over world 3000). Here the lean goes from the one to
// the other through even steps as the eye rises from a quarter of the air's height to its top: under that it is today's, outside the air too.
// Run by modules.mjs on what it writes; by itself on what is written: node tools/today/lean.mjs
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const leanOf = (high) => {
  const s = `(1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, ${high}))`;
  return `(select(-1.0, 1.0, ${s} >= 0.0) * mix(1.0, 1.7, abs(${s})))`;
};
export const leant = (text) =>
  text
    .replaceAll('select(-1.7, 1.7, fr.u_globe.y < fr.u_airs.z)', leanOf('fr.u_globe.y'))
    .replaceAll('select(-1.7, 1.7, length(o) - 1.0 < fr.u_airs.z)', leanOf('(length(o) - 1.0)'))
    .replaceAll('select(-1.7, 1.7, inside)', leanOf('(length(o) - 1.0)'));

if (process.argv[1] && resolve(process.argv[1]) === resolve(import.meta.filename)) {
  const root = resolve(import.meta.dirname, '../..');
  let changed = 0;
  for (const dir of [join(root, 'draw/shaders/made'), join(root, 'world/rules/made')])
    for (const f of readdirSync(dir).filter((f) => f.endsWith('.wgsl'))) {
      const was = readFileSync(join(dir, f), 'utf8');
      const now = leant(was);
      if (now !== was) {
        writeFileSync(join(dir, f), now);
        changed++;
      }
    }
  console.log(`${changed} files changed`);
}
