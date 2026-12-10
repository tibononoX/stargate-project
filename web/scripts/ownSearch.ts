// Finds where in the trial's own relief the gate stands (src/tuner/camera/relief.ts OWN_AT): the point whose hills, uplands and massifs are gentlest
// at once within 20 m of it (land.ts flatAround's rings), however mountainous and cut its land is; its region (100 to 300 m) steeper the more
// mountainous and cut it is (as land.ts steepAround is tested), and as a tie-break. Its relief
// is the same round every gate, so this is done once, here, not for each world (docs/PLANET_TERRAIN_PLAN.md phase 6): spots drawn at random, the
// best of them each refined by smaller and smaller steps, kept where they are gentler. From web/:
// npx tsx scripts/ownSearch.ts [tries]
import { hillsOf, massifsOf, uplandsOf, warpedOf } from '../src/tuner/camera/relief.ts';
import type { V3 } from '../src/tuner/camera/globeMap.ts';

const tries = Number(process.argv[2] ?? 60_000);
const BOX = 40_000;
let seed = 2026_12_10;
const random = () => (seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296;

type Parts = [number, number, number];
const partsAt = (q: V3): Parts => {
  const w = warpedOf(q);
  return [hillsOf(q), uplandsOf(w), massifsOf(w, q)];
};
const ringOf = (c: V3, r: number, n: number) => Array.from({ length: n }, (_, k) => [c[0] + r * Math.cos((k / n) * 2 * Math.PI), c[1], c[2] + r * Math.sin((k / n) * 2 * Math.PI)] as V3);
/** How steep (degrees) its own ground is round c within those radii, as mountainous (belts) and cut (rugged) as that: land.ts steepest. */
const steepest = (c: V3, radii: number[], n: number) => {
  const at = partsAt(c);
  const rings = radii.map((r) => ({ r, parts: ringOf(c, r, n).map((p) => partsAt(p).map((v, i) => v - at[i]!) as Parts) }));
  return (belts: number, rugged: number) => {
    const relief = 0.45 + 0.55 * Math.min(1, belts / 0.6) ** 2 * (3 - 2 * Math.min(1, belts / 0.6));
    let most = 0;
    for (const { r, parts } of rings) for (const [h, u, m] of parts) most = Math.max(most, Math.abs(relief * h + rugged * u + belts * m) / r);
    return (Math.atan(most) * 180) / Math.PI;
  };
};
const LANDS = [[0, 0], [0, 1], [0.2, 1], [0.5, 1], [1, 1], [1, 0]] as const;
/** Its worst over the lands, against what each may have (0.5° on plains, 2° in massifs). */
const score = (s: (b: number, r: number) => number) => Math.max(...LANDS.map(([b, r]) => s(b, r) / (0.5 + 1.5 * b)));

const kept: { c: V3; first: number }[] = [];
for (let k = 0; k < tries; k++) {
  const c: V3 = [(random() * 2 - 1) * BOX, (random() * 2 - 1) * BOX, (random() * 2 - 1) * BOX];
  kept.push({ c, first: score(steepest(c, [5, 20], 8)) });
}
kept.sort((a, b) => a.first - b.first);
const full = (c: V3) => score(steepest(c, [5, 10, 20], 16));
/** A spot made gentler: steps of 300 m down to 5 cm, each kept where it is. */
const refined = (c: V3) => {
  let [here, now] = [c, full(c)];
  for (let size = 300; size > 0.05; size *= 0.6)
    for (let k = 0; k < 24; k++) {
      const t: V3 = [here[0] + (random() * 2 - 1) * size, here[1] + (random() * 2 - 1) * size, here[2] + (random() * 2 - 1) * size];
      const s = full(t);
      if (s < now) [here, now] = [t, s];
    }
  return here;
};
const best = kept
  .slice(0, Math.max(20, Math.round(tries / 1000)))
  .map(({ c }) => refined(c))
  .map((c) => {
    const own = steepest(c, [5, 10, 20], 16);
    const region = steepest(c, [100, 300], 16);
    const plain = region(0, 0);
    const grows = region(0.5, 0) > plain && region(1, 0) > region(0.5, 0) && region(0, 1) > plain && own(0.3, 0) > own(0, 0) && own(1, 0) > own(0.3, 0);
    return { c, own: score(own), region: region(0.5, 1), grows, lands: LANDS.map(([b, r]) => own(b, r).toFixed(2)) };
  })
  .filter((b) => b.grows)
  .sort((a, b) => a.own + 0.02 * a.region - (b.own + 0.02 * b.region));
for (const b of best.slice(0, 5)) console.log(b.c.map((v) => v.toFixed(2)).join(', '), b.own.toFixed(3), b.region.toFixed(2), b.lands.join(' '));
