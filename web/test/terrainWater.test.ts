// The planet's water on its land (docs/TERRAIN_PLAN.md phase 3, TERRAIN_RULES 3.10 and 3.11): its runoff, where each place's water goes, its rivers,
// its lakes fresh and salt, its salt flats, the plains its rivers filled, the land that drains to no sea.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CHANNELS, faceWay, globeSteps, neighboursOf, type V3 } from '../src/tuner/camera/globeMap.ts';
import { BASIN_AGE, carrying, DUG, evaporated, evaporating, HOLLOW, ICE_LEFT, SPILLED, waterOf, WATER, type WaterFacts } from '../src/tuner/camera/water.ts';

const YEAR = 365.25 * 86_400;
const SIZE = 12;
const n = 6 * SIZE * SIZE;
const ways: V3[] = Array.from({ length: n }, (_, c) => faceWay(Math.floor(c / SIZE / SIZE), ((c % SIZE) + 0.5) / SIZE, ((Math.floor(c / SIZE) % SIZE) + 0.5) / SIZE));
const areas = Float32Array.from({ length: n }, (_, c) => {
  const [i, j] = [c % SIZE, Math.floor(c / SIZE) % SIZE];
  const [a, b] = [(2 * (i + 0.5)) / SIZE - 1, (2 * (j + 0.5)) / SIZE - 1];
  return 1 / (1 + a * a + b * b) ** 1.5;
});
const angle = (a: V3, b: V3) => Math.acos(Math.max(-1, Math.min(1, a[0] * b[0] + a[1] * b[1] + a[2] * b[2])));
/** A bowl on the land, its middle. */
const BOWL: V3 = [Math.SQRT1_2 / Math.hypot(1, 0.3), 0.3 / Math.hypot(1, 0.3), Math.SQRT1_2 / Math.hypot(1, 0.3)];

/** A small world: a sea in its south, land rising to its north, a bowl in it over the sea (deeper, it would be a sea of its own); the rest as asked. */
function world(more: Partial<WaterFacts> = {}): WaterFacts {
  return {
    over: Float32Array.from(ways, (d) => (d[1] < -0.3 ? -3000 : 1200 + 1500 * (d[1] + 0.3) - 1000 * Math.exp(-(angle(d, BOWL) ** 2) / 0.08))),
    rain: new Float32Array(n).fill(1),
    warmth: new Float32Array(n).fill(15),
    summer: new Float32Array(n).fill(22),
    kind: new Uint8Array(n).fill(HOLLOW.basin),
    // (Its cells are huge: worn slowly, or its bowl would be filled whole.)
    wear: new Float32Array(n).fill(0.002),
    areas,
    neighbours: neighboursOf(SIZE),
    liquid: true,
    km: 6371,
    length: (a, b) => angle(ways[a]!, ways[b]!) * 6371,
    ...more,
  };
}

