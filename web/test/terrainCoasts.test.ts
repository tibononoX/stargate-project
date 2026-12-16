// A world's coasts, each from what its plates do there (docs/terrain/2.14-coasts.md; src/tuner/camera/coasts.ts, globeMap.ts `standsAt`): its ocean's floor
// by its age, its crust thinning out and never a wall, its shelves filled by what its land sends down, its sea holding its water; its shores as they are
// drawn (relief.ts `shored`), and where its finer levels have its sea; the same on the graphics card.
import { seededPlanet, starSystem, waterLayer } from '@stargate/shared';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { BRINK, building, doing, drowned, edgeAt, filled, floorDepth, OLDEST, plainAt, PLAINS, seaAt, SEA_GLSL, SHELVES, STRAYS, thinned, trench, WATERS, wearing } from '../src/tuner/camera/coasts.ts';
import { CHANNELS, globeSteps, levelSize, neighboursOf, smallFacts, TILE, TILE_SIDE, tileOf, WET, faceWay, type V3 } from '../src/tuner/camera/globeMap.ts';
import { BEACH, BY_SEA, BY_SEA_GLSL, bumped, hilled, reliefMean, rolled, shored } from '../src/tuner/camera/relief.ts';
import { DIPS, LAND_AT_GLSL, TERRAIN_VS } from '../src/tuner/camera/terrainGlsl.ts';
import { TILE_FS } from '../src/tuner/camera/tileGlsl.ts';

type Tuning = Parameters<typeof globeSteps>[5];
const made = new Map<string, ReturnType<typeof globeSteps>>();
const world = (seed: number, size = 48, tuning: Tuning = {}) => {
  const id = `${seed}/${size}/${JSON.stringify(tuning)}`;
  if (!made.has(id)) {
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    made.set(id, globeSteps(env, seed, system.planet, system.star.age, size, tuning));
  }
  return made.get(id)!;
};
const areaOf = (c: number, size: number) => {
  const q = c % (size * size);
  const [x, y] = [(2 * ((q % size) + 0.5)) / size - 1, (2 * (Math.floor(q / size) + 0.5)) / size - 1];
  return 1 / (1 + x * x + y * y) ** 1.5;
};
const wayOf = (c: number, size: number): V3 => faceWay(Math.floor(c / size / size), ((c % size) + 0.5) / size, ((Math.floor(c / size) % size) + 0.5) / size);
const median = (v: number[]) => v.slice().sort((a, b) => a - b)[v.length >> 1]!;

/** A GLSL function of plain numbers as JavaScript, run as it is written: the card's own arithmetic, in doubles. */
function glsl(source: string, names: readonly string[]): Record<string, (...a: never[]) => number> {
  const bodies = names.map((name) => {
    const at = source.search(new RegExp(`float ${name}\\(`));
    if (at < 0) throw new Error(`no ${name}`);
    let [end, deep] = [source.indexOf('{', at), 0];
    for (; end < source.length; end++) if (source[end] === '{') deep++;
      else if (source[end] === '}' && --deep === 0) break;
    return source
      .slice(at, end + 1)
      .replace(/^float (\w+)\(([^)]*)\)/, (_, n: string, p: string) => `function ${n}(${p.replace(/\b(float|vec3|vec4) /g, '')})`)
      .replace(/\bfloat (\w+) =/g, 'let $1 =');
  });
  const lib = `const { abs, exp, min, max, pow, sqrt } = Math; const mix = (a, b, t) => a + (b - a) * t;
    const smoothstep = (a, b, v) => { const t = min(1, max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t); }; const smooth_ = smoothstep; const u_standing = { w: u_scale };`;
  return new Function('u_scale', `${lib}\n${bodies.join('\n')}\nreturn { ${names.join(', ')} };`)(1) as never;
}

