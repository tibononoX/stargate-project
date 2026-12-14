// Rivers' and lakes' shapes (src/tuner/camera/shapes.ts, docs/TERRAIN_PLAN.md phase 7, TERRAIN_RULES 3.10 and 3.11): each river's pattern, its
// mouths and fans, its lake districts; and the finer levels drawing them.
import { kitOf } from '../src/tuner/camera/kit.ts';
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CHANNELS, faceWay, globePlan, globeSteps, levelSize, neighboursOf, TILE, TILE_SIDE, tileOf, WET } from '../src/tuner/camera/globeMap.ts';
import { ANASTOMOSING, BARE_BANKS, BRAID, BRAIDED, DISTRICT_SHARE, MEANDERING, MOUTH_FLOW, SINUOUS, STRAIGHT } from '../src/tuner/camera/shapes.ts';
import { widthOf } from '../src/tuner/camera/valleys.ts';

const stepsOf = (seed: number, size?: number) => {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  return { env, body: system.planet, ...globeSteps(env, seed, system.planet, system.star.age, size) };
};

describe("rivers' and lakes' shapes", () => {
  it('gives each river its pattern by its slope, its flow and its banks', () => {
    for (const seed of [3000, 68]) {
      const { steps, body } = stepsOf(seed, 48);
      const { water: w, valleys: v, shapes: s } = steps;
      // (Its plants as its map has them: by its air and its water, kit.ts, the owner's B1.)
      const plants = kitOf(seededPlanet(seed), body).plants;
      let [meanders, braids] = [0, 0];
      for (let c = 0; c < s.pattern.length; c++) {
        const p = s.pattern[c]!;
        if (w.ocean[c] || w.lake[c]! >= 0 || Number.isNaN(v.bed[c]!) || w.flow[c]! <= 0) {
          expect(p, String(c)).toBe(0);
          continue;
        }
        if (p === MEANDERING) meanders++;
        if (p === BRAIDED) braids++;
        // (Gentle enough, with plants on its banks and no rock or glacier to say otherwise: it meanders or runs in several channels.)
        if (p === MEANDERING || p === ANASTOMOSING) expect(plants).toBe(true);
        if (!plants) expect([STRAIGHT, BRAIDED]).toContain(p);
      }
      if (plants) expect(meanders).toBeGreaterThan(braids / 3);
      else expect(meanders).toBe(0);
    }
  });

  it('braids where its channel would be steeper than Leopold and Wolman’s threshold', () => {
    const size = 48;
    const { steps, body, map } = stepsOf(3000, size);
    const { water: w, valleys: v, shapes: s } = steps;
    const braids = (Q: number) => BRAID * Q ** -0.44 * (body.life === 'complex' ? 1 : BARE_BANKS);
    const way = (c: number) => faceWay(Math.floor(c / size / size), ((c % size) + 0.5) / size, ((Math.floor(c / size) % size) + 0.5) / size);
    const radiusM = map.radiusKm * 1000;
    // A meandering river's channel (its valley's slope over SINUOUS) is gentler than its threshold; a braided one's steeper, or it lies just
    // below a glacier.
    let [checked, belowIce] = [0, 0];
    for (let c = 0; c < s.pattern.length; c++) {
      const p = s.pattern[c]!;
      const d = w.down[c]!;
      if ((p !== MEANDERING && p !== BRAIDED) || d < 0 || Number.isNaN(v.bed[d]!)) continue;
      const [a, b] = [way(c), way(d)];
      const metres = Math.acos(Math.min(1, a[0] * b[0] + a[1] * b[1] + a[2] * b[2])) * radiusM;
      const channel = Math.max(0, v.bed[c]! - v.bed[d]!) / metres / SINUOUS;
      if (p === MEANDERING) expect(channel, String(c)).toBeLessThanOrEqual(braids(w.flow[c]!) * 1.0001);
      else if (channel <= braids(w.flow[c]!)) {
        belowIce++;
        expect(v.glacial[c] || Array.from({ length: s.pattern.length }, (_, u) => u).some((u) => w.down[u] === c && v.glacial[u]), String(c)).toBeTruthy();
      }
      checked++;
    }
    expect(checked).toBeGreaterThan(100);
    expect(belowIce).toBeLessThan(checked);
    expect(widthOf(1000)).toBeGreaterThan(200);
  });

  it('ends its big rivers at the sea in deltas or estuaries, and spreads fans at its range fronts', () => {
    const { steps } = stepsOf(3000, 48);
    const { water: w, valleys: v, shapes: s } = steps;
    expect(s.mouths.length).toBeGreaterThan(10);
    for (const m of s.mouths) {
      expect(w.down[m.cell]).toBeLessThan(0);
      expect(w.ocean[w.into[m.cell]!]).toBe(1);
      expect(m.flow).toBeGreaterThanOrEqual(MOUTH_FLOW);
      // A drowned mouth, not yet filled, is an estuary; any other a delta.
      expect(m.kind === 'estuary', String(m.cell)).toBe(v.mouth[m.cell]! < -5);
      expect(m.radius).toBeGreaterThan(0);
      if (m.kind === 'river') expect(m.fingers.length).toBeGreaterThanOrEqual(3);
      expect(s.mouthOf[m.cell]).toBe(s.mouths.indexOf(m));
    }
    expect(s.fans.length).toBeGreaterThan(0);
    for (const f of s.fans) {
      expect(f.radius).toBeGreaterThanOrEqual(1000 * 0.45);
      expect(f.radius).toBeLessThanOrEqual(20_000);
      expect(f.slope).toBeGreaterThan(Math.tan((1.9 * Math.PI) / 180));
      expect(f.slope).toBeLessThan(Math.tan((10.1 * Math.PI) / 180));
    }
  });

  it('leaves lake districts where its ice sheets lay on low land, and on frozen ground', () => {
    const { steps, map } = stepsOf(3000, 48);
    const s = steps.shapes;
    let [glacial, thaw] = [0, 0];
    for (let c = 0; c < s.district.length; c++) {
      if (!s.district[c]) {
        expect(s.lakeShare[c]).toBe(0);
        continue;
      }
      expect(map.cells[c * CHANNELS]).toBeGreaterThan(0);
      expect(steps.water.ocean[c]).toBe(0);
      if (s.district[c] === 1) {
        glacial++;
        expect(map.cells[c * CHANNELS + 3]).toBeLessThan(0.35);
        expect(s.lakeShare[c]).toBeLessThanOrEqual(DISTRICT_SHARE.glacial + 1e-6);
      } else {
        thaw++;
        expect(map.cells[c * CHANNELS + 1]).toBeLessThan(-2);
        expect(s.lakeShare[c]).toBeLessThanOrEqual(DISTRICT_SHARE.thaw + 1e-6);
      }
    }
    expect(glacial + thaw).toBeGreaterThan(0);
  });

  it('runs its meanders on unbroken from its mouth up', () => {
    const { steps } = stepsOf(3000, 48);
    const { water: w, valleys: v } = steps;
    for (let c = 0; c < w.down.length; c++) {
      const d = w.down[c]!;
      if (w.ocean[c] || d < 0 || w.ocean[d]) continue;
      expect(v.phase[c]!, String(c)).toBeGreaterThan(v.phase[d]!);
    }
  });
});