describe("the planet's water on its land", () => {
  it('runs off what its warmth does not give back to the air (Budyko), more where it is wet', () => {
    // (Earth's wet temperate lands lose some half their rain; its deserts nearly all of it.)
    expect(1 - evaporated(1, 10) / 1).toBeGreaterThan(0.4);
    expect(1 - evaporated(1, 10) / 1).toBeLessThan(0.75);
    expect(1 - evaporated(0.1, 28) / 0.1).toBeLessThan(0.05);
    expect(evaporated(2, 25)).toBeLessThan(evaporating(25));
    expect(evaporated(0, 25)).toBe(0);
    // Its rock carried off most where it is semi-dry.
    expect(carrying(0.3)).toBe(1);
    expect(carrying(0.05)).toBeLessThan(carrying(0.3));
    expect(carrying(2)).toBeLessThan(carrying(0.3));
  });

  it('finds each place its way to the sea, the same each time, its flows added down it', () => {
    const facts = world();
    const w = waterOf(facts);
    expect(Array.from(waterOf(world()).down)).toEqual(Array.from(w.down));
    for (let c = 0; c < n; c++) {
      if (w.ocean[c]) continue;
      // Every place's way ends at the sea, or in a lake with no way out.
      let [at, steps] = [c, 0];
      while (w.down[at]! >= 0 && steps++ < n) at = w.down[at]!;
      expect(steps, String(c)).toBeLessThan(n);
      expect(w.ocean[at] || facts.neighbours.subarray(at * 8, at * 8 + 8).some((b) => b >= 0 && w.ocean[b]!) || w.closed[c], String(c)).toBeTruthy();
    }
    // What runs off its land reaches the sea, less what its lakes give back to the air (none here: it is wet).
    const total = areas.reduce((s, v) => s + v, 0);
    const km = (c: number) => (areas[c]! / total) * 4 * Math.PI * 6371 ** 2;
    let [off, out] = [0, 0];
    for (let c = 0; c < n; c++) {
      if (w.ocean[c]) continue;
      off += (w.runoff[c]! * km(c) * 1e6) / YEAR;
      if (w.down[c] === -1) out += w.flow[c]!;
    }
    expect(out / off).toBeCloseTo(1, 3);
  });

  it('joins its rivers as they run down an even slope, each always to lower ground', () => {
    const facts = world();
    const w = waterOf(facts);
    const ins = new Int32Array(n);
    for (let c = 0; c < n; c++) {
      const d = w.down[c]!;
      if (d < 0 || w.ocean[c] || w.lake[c]! >= 0) continue;
      ins[d]!++;
      expect(facts.over[d]!, String(c)).toBeLessThan(facts.over[c]!);
    }
    // (Down an even slope some streams meet: not each its own strip.)
    expect(Array.from(ins).filter((v) => v >= 2).length).toBeGreaterThan(5);
  });

  it('keeps a hollow full where its basin fills it, a river leaving it, its shallows built out by its rivers', () => {
    const w = waterOf(world());
    const lake = w.lakes.find((l) => l.cells.some((c) => angle(ways[c]!, BOWL) < 0.15))!;
    expect(lake).toBeDefined();
    expect(lake.closed).toBe(false);
    expect(lake.outflow).toBeGreaterThan(0);
    expect(lake.area).toBeGreaterThan(0);
    // (Its rivers' rock built out from its shallows: what is left of it lies in its deepest part.)
    expect(lake.silted).toBeGreaterThan(0);
    expect(lake.silted).toBeLessThan(1);
    const open = lake.cells.filter((c) => w.channels[c * WATER]! > 0);
    const built = lake.cells.filter((c) => w.channels[c * WATER] === 0);
    const facts = world();
    if (open.length && built.length) expect(Math.max(...open.map((c) => facts.over[c]!))).toBeLessThanOrEqual(Math.min(...built.map((c) => facts.over[c]!)) + 0.5);
    // A hollow its last ice age's ice scoured is younger: less of it filled. (On a world a seventh as wide: here its bowl is wider than any ice ever dug, a basin ice lay in, as old as another.)
    const on = (kind: number, km = 6371) =>
      waterOf(world({ kind: new Uint8Array(n).fill(kind), km, length: (a, b) => angle(ways[a]!, ways[b]!) * km })).lakes.find((l) => l.cells.includes(lake.cells[0]!))!;
    expect(lake.full).toBeGreaterThan(DUG);
    expect(on(HOLLOW.ice).silted).toBeCloseTo(lake.silted, 6);
    const [old, young] = [on(HOLLOW.basin, 900), on(HOLLOW.ice, 900)];
    expect(old.full).toBeLessThan(DUG);
    expect(old.silted).toBeGreaterThan(0);
    expect(young.silted).toBeCloseTo((old.silted * ICE_LEFT) / BASIN_AGE, 6);
    // A basin worn fast enough is filled whole: a plain its rivers cross, no lake.
    const plain = waterOf(world({ wear: new Float32Array(n).fill(0.05) })).lakes.find((l) => l.cells.includes(lake.cells[0]!))!;
    expect(plain.plain).toBe(true);
    expect(plain.area).toBe(0);
  });

  it('lets a lake out that fills half its hollow: it has spilled over in wetter ages, and cut its way to the sea', () => {
    let [open, closed] = [0, 0];
    for (let rain = 0.2; rain < 1.2; rain += 0.02) {
      const w = waterOf(world({ rain: new Float32Array(n).fill(rain), warmth: new Float32Array(n).fill(26), summer: new Float32Array(n).fill(32) }));
      const lake = w.lakes.find((l) => l.cells.some((c) => angle(ways[c]!, BOWL) < 0.15))!;
      const loses = (Math.max(0, 1.2 * evaporating(26) - rain) * lake.full * 1e6) / YEAR;
      if (lake.plain) continue;
      expect(lake.closed, `${rain}`).toBe(lake.inflow < SPILLED * loses);
      // (What leaves it is never less than nothing: what evaporates off it is no more than comes in.)
      expect(lake.outflow).toBeGreaterThanOrEqual(0);
      if (lake.closed) closed++;
      else open++;
    }
    expect(open).toBeGreaterThan(3);
    expect(closed).toBeGreaterThan(3);
  });

  it('shrinks a lake where what evaporates off it wins, to where it loses what comes in: closed, salt, or a salt flat', () => {
    const dry = world({ rain: new Float32Array(n).fill(0.25), warmth: new Float32Array(n).fill(26), summer: new Float32Array(n).fill(32) });
    const w = waterOf(dry);
    const lake = w.lakes.find((l) => l.cells.some((c) => angle(ways[c]!, BOWL) < 0.15))!;
    expect(lake.closed).toBe(true);
    expect(lake.outflow).toBe(0);
    expect(lake.area).toBeLessThan(lake.full);
    // Its area what its inflow keeps against what evaporates off it.
    const net = 1.2 * evaporating(26) - 0.25;
    if (!lake.flat) expect(lake.area).toBeCloseTo((lake.inflow * YEAR) / (net * 1e6), 0);
    // Its water salt; the land whose water ends in it drains to no sea.
    expect(lake.cells.some((c) => w.channels[c * WATER + 1] === 1)).toBe(true);
    for (const c of lake.cells) expect(w.closed[c]).toBe(1);
    // Drier still, hardly any water stays: a salt flat.
    const flat = waterOf({ ...dry, rain: new Float32Array(n).fill(0.12), warmth: new Float32Array(n).fill(32) }).lakes.find((l) => l.cells.includes(lake.cells[0]!))!;
    expect(flat.flat).toBe(true);
  });

  it('has no lakes under its ice, and no water running without liquid water', () => {
    const frozen = waterOf(world({ summer: new Float32Array(n).fill(-2) }));
    expect(frozen.runoff.every((v) => v === 0)).toBe(true);
    expect(frozen.lakes.every((l) => l.frozen && l.area === 0)).toBe(true);
    expect(frozen.closed.every((v) => v === 0)).toBe(true);
    const dry = waterOf(world({ liquid: false }));
    expect(dry.lakes).toEqual([]);
    expect(dry.flow.every((v) => v === 0)).toBe(true);
    expect(dry.channels.every((v) => v === 0)).toBe(true);
  });

  it("gives a real world rivers, few lakes and a share of land draining to no sea near Earth's", () => {
    const seed = 3000;
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    const { map, steps, plan } = globeSteps(env, seed, system.planet, system.star.age, 48);
    const w = steps.water;
    expect(map.water.length).toBe(map.cells.length / CHANNELS * WATER);
    let [land, closed, lakes] = [0, 0, 0];
    const total = Array.from({ length: w.flow.length }, (_, c) => c);
    for (const c of total) {
      if (w.ocean[c]) continue;
      land++;
      if (w.closed[c]) closed++;
      if (map.water[c * WATER]! > 0) lakes++;
      // Its ground only ever raised by what settled in it.
      expect(plan.settled[c]!).toBeGreaterThanOrEqual(steps.raw[c]! - steps.level - 0.5);
    }
    expect(closed / land).toBeGreaterThan(0.05);
    expect(closed / land).toBeLessThan(0.4);
    expect(lakes / land).toBeLessThan(0.06);
    expect(w.lakes.some((l) => l.plain)).toBe(true);
    // Its biggest river reaches the sea with as much water as Earth's do.
    expect(Math.max(...total.filter((c) => w.down[c] === -1 && !w.ocean[c]).map((c) => w.flow[c]!))).toBeGreaterThan(10_000);
  });
});