describe('a world’s coasts', () => {
  it('sinks its ocean’s floor as it ages from its ridge: 2,500 m there, fast at first, towards 6,400', () => {
    expect(floorDepth(0)).toBe(2500);
    for (let age = 0; age < 300; age += 0.5) expect(floorDepth(age + 0.5)).toBeGreaterThan(floorDepth(age));
    // (Parsons and Sclater's two laws meet where the second takes over.)
    for (let age = 0; age < 300; age += 0.1) expect(floorDepth(age + 0.1) - floorDepth(age)).toBeLessThan(120);
    expect(floorDepth(80)).toBeGreaterThan(5300);
    expect(floorDepth(OLDEST)).toBeLessThan(6400);
  });

  it('thins a continent’s crust out towards an ocean, never in a wall: long where they part, cut short where they slide by', () => {
    for (let push = -1; push <= 1; push += 0.05) {
      expect(doing(push).reduce((s, v) => s + v, 0)).toBeCloseTo(1, 9);
      expect(thinned(700, push, 0)).toBe(1);
      expect(thinned(-300, push, 0)).toBe(0);
      for (let into = -300; into < 700; into += 1) {
        const step = thinned(into + 1, push, 0) - thinned(into, push, 0);
        expect(step).toBeGreaterThanOrEqual(0);
        // (Some 4,000 m of it at most in 33 km: no steeper than the steepest edges there are.)
        expect(step).toBeLessThan(0.031);
      }
    }
    const [parting, sliding, diving] = [-1, 0, 1].map((p) => edgeAt(p));
    expect(parting![1]).toBeGreaterThan(2 * sliding![1]);
    // (Where an ocean's plate dives, the coast stands behind its trench, its edge never straying over it; elsewhere it strays by its old weaknesses.)
    expect(diving![0]).toBeGreaterThan(50);
    expect(thinned(70, 1, 0.2)).toBe(thinned(70, 1, 0));
    expect(thinned(0, 0, 0.1)).toBe(thinned(0.1 * STRAYS, 0, 0));
    expect(trench(0)).toBe(1);
    expect(trench(-80)).toBeLessThan(trench(80));
  });

  it('fills that edge: a shelf to its brink, then down its front, never deeper than its floor, never a step', () => {
    for (const fill of [0, 80, 600, 2500])
      for (const brink of [28, 70, 130, 370])
        for (const steeper of [1.5, 4, 12])
          for (const scale of [0.4, 1, 1.4]) {
            let was = 0;
            for (let deep = 1; deep < 12_000; deep += 1) {
              const now = drowned(deep, fill, brink, steeper, scale);
              if (now < was - 1e-9 || now > scale * deep + 1e-6) expect.fail(`${[fill, brink, steeper, scale]} at ${deep}: ${was} then ${now}`);
              if (now - was > Math.max(1.5 * scale, steeper) + 12) expect.fail(`a step of ${now - was} at ${deep}`);
              // (Its shelf no deeper than its brink, as far as its edge is filled; its floor its own once past it.)
              if (deep <= fill && now > brink) expect.fail(`a shelf ${now} m deep, its brink at ${brink}`);
              was = now;
            }
            expect(was).toBeCloseTo(scale * 11_999, 6);
          }
  });

  it('makes a shelf the wider the more its land sends down, the longer it has had, the gentler its edge', () => {
    const wide = (steep: number, mud: number) => filled(steep, mud) / steep;
    expect(wide(0.02, 4)).toBeGreaterThan(1.9 * wide(0.02, 1));
    expect(wide(0.02, 4)).toBeLessThan(2.1 * wide(0.02, 1));
    expect(wide(0.08, 1)).toBeLessThan(0.6 * wide(0.02, 1));
    // As long as its ocean has been open, 150 Myr at most; a plate that dives carries off what comes down to it; far from any edge, all it has.
    expect(building(90, 60, -1)).toBe(90);
    expect(building(400, 60, -1)).toBe(SHELVES.oldest);
    expect(building(90, 60, 1)).toBe(SHELVES.trenched);
    expect(building(90, 60, 0)).toBe(SHELVES.slid);
    expect(building(90, 900, 1)).toBe(90);
    // Its land wears as the Earth's at the Earth's warmth and rain, faster where it is hot and wet.
    expect(wearing(15, 1)).toBe(1);
    expect(wearing(28, 2)).toBeGreaterThan(2);
    expect(wearing(-20, 0.2)).toBeLessThan(0.1);
  });

  it('lays a low plain behind a well filled coast: its land’s order kept, its shore where it was, as it was well inland', () => {
    let was = 0;
    for (let h = 0.5; h < 3000; h += 0.5) {
      const now = plainAt(h, 5000);
      expect(now).toBeGreaterThan(was);
      expect(now).toBeLessThanOrEqual(h);
      was = now;
    }
    expect(plainAt(10, 5000)).toBeLessThan(3);
    expect(plainAt(2000, 5000)).toBeGreaterThan(2000 - PLAINS.high);
    expect(plainAt(10, 0)).toBe(10);
  });
});

