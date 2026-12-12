// How high the land stands over its sea (docs/TERRAIN_RULES.md 2.13; src/tuner/camera/globeMap.ts `lowered`, `standAt`): its continents worn down
// towards it as the Earth's are, its ranges kept, its coasts where they were; its low land low on the finer levels too; a mouth's shape kept to its river.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CHANNELS, faceWay, globeSteps, levelSize, lowered, mapAt, standAt, STANDS, TILE, TILE_SIDE, tileOf, tileSetup, type V3 } from '../src/tuner/camera/globeMap.ts';
import { PLAINS } from '../src/tuner/camera/coasts.ts';
import { TILE_FS } from '../src/tuner/camera/tileGlsl.ts';
import { reliefOf, ridgeOver, SHORE_BANK, SHORE_RISE } from '../src/tuner/camera/valleys.ts';

/** Ways all over a sphere, evenly (a spiral). */
const ways = (n: number): V3[] =>
  Array.from({ length: n }, (_, k) => {
    const z = 1 - (2 * (k + 0.5)) / n;
    const a = k * Math.PI * (3 - Math.sqrt(5));
    const r = Math.sqrt(1 - z * z);
    return [r * Math.cos(a), z, r * Math.sin(a)];
  });
const made = new Map<string, ReturnType<typeof globeSteps>>();
const world = (seed: number, size = 32, tuning: Parameters<typeof globeSteps>[5] = {}) => {
  const id = `${seed}/${size}/${JSON.stringify(tuning)}`;
  if (!made.has(id)) {
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    made.set(id, globeSteps(env, seed, system.planet, system.star.age, size, tuning));
  }
  return made.get(id)!;
};
/** A cell's share of its cube's face on the sphere. */
const areaOf = (c: number, size: number) => {
  const q = c % (size * size);
  const [x, y] = [(2 * ((q % size) + 0.5)) / size - 1, (2 * (Math.floor(q / size) + 0.5)) / size - 1];
  return 1 / (1 + x * x + y * y) ** 1.5;
};
/** A world's land: its mean height (m), and how much of it stands over so many metres. */
function landOf(seed: number, over: number[]) {
  const { map } = world(seed);
  let [sum, all] = [0, 0];
  const shares = over.map(() => 0);
  for (let c = 0; c < map.size ** 2 * 6; c++) {
    const h = map.cells[c * CHANNELS]!;
    if (h <= 0) continue;
    const a = areaOf(c, map.size);
    [sum, all] = [sum + a * h, all + a];
    over.forEach((m, k) => h > m && (shares[k] = shares[k]! + a));
  }
  return { mean: sum / all, shares: shares.map((s) => s / all) };
}

