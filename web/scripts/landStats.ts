// The land up close's figures (docs/LAND_UP_CLOSE_PLAN.md phase 0, src/tuner/camera/gauges.ts), measured on Play in 3D's own land as one walks it
// (land.ts heightAt, its map's finer levels made here on the processor): at the gate and at each range the map has (scripts/landPlaces.ts), its
// slopes' histogram, its relief's spread, whether it drains, its peaks' prominence and isolation. From web/:
// npx tsx scripts/landStats.ts [seed: 3000] [json]
import { planetBody, seededPlanet, starSystem } from '@stargate/shared';
import type { TileKey } from '../src/tuner/camera/globeMap.ts';

// (The world planet.ts makes is the address's: given it before it is loaded.)
(globalThis as { location?: unknown }).location = { search: `?seed=${Number(process.argv[2] ?? 3000)}` };
const { TILE_SIDE, WET, globeSteps, tileOf } = await import('../src/tuner/camera/globeMap.ts');
const { chartOfLatLon, follow, origin, planet, recentre } = await import('../src/tuner/camera/globe.ts');
const { descend, gridOf, histogram, peakOf, peaksOf, pitDepth, shareOver, slopesOf, spreadOf } = await import('../src/tuner/camera/gauges.ts');
const { heightAt } = await import('../src/tuner/camera/land.ts');
const { SEED } = await import('../src/tuner/camera/planet.ts');
const { shotPlaces } = await import('../src/tuner/camera/shotPlaces.ts');
const { worldMap } = await import('../src/tuner/camera/worldMap.ts');

const json = process.argv.includes('json');
const p = planet();
const { plan, map } = worldMap(SEED);
/** The finer levels round a place, made here as the worker makes them on the processor. */
function filled(x: number, z: number) {
  const wanted: TileKey[] = [];
  p.lod.onWant = (keys) => wanted.push(...keys);
  for (let round = 0; round < 6; round++) {
    follow(x, z, 2, round);
    if (!wanted.length) break;
    for (const key of wanted.splice(0)) {
      const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
      p.lod.add(key, tileOf(plan, map, key, water), -Infinity, water);
    }
  }
}
const env = seededPlanet(SEED);
const steps = globeSteps(env, SEED, planetBody(env, SEED), starSystem(env, SEED).star.age).steps;
const places = [{ kind: 'the gate', latitude: NaN, longitude: NaN }, ...shotPlaces({ map, climate: steps.climate, cut: steps.cut, volcanoes: steps.volcanoes, water: steps.water }).filter((q) => /range|tree line/.test(q.kind))];
const pct = (v: number) => `${(v * 100).toFixed(1)} %`;
const rows: Record<string, unknown>[] = [];
for (const place of places) {
  if (!origin.atGate) recentre('gate');
  if (Number.isFinite(place.latitude)) recentre(chartOfLatLon(place.latitude, place.longitude));
  filled(0, 0);
  const h = heightAt;
  // (Its slopes over 2 km, every 4 m; its spread in 100 m windows; 300 starts over 4 km going down; its peaks over 24 km, every 100 m.)
  const slopes = slopesOf(h, -1000, -1000, 2000, 4);
  const bins = histogram(slopes);
  const windows = spreadOf(h, -1000, -1000, 2000, 100, 10);
  const steep = windows.filter((w) => w.slope > 20);
  const gentle = windows.filter((w) => w.slope < 8);
  const mean = (v: number[]) => v.reduce((a, b) => a + b, 0) / Math.max(1, v.length);
  const sea = p.sea;
  let pits = 0;
  let wet = 0;
  const N = 300;
  for (let k = 0; k < N; k++) {
    const [x, z] = [((k * 0.618034) % 1) * 4000 - 2000, ((k * 0.754877) % 1) * 4000 - 2000];
    const end = descend(h, x, z, 10, 3000, (_x, _z, y) => y <= sea + 0.5);
    if (end.wet) wet++;
    else if (pitDepth(h, end.x, end.z, 400, 20).depth > 3) pits++;
  }
  const n = 241;
  const peaks = peaksOf(gridOf(h, -12_000, -12_000, n, 100), n, 100).filter((q) => q.prominence >= 30);
  const area = ((n - 4) * 0.1) ** 2;
  const ratio = peaks.map((q) => q.isolation / q.prominence).sort((a, b) => a - b);
  const row = {
    place: place.kind,
    at: Number.isFinite(place.latitude) ? `${place.latitude.toFixed(2)}, ${place.longitude.toFixed(2)}` : '',
    'slopes peak': `${peakOf(bins)}°`,
    'over 25°': pct(shareOver(slopes, 25)),
    'over 35°': pct(shareOver(slopes, 35)),
    'over 45°': pct(shareOver(slopes, 45)),
    steepest: `${Math.round(slopes.reduce((a, b) => Math.max(a, b), 0))}°`,
    'spread, gentle / steep': `${mean(gentle.map((w) => w.spread)).toFixed(1)} / ${mean(steep.map((w) => w.spread)).toFixed(1)} m`,
    'pits over 3 m': pct(pits / N),
    'to the sea': pct(wet / N),
    'peaks ≥ 30, 100, 300 m a 1,000 km²': [30, 100, 300].map((t) => ((peaks.filter((q) => q.prominence >= t).length / area) * 1000).toFixed(0)).join(', '),
    'isolation ÷ prominence': ratio.length ? ratio[Math.floor(ratio.length / 2)]!.toFixed(1) : '',
  };
  rows.push(row);
  if (!json) console.log(Object.entries(row).map(([k, v]) => `${k}: ${v}`).join('  |  '));
}
if (json) console.log(JSON.stringify({ seed: SEED, rows }));