describe('the worlds’ seas', () => {
  const EARTHLY = [3000, 471, 339, 78, 18];

  it('hold their water, and none of their land is a ridge of their ocean’s floor', { timeout: 120_000 }, () => {
    for (const seed of EARTHLY) {
      const env = seededPlanet(seed);
      const { planet } = starSystem(env, seed);
      const { map, steps } = world(seed);
      const given = waterLayer(env, seed, planet.regime, planet.gravity);
      let [held, all, land, ocean] = [0, 0, 0, 0];
      for (let c = 0; c < map.size ** 2 * 6; c++) {
        const [a, h] = [areaOf(c, map.size), steps.raw[c]! - steps.level];
        all += a;
        held += a * Math.max(0, -h);
        if (h <= 0) continue;
        land += a;
        // (An ocean's crust, no volcano on it.)
        if (steps.crust[c]! < 0.5 && steps.rose[c]! < 200) ocean += a;
      }
      expect(held / all / 1000 / given, `${seed}`).toBeGreaterThan(0.93);
      expect(held / all / 1000 / given, `${seed}`).toBeLessThan(1.07);
      expect(ocean / land, `${seed}`).toBeLessThan(0.05);
    }
  });

  it('go shallow off a coast left alone, and fall off at once where a plate dives under it', { timeout: 120_000 }, () => {
    const by: Record<'quiet' | 'dives', [near: number[], far: number[]]> = { quiet: [[], []], dives: [[], []] };
    for (const seed of EARTHLY) {
      const { map, steps, plan } = world(seed, 96);
      const n = map.size ** 2 * 6;
      const near = neighboursOf(map.size);
      const facts = smallFacts(plan);
      const { ocean } = steps.water;
      const around = (c: number) => Array.from(near.subarray(c * 8, c * 8 + 8)).filter((b) => b >= 0);
      for (let c = 0; c < n; c += 3) {
        if (ocean[c] || !around(c).some((b) => ocean[b])) continue;
        const f = facts.placeAt(wayOf(c, map.size));
        const kind = f.edge > 500 ? 'quiet' : f.push > 0.35 && f.edge < 200 && f.meet === 2 ? 'dives' : null;
        if (!kind) continue;
        // (Its first cell of sea, some 30 km out, and one past it.)
        const first = around(c).find((b) => ocean[b])!;
        const second = around(first).find((b) => ocean[b] && !around(b).some((x) => !ocean[x]));
        by[kind][0].push(-map.cells[first * CHANNELS]!);
        if (second !== undefined) by[kind][1].push(-map.cells[second * CHANNELS]!);
      }
    }
    expect(by.quiet[0].length).toBeGreaterThan(300);
    expect(by.dives[0].length).toBeGreaterThan(40);
    expect(median(by.quiet[0])).toBeLessThan(150);
    expect(median(by.dives[0])).toBeGreaterThan(5 * median(by.quiet[0]));
    expect(median(by.dives[1])).toBeGreaterThan(1500);
    expect(median(by.quiet[1])).toBeLessThan(0.5 * median(by.dives[1]));
    // (Both kinds there are: quiet coasts deep at once, others shallow far out.)
    expect(by.quiet[0].some((d) => d > 600)).toBe(true);
    expect(by.quiet[1].some((d) => d < 60)).toBe(true);
  });

  it('flood its continents’ low middles in a high phase, shallow, and bare the inner part of its shelves in a low one', { timeout: 120_000 }, () => {
    for (const seed of [3000, 471]) {
      const [high, level, low] = (['high', 'level', 'low'] as const).map((longSea) => world(seed, 48, { longSea }));
      const over = (w: typeof high, c: number) => w!.steps.raw[c]! - w!.steps.level;
      let [flooded, deep, bared] = [0, 0, 0];
      for (let c = 0; c < level!.map.size ** 2 * 6; c++) {
        const [h, m, l] = [over(high, c), over(level, c), over(low, c)];
        // (What a higher sea leaves dry is dry under a lower one.)
        if (h > 0) expect(m, `${seed} ${c}`).toBeGreaterThan(0);
        if (m > 0) expect(l, `${seed} ${c}`).toBeGreaterThan(0);
        if (m > 0 && h <= 0) [flooded, deep] = [flooded + 1, Math.max(deep, -h)];
        if (l > 0 && m <= 0) bared++;
      }
      expect(flooded, `${seed}`).toBeGreaterThan(100);
      expect(deep, `${seed}`).toBeLessThanOrEqual(level!.map.history.seaFall + BRINK.ice + 400);
      expect(bared, `${seed}`).toBeGreaterThan(20);
    }
  });

  it('are each world’s own: two worlds’ crust in no common pattern', { timeout: 60_000 }, () => {
    // (Worlds of one crust, its swells alone: the same noise, at the same place, gave them all the same bays, 2026-12-12.)
    const [a, b] = [89, 161].map((seed) => Array.from(world(seed).steps.asMade));
    const mean = (v: number[]) => v.reduce((s, x) => s + x, 0) / v.length;
    const [ma, mb] = [mean(a!), mean(b!)];
    const together = mean(a!.map((v, k) => (v - ma) * (b![k]! - mb))) / Math.sqrt(mean(a!.map((v) => (v - ma) ** 2)) * mean(b!.map((v) => (v - mb) ** 2)));
    expect(Math.abs(together)).toBeLessThan(0.3);
  });

  it('lie wherever their finer levels’ land goes under them by their coasts, never cut square along the first level’s cells', { timeout: 120_000 }, () => {
    const { map, plan, steps } = world(78, 96);
    const size = map.size;
    const near = neighboursOf(size);
    const coasts = Array.from({ length: size ** 2 * 6 }, (_, c) => c).filter((c) => !steps.water.ocean[c] && near.subarray(c * 8, c * 8 + 8).some((b) => b >= 0 && steps.water.ocean[b]));
    let [under, dry] = [0, 0];
    for (let k = 0; k < coasts.length; k += Math.floor(coasts.length / 60)) {
      const c = coasts[k]!;
      const G = levelSize(2);
      const [f, j, i] = [Math.floor(c / size / size), Math.floor(c / size) % size, c % size];
      const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
      const land = tileOf(plan, map, { level: 2, face: f, i: Math.floor(((i + 0.5) / size) * (G / TILE)), j: Math.floor(((j + 0.5) / size) * (G / TILE)) }, water);
      for (let x = 0; x < TILE_SIDE * TILE_SIDE; x++) {
        if (land[x * CHANNELS]! >= 0) continue;
        under++;
        if (water[x * WET]! < -1) dry++;
      }
    }
    expect(under).toBeGreaterThan(50_000);
    // (Marked no further in than its first level's own coast, 1.9 % of it was painted as land, whole bays of it: 2026-12-12.)
    expect(dry / under).toBeLessThan(0.002);
  });
});