describe('the finer levels drawing them', () => {
  const env = seededPlanet(3000);
  const system = starSystem(env, 3000);
  const { map, plan } = globePlan(env, 3000, system.planet, system.star.age);
  const size = map.size;
  const tileAt = (c: number, level: number) => {
    const [f, j, i] = [Math.floor(c / size / size), Math.floor(c / size) % size, c % size];
    const G = levelSize(level);
    const key = { level, face: f, i: Math.floor(((i + 0.5) / size) * (G / TILE)), j: Math.floor(((j + 0.5) / size) * (G / TILE)) };
    const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
    return { land: tileOf(plan, map, key, water), water };
  };
  const cells = Array.from({ length: plan.shapes.pattern.length }, (_, c) => c);

  it('draws braided rivers over bare gravel, meandering ones winding, the same tile each time', () => {
    const braided = cells.find((c) => plan.shapes.pattern[c] === BRAIDED && plan.water.flow[c]! > 3000)!;
    const { water } = tileAt(braided, 3);
    expect(Array.from({ length: TILE_SIDE * TILE_SIDE }, (_, k) => water[k * WET + 3]!).some((g) => g > 0.25)).toBe(true);
    const meander = cells.find((c) => plan.shapes.pattern[c] === MEANDERING && plan.water.flow[c]! > 3000)!;
    // (A level-3 tile, some 100 km: its river wanders through its cell, and may miss a finer tile at its middle.)
    const a = tileAt(meander, 3);
    expect(Array.from(a.water)).toEqual(Array.from(tileAt(meander, 3).water));
    expect(Array.from({ length: TILE_SIDE * TILE_SIDE }, (_, k) => a.water[k * WET + 1]!).filter((r) => r > 0.2).length).toBeGreaterThan(20);
  }, 60_000);

  it('cuts a tidal delta’s channels and islands, and fills a lake district with many small lakes and few big ones', () => {
    // (Its islands low, a metre or so: its low coasts rise and fall by a metre or two, globeMap.ts LOW_COAST; its channels drowned. Where they are
    // narrower than a level's cells they blend into shallow water there: some of its big tidal deltas show both on level 3.)
    const tides = plan.shapes.mouths.filter((m) => m.kind === 'tide' && m.flow > 3000).slice(0, 5);
    const both = tides.some((tide) => {
      const { land } = tileAt(tide.cell, 3);
      const low = Array.from({ length: TILE_SIDE * TILE_SIDE }, (_, k) => land[k * CHANNELS]!);
      return low.some((h) => h > 0.3 && h < 3) && low.some((h) => h < -1);
    });
    expect(both).toBe(true);
    // (Well inland: at its finer levels its coast wanders by some of its first level's cell.)
    const district = cells.find((c) => plan.shapes.district[c] === 1 && plan.shapes.lakeShare[c]! > 0.1 && map.cells[c * CHANNELS]! > 300)!;
    const { land: l4, water } = tileAt(district, 4);
    const lakes = Array.from({ length: TILE_SIDE * TILE_SIDE }, (_, k) => water[k * WET]! > l4[k * CHANNELS]! && l4[k * CHANNELS]! > 2).filter(Boolean).length;
    expect(lakes / (TILE_SIDE * TILE_SIDE)).toBeGreaterThan(plan.shapes.lakeShare[district]! / 4);
    expect(lakes / (TILE_SIDE * TILE_SIDE)).toBeLessThan(plan.shapes.lakeShare[district]! * 3);
  }, 60_000);
  it('never lays a low coast in the squares of its cells: its heights to a tenth of a metre, its low land rising and falling', () => {
    const nb = neighboursOf(size);
    // (A low coast: land a few metres up with the sea round it.)
    const low = cells.filter((c) => map.cells[c * CHANNELS]! > 0 && map.cells[c * CHANNELS]! < 15 && [0, 1, 2, 3, 4, 5, 6, 7].filter((k) => nb[c * 8 + k]! >= 0 && map.cells[nb[c * 8 + k]! * CHANNELS]! <= 0).length >= 2);
    expect(low.length).toBeGreaterThan(0);
    for (const c of low.slice(0, 3)) {
      const { land } = tileAt(c, 3);
      const h = (a: number, b: number) => land[(b * TILE_SIDE + a) * CHANNELS]!;
      let [near, blocks, whole] = [0, 0, 0];
      for (let b = 0; b + 1 < TILE_SIDE; b++)
        for (let a = 0; a + 1 < TILE_SIDE; a++) {
          if (Math.abs(h(a, b)) >= 2) continue;
          near++;
          if (Number.isInteger(h(a, b))) whole++;
          // (Four cells at one height by the sea's level: the sea or the land in their square.)
          if (h(a, b) === h(a + 1, b) && h(a, b) === h(a, b + 1) && h(a, b) === h(a + 1, b + 1)) blocks++;
        }
      if (!near) continue;
      expect(blocks / near, String(c)).toBeLessThan(0.05);
      expect(whole / near, String(c)).toBeLessThan(0.3);
    }
  });
});