describe('how high the land stands', () => {
  it('comes down towards its sea: never raised, never under it, never a step, higher land always higher', () => {
    for (const inside of [300, 700, 1750, 3300, 4300])
      for (const to of [80, 200, 400, 900, 2200]) {
        let was = 0;
        for (let h = 1; h < 9000; h += 1) {
          const now = lowered(h, inside, to);
          if (now > h + 1e-9 || now <= was || now - was > 4) expect.fail(`${inside} to ${to}, at ${h} m: ${was} then ${now}`);
          was = now;
        }
      }
    // Where its insides stand no higher than that already, and under its sea, as it is.
    expect(lowered(820, 350, 400)).toBe(820);
    expect(lowered(-3100, 1750, 400)).toBe(-3100);
    expect(lowered(0, 1750, 400)).toBe(0);
  });

  it('brings its continents’ insides down to where they stand, and keeps what stands on them: its ranges as high over them, the highest over the sea itself', () => {
    const [inside, to] = [1750, 400];
    expect(lowered(inside, inside, to)).toBeGreaterThan(to);
    expect(lowered(inside, inside, to)).toBeLessThan(to + 60);
    // (Hills and low ranges on them, as high over them.)
    expect(lowered(inside + 900, inside, to) - to).toBeCloseTo(900, 0);
    // (What pushes the great ranges up still does: their tops as high over the sea as they were.)
    expect(lowered(inside + STANDS.ranges[1], inside, to)).toBeCloseTo(inside + STANDS.ranges[1], 6);
    expect(lowered(inside + 5000, inside, to)).toBeCloseTo(inside + 5000, 6);
    // (Its coast's slope gentler, never flat.)
    expect(lowered(100, inside, to)).toBeGreaterThan(25);
    expect(lowered(100, inside, to)).toBeLessThan(60);
  });

  it('stands them in plateaus and lowlands, each world’s own: two thirds of them between half and twice the same height', () => {
    const at = (seed: number) => ways(6000).map((d) => standAt(d, seed, 6371));
    const heights = at(3000);
    const sorted = heights.slice().sort((a, b) => a - b);
    expect(sorted[3000]!).toBeGreaterThan(0.75 * STANDS.most);
    expect(sorted[3000]!).toBeLessThan(1.35 * STANDS.most);
    const between = heights.filter((h) => h > STANDS.most / 2.3 && h < STANDS.most * 2.3).length / heights.length;
    expect(between).toBeGreaterThan(0.55);
    expect(between).toBeLessThan(0.85);
    expect(sorted.at(-1)!).toBeGreaterThan(1200);
    // (Another world's elsewhere.)
    const other = at(471);
    const mean = (v: number[]) => v.reduce((s, x) => s + x, 0) / v.length;
    const [a, b] = [heights.map(Math.log), other.map(Math.log)];
    const [ma, mb] = [mean(a), mean(b)];
    const together = mean(a.map((v, k) => (v - ma) * (b[k]! - mb))) / Math.sqrt(mean(a.map((v) => (v - ma) ** 2)) * mean(b.map((v) => (v - mb) ** 2)));
    expect(Math.abs(together)).toBeLessThan(0.35);
    // (Over 100 km, a slope no one sees.)
    for (const d of ways(400)) {
      const e: V3 = [d[0] + 100 / 6371, d[1], d[2]];
      expect(Math.abs(standAt(e, 3000, 6371) / standAt(d, 3000, 6371) - 1)).toBeLessThan(0.35);
    }
  });

  it('gives worlds like the Earth the Earth’s land: some 660 m high on the whole, over half of it under 500, a twentieth over 2,000', { timeout: 60_000 }, () => {
    // (Worlds with plates whose sea would stand 600 to 3,000 m down their continents' sides. The Earth's, its ice aside, at 1,421 places: 59 % under
    // 500 m, 20 % over 1,000, 5.2 % over 2,000. Theirs stood 1,200 to 2,300 m high, half of it over 1,000.)
    const seeds = [18, 28, 78, 94, 157, 368, 471, 508, 704, 3000];
    const all = seeds.map((s) => landOf(s, [500, 1000, 2000]));
    const mean = all.reduce((s, l) => s + l.mean, 0) / all.length;
    expect(mean).toBeGreaterThan(500);
    expect(mean).toBeLessThan(820);
    all.forEach((l, k) => {
      expect(l.mean, String(seeds[k])).toBeGreaterThan(300);
      expect(l.mean, String(seeds[k])).toBeLessThan(1150);
    });
    const share = (k: number) => all.reduce((s, l) => s + l.shares[k]!, 0) / all.length;
    expect(share(0)).toBeGreaterThan(0.3);
    expect(share(0)).toBeLessThan(0.52);
    expect(share(1)).toBeLessThan(0.28);
    expect(share(2)).toBeGreaterThan(0.015);
    expect(share(2)).toBeLessThan(0.1);
  });

  it('moves no coast where its seas stand as they do on the whole, nor its volcanoes, nor a world of one crust', { timeout: 60_000 }, () => {
    for (const seed of [3000, 471, 78, 261]) {
      // (Its seas' long phases flood its low land or bare its shelves; its sea's floor is its coasts' own: 2.14, terrainCoasts.test.ts.)
      const { steps } = world(seed, 32, { longSea: 'level' });
      let off = 0;
      for (let c = 0; c < steps.raw.length; c++) {
        const [was, now] = [steps.asMade[c]! - steps.level, steps.raw[c]! - steps.level];
        // (What was over its sea is still.)
        expect(now > 0, `${seed} ${c}`).toBe(was > 0);
        if (was <= 0) continue;
        expect(steps.worn[c]!, `${seed} ${c}`).toBeGreaterThanOrEqual(0);
        expect(Math.abs(was - steps.worn[c]! - steps.cut[c]! - now), `${seed} ${c}`).toBeLessThan(0.01);
        // (Its volcanoes as high as they were built, over the land they stand on; by its shores, their feet in its coast's own plain.)
        if (steps.rose[c]! > 0) expect(now, `${seed} ${c}`).toBeGreaterThanOrEqual(steps.rose[c]! * (was > steps.rose[c]! ? 1 : 0) - PLAINS.high);
        off = Math.max(off, steps.worn[c]!);
      }
      // (261's sea stands high on its continents: hardly anything to wear.)
      if (seed === 261) expect(off).toBeLessThan(400);
      else expect(off).toBeGreaterThan(400);
    }
    const dead = world(89);
    expect(dead.steps.plates.length).toBe(0);
    expect(dead.steps.worn.some((v) => v > 0)).toBe(false);
    expect(dead.plan.inside).toBe(0);
  });

  it('keeps its low land low on its finer levels: its ridges no further over it than it is over its sea, a low bank along its shores', { timeout: 60_000 }, () => {
    expect(ridgeOver(0, 900)).toBe(reliefOf(0) / 2);
    expect(ridgeOver(1, 3000)).toBe(reliefOf(1) / 2);
    expect(ridgeOver(0, 40)).toBe(40 + SHORE_BANK);
    // (Its bank rises with it from its shore, never a step there: its coasts ran along its cells in teeth, 2026-12-12.)
    expect(ridgeOver(0, 0.1)).toBeCloseTo(0.1 + 0.1 * SHORE_RISE, 9);
    for (let h = 0; h < 200; h += 0.1) expect(ridgeOver(0, h + 0.1) - ridgeOver(0, h)).toBeLessThan(0.1 * (1 + SHORE_RISE) + 1e-9);
    for (const under of [0, -5, -900]) expect(ridgeOver(1, under)).toBe(0);
    // On a tile's cells where its first level is 30 to 120 m high: some tens of metres more on the whole, not 150.
    const { map, plan } = world(3000, 96);
    let [sum, count] = [0, 0];
    const T = levelSize(3) / TILE;
    for (const d of ways(4000)) {
      const h = mapAt(map.cells, map.size, d)[0]!;
      if (h < 30 || h > 120 || count > 12_000) continue;
      const face = [0, 1, 2, 3, 4, 5].find((f) => {
        const m = faceWay(f, 0.5, 0.5);
        return m[0] * d[0] + m[1] * d[1] + m[2] * d[2] >= Math.max(...d.map(Math.abs)) - 1e-12;
      })!;
      const axis = Math.max(...d.map(Math.abs));
      const on = (way: V3) => (way[0] * d[0] + way[1] * d[1] + way[2] * d[2]) / axis;
      const [s0, t0] = [faceWay(face, 1, 0.5), faceWay(face, 0.5, 1)].map((w) => on([w[0] * Math.SQRT2, w[1] * Math.SQRT2, w[2] * Math.SQRT2]) - 1) as [number, number];
      const [gi, gj] = [Math.floor(((s0 + 1) / 2) * T), Math.floor(((t0 + 1) / 2) * T)];
      if (gi < 0 || gj < 0 || gi >= T || gj >= T) continue;
      const tile = tileOf(plan, map, { level: 3, face, i: gi, j: gj });
      for (let b = 1; b <= TILE; b += 7)
        for (let a = 1; a <= TILE; a += 7) {
          const first = mapAt(map.cells, map.size, faceWay(face, (gi * TILE - 1 + a + 0.5) / levelSize(3), (gj * TILE - 1 + b + 0.5) / levelSize(3)))[0]!;
          if (first < 30 || first > 120) continue;
          sum += tile[(b * TILE_SIDE + a) * CHANNELS]! - first;
          count++;
        }
    }
    expect(count).toBeGreaterThan(500);
    expect(sum / count).toBeGreaterThan(-20);
    expect(sum / count).toBeLessThan(60);
  });

  it('gives each of its rivers’ mouths a way of its own, even where its sea is too shallow for a shore', { timeout: 60_000 }, () => {
    // (Without one, a funnel's shape held everywhere at once: the low land of whole tiles drowned in squares, 2026-12-12.)
    let shallow = 0;
    for (const seed of [471, 3000]) {
      const { map, plan } = world(seed, 96);
      const seen = new Set<number>();
      for (let face = 0; face < 6; face++)
        for (let j = 0; j < levelSize(1) / TILE; j += 2)
          for (let i = 0; i < levelSize(1) / TILE; i += 2)
            for (const m of tileSetup(plan, map, { level: 1, face, i, j }).mouths) {
              if (seen.has(m.cell)) continue;
              seen.add(m.cell);
              for (const v of [m.way, m.across]) expect(Math.hypot(...v), `${seed} ${m.cell}`).toBeCloseTo(1, 6);
              expect(Math.abs(m.way[0] * m.at[0] + m.way[1] * m.at[1] + m.way[2] * m.at[2]), `${seed} ${m.cell}`).toBeLessThan(1e-6);
              if (mapAt(map.cells, map.size, m.at)[0]! > 1) shallow++;
            }
      expect(seen.size).toBeGreaterThan(400);
    }
    // (Such seas there are.)
    expect(shallow).toBeGreaterThan(5);
  });

  it('is the same on the graphics card, by the same numbers', () => {
    expect(TILE_FS).toContain('float h = standsAt(raw - u_level, lift, E.w, F.xyz) - lift;');
    expect(TILE_FS).toContain(`smooth_(${STANDS.ranges[0]}.0, ${STANDS.ranges[1]}.0, e)`);
    expect(TILE_FS).toContain(`float w = ${STANDS.round} * inside;`);
    expect(TILE_FS).toContain(`min(${SHORE_BANK}.0, ${SHORE_RISE}.0 * h) + h`);
    // (A cell never under 0 at a cube's corner: one read there was nothing.)
    expect(TILE_FS).toContain('clamp(ivec2(floor(st * float(size))), ivec2(0), ivec2(size - 1))');
  });
});