describe('their shores as they are drawn', () => {
  it('have hardly any of their land’s hills at their sea’s level, and no land raised out of their shelves nor sunk under their sea', () => {
    for (const f of [rolled, hilled, bumped]) {
      expect(f(0)).toBe(0);
      expect(f(5000)).toBe(1);
      expect(f(-5000)).toBe(1);
      expect(f(-30)).toBeLessThan(0.01);
    }
    for (const mid of [-600, -200, 0, 200, 600])
      for (const up of [0, 0.5, 1])
        for (const about of [-1, -0.5, 0, 0.5, 1]) {
          const mean = reliefMean(up);
          const relief = mean + about * (90 + 1000 * up);
          let was = NaN;
          for (let over = -5000; over < 3000; over += 2) {
            const h = over + shored(over, mid, relief, mean);
            // (From some tens of metres down nothing of it reaches the surface, from some tens up none is under it.)
            if (over < -60 ? h >= 0 : over > BY_SEA.fades[0] && h <= 0) expect.fail(`${[mid, up, about]}: at ${over}, ${h}`);
            // (Never a step: a great range's foot climbs at once from its shore, as all its relief comes in.)
            const climbs = (1 + (BY_SEA.shore * Math.abs(relief - mean)) / BY_SEA.fades[1]) * (1 + Math.abs(relief) / BY_SEA.hills + Math.abs(mid) / BY_SEA.rolls + BEACH.face / BEACH.by);
            if (Math.abs(h - was) > 2 * climbs + BEACH.high) expect.fail(`${[mid, up, about]}: a step at ${over}, ${was} then ${h}`);
            was = h;
          }
        }
  });

  it('come out of the water in some tens of metres on the flattest coast, and are over one’s head some hundreds of metres out', () => {
    // (Its map 2 m higher a kilometre inland, no hills.)
    const at = (metres: number) => 0.002 * metres + shored(0.002 * metres, 0, 0, 0);
    expect(at(40)).toBeGreaterThan(0.7);
    expect(at(-400)).toBeLessThan(-2);
    expect(at(-20)).toBeGreaterThan(-0.3);
    // (Well inland as it was: no land raised by its beaches.)
    expect(at(30_000)).toBeCloseTo(60, 9);
    for (let m = -3000; m < 30_000; m += 5) expect(at(m + 5)).toBeGreaterThan(at(m));
  });

  it('are the same on the graphics card, by the same numbers', () => {
    const land = glsl(BY_SEA_GLSL, ['bySea_', 'rolled', 'hilled', 'bumped', 'shored']) as unknown as Record<string, (...a: number[]) => number>;
    for (let over = -4000; over < 2000; over += 3.7) {
      for (const [name, f] of [['rolled', rolled], ['hilled', hilled], ['bumped', bumped]] as const) expect(land[name]!(over)).toBeCloseTo(f(over), 9);
      for (const [mid, relief, mean] of [[-300, 20, 60], [250, 900, 1400], [0, -250, 30], [-90, 1900, 700]] as const) expect(land.shored!(over, mid, relief, mean)).toBeCloseTo(shored(over, mid, relief, mean), 6);
    }
    // (Its maker's land: both its parts by it; a coarse piece's points a little under its sea where its ground is.)
    expect(LAND_AT_GLSL).toContain('banks.x + shored(over, midHere(own, g) * banks.y, hills.x, hills.y)');
    expect(LAND_AT_GLSL).toContain('bumped(over) * banks.w * even_ * (u_fine +');
    expect(LAND_AT_GLSL).toContain(`return max(h, wet.y - ${DIPS.by} * max(0.0, px - ${DIPS.from}.0));`);
    // (But drawn at its sea's surface: under it, the deep sea had more air before it than its coasts, seen from space. A hollow lower than its sea as it lies.)
    expect(TERRAIN_VS('')).toContain('vec3 rel = a_from.xyz + R_ * off + (h < u_terrain.y - dips - 0.01 ? h : max(h, u_terrain.y)) * d;');
    expect(TERRAIN_VS('')).toContain('v_at = vec3(p.x, h, p.y);');
    const tile = glsl(TILE_FS, ['drowned', 'plainAt']) as unknown as { drowned: (d: number, s: { x: number; y: number; z: number }) => number; plainAt: (h: number, f: number) => number };
    for (const [x, y, z] of [[0, 130, 4], [300, 130, 2], [2200, 70, 6], [900, 28, 12]] as const)
      for (let d = 0.5; d < 6500; d += 13) {
        expect(tile.drowned(d, { x, y, z })).toBeCloseTo(drowned(d, x, y, z, 1), 6);
        expect(tile.plainAt(d, x)).toBeCloseTo(plainAt(d, x), 9);
      }
  });

  it('have their own sun on foot too', () => {
    // (None was given to the land there: its sea and its shores were lit as by a sun on the horizon at any hour, 2026-12-12.)
    const sky = readFileSync(new URL('../src/tuner/camera/glSky360.ts', import.meta.url), 'utf8');
    const onFoot = sky.slice(sky.indexOf('if (!aloft) {'), sky.indexOf('const { globe, high, y } = aloft;'));
    // (Its air and its light too, since the land is lit by them pixel by pixel (docs/real-sky-plan/05 phase 3): airAndLight sets its sun.)
    expect(onFoot).toContain('this.setTables(now.globe);');
    expect(onFoot).toContain('this.airAndLight(u, now.globe, now.high, this.adapt);');
    expect(sky).toContain('  private airAndLight(u: Made[\'u\'], globe: GlobeNow, high: number, adapt: number) {\n    const gl = this.gl;\n    if (u.u_sunAt) gl.uniform3fv(u.u_sunAt, globe.sun);');
  });

  it('are painted by how deep they are: pale sand, turquoise, green, then the deep’s dark blue, on the card too', () => {
    expect(seaAt(-3000)).toEqual([...WATERS.deep]);
    const [sand, shallow, shelf] = [seaAt(0), seaAt(-8), seaAt(-90)];
    expect(sand[0]).toBeGreaterThan(0.3);
    // (Its red goes first.)
    expect(shallow[0]).toBeLessThan(0.15);
    expect(shallow[1]).toBeGreaterThan(2 * WATERS.deep[1]);
    expect(shelf[1]).toBeGreaterThan(1.5 * WATERS.deep[1]);
    const light = (c: readonly number[]) => 0.21 * c[0]! + 0.72 * c[1]! + 0.07 * c[2]!;
    for (let d = 0; d < 400; d += 1) expect(light(seaAt(-d - 1))).toBeLessThanOrEqual(light(seaAt(-d)) + 1e-12);
    for (const v of [...WATERS.deep, ...WATERS.shelf, ...WATERS.floor, ...WATERS.fades, WATERS.from, WATERS.to, WATERS.film]) expect(SEA_GLSL).toContain(String(v));
  });
});
