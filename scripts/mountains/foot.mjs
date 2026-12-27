// How plains rise to their mountains, the Earth's and the game's worlds' (docs/rust-plan/25-erosion/03-the-steps.md, ER2): the middle height of land that is no
// mountain, by how far off the nearest range is, on grids of 28 km.
//   node scripts/mountains/foot.mjs                                                       (the Earth alone, seconds)
//   node scripts/mountains/foot.mjs --program=<target>/live/examples/heights.exe --out=<a folder of yours> --worlds=3000,114     (in a turn)
import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';

import { earth, facts, tilesOf, unrolled } from './grids.mjs';
import { away, median, pieces, relief } from './measures.mjs';

/** A range: so much relief within 28 km, m, its mean so high, so many km² of it at the least. */
const [STEEP, HIGH, WIDE] = [900, 800, 40_000];
/** Its plain is told by how far off it is, km; land less rough than this, m; so far from the sea at the least, km, or a coast's own slope is told in its place. */
const FAR = [30, 60, 100, 150, 200, 300, 400, 600];
const [PLAIN, INLAND] = [400, 150];

export function foot(g, R) {
  const rough = relief(g, 1);
  const steep = Uint8Array.from(g.h, (h, c) => (h > HIGH && rough[c] > STEEP ? 1 : 0));
  const range = new Uint8Array(steep.length);
  const cell = g.cellKm(R) ** 2;
  const area = (c) => cell * Math.cos((g.lat(Math.floor(c / g.W)) * Math.PI) / 180);
  for (const p of pieces(steep, g.W, g.H)) if (p.reduce((s, c) => s + area(c), 0) > WIDE) for (const c of p) range[c] = 1;
  const [off, sea] = [away(g, R, (c) => range[c] === 1), away(g, R, (c) => !(g.h[c] > 0))];
  return FAR.map((to, k) => {
    const high = [];
    g.h.forEach((h, c) => {
      if (Math.abs(g.lat(Math.floor(c / g.W))) < 60 && h > 0 && !range[c] && off[c] > (FAR[k - 1] ?? 0) && off[c] <= to && sea[c] > INLAND && rough[c] < PLAIN) high.push(h);
    });
    return [median(high), high.length];
  });
}

if (import.meta.main) {
  const given = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split(/=(.*)/s).slice(0, 2)));
  const row = (name, of) => console.log(`| ${name} | ${of.map(([h, n]) => (n < 20 ? '-' : `${Math.round(h)} (${n})`)).join(' | ')} |`);
  console.log(`| Km from a range, up to | ${FAR.join(' | ')} |`);
  row('the Earth', foot(earth(given.earth ?? 'F:/devWeb/stargate-earth-data'), 6371));
  const worlds = given.worlds?.split(',') ?? [];
  if (worlds.length) {
    mkdirSync(given.out, { recursive: true });
    const run = (...args) => execFileSync(given.program, args, { stdio: ['ignore', 'inherit', 'inherit'] });
    run('maps', given.out, '4', ...worlds);
    for (const seed of worlds) {
      run('tiles', given.out, '4', seed, '1');
      const R = Number(facts(given.out).get(Number(seed)).radius_km);
      row(`world ${seed}`, foot(unrolled(tilesOf(given.out, Number(seed), 1), R, 27.8, 2), R));
    }
  }
}
