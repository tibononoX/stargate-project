// The clouds that rise as sprites (lib/heaps.ts), the lenses' field (lib/cloudCells.ts), and the decks' shaders that
// draw them (lib/glDecks.ts): how they look is seen in the scene viewer.
import { readFileSync, readdirSync } from 'node:fs';
import { ATMOSPHERE_PRESETS, deriveEnvironment, planetBody, seededPlanet, weatherAt, type Environment, type WeatherKind } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { GRID, LENS_SIZE, lensCells, lensThickness } from '../src/lib/cloudCells.ts';
import { buildOf, builtOf, cellHash, gathered, grownOf, HEAP_CELLS, HEAP_FLOATS, heapFields, heapLobes, heapSprites, towerLobes, toweringOf, towerOf, TOWERS, type HeapView, type Tower } from '../src/lib/heaps.ts';
import { decksOf, type Convection } from '../src/lib/skyDecks.ts';
import { ACROSS, UP } from '../src/lib/skyProjection.ts';

const plains: Environment = { ...deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' }), biome: 'plains', atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.5 } };
const view: HeapView = { vw: 1920, horizon: 560, width: 1920, across: ACROSS, up: UP };
const rising = (kind: WeatherKind, env = plains) => decksOf(weatherAt(env, 1, 0, kind), env, 1).convection;
const read = (raw: Float32Array) =>
  Array.from({ length: raw.length / HEAP_FLOATS }, (_, n) => {
    const [x, y, half, height, seed, tall, dist, bearing, thick, below, lean, anvil, , falls, ground, shows] = raw.slice(n * HEAP_FLOATS, (n + 1) * HEAP_FLOATS);
    return { x: x!, y: y!, half: half!, height: height!, seed: seed!, tall: tall!, dist: dist!, bearing: bearing!, thick: thick!, below: below!, lean: lean!, anvil: anvil!, falls: falls!, ground: ground!, shows: shows! };
  });
const sprites = (kind: WeatherKind, env = plains, offset: [number, number] = [1234, 567]) => read(heapSprites(rising(kind, env), offset, view));

describe('the clouds that rise, as sprites', () => {
  it('are as many as the weather lets form: none in a clear sky, more when scattered than with few', () => {
    expect(sprites('clear')).toHaveLength(0);
    const few = sprites('few').length;
    expect(few).toBeGreaterThan(5);
    expect(sprites('scattered').length).toBeGreaterThan(few * 1.5);
  });

  it('stand above the horizon on the screen, far to near, smaller the farther', () => {
    const list = sprites('scattered');
    for (let n = 1; n < list.length; n++) expect(list[n]!.dist).toBeLessThanOrEqual(list[n - 1]!.dist * 1.02);
    for (const s of list) {
      expect(s.y).toBeLessThan(view.horizon);
      // (Or just past its sides: a cloud half in view.)
      expect(s.x).toBeGreaterThan(-view.width / 2);
      expect(s.x).toBeLessThan(1.5 * view.width);
      expect(s.half).toBeGreaterThan(0);
      expect(s.height).toBeGreaterThan(0);
      expect(Number.isFinite(s.seed + s.tall + s.bearing + s.below + s.lean + s.anvil)).toBe(true);
      expect(s.thick).toBeGreaterThan(0);
      expect(s.thick).toBeLessThanOrEqual(1);
    }
    const near = list[list.length - 1]!;
    const far = list[0]!;
    expect(near.half).toBeGreaterThan(far.half);
  });

  it('keep their own shapes: each cell its own seed, no two neighbours alike, nothing repeating', () => {
    // (Seeds below 997: the shader's hash keeps its precision there.)
    const list = sprites('scattered');
    const seeds = new Set(list.map((s) => s.seed));
    expect(seeds.size).toBeGreaterThan(Math.min(list.length, 997) * 0.5);
    for (const s of list) expect(s.seed).toBeLessThan(997);
    expect(cellHash(3, 4, 0)).toBe(cellHash(3, 4, 0));
    expect(cellHash(3, 4, 0)).not.toBe(cellHash(4, 3, 0));
    expect(cellHash(3, 4, 0)).not.toBe(cellHash(3 + GRID, 4, 0));
  });

  it('tower in a storm (taller over their width, an anvil on the tallest), mounds on a fair day', () => {
    const jungle = { ...plains, biome: 'jungle' as const };
    const fair = sprites('scattered');
    const storm = sprites('storm', jungle);
    // How high a cloud stands over the horizon for its distance (km, about), among those seen from the side.
    const tallest = (list: typeof fair) => Math.max(...list.filter((s) => s.below === 0).map((s) => (view.horizon - s.y + s.height) * s.dist));
    expect(Math.max(...fair.map((s) => s.tall))).toBeLessThan(1.6);
    expect(tallest(storm)).toBeGreaterThan(2 * tallest(fair));
    // (An anvil is a part of its own, its underside seen: how high its foot is, below 0.)
    expect(storm.some((s) => s.ground < 0)).toBe(true);
    expect(fair.every((s) => s.ground >= 0 && s.anvil <= 0)).toBe(true);
  });

  it('rain from the deep ones, some of them, down to the ground; none overhead, none from a fair day’s', () => {
    const storm = sprites('storm', { ...plains, biome: 'jungle' });
    const raining = storm.filter((s) => s.falls > 0);
    expect(raining.length).toBeGreaterThan(10);
    expect(raining.length).toBeLessThan(storm.length);
    for (const s of raining) {
      expect(s.falls).toBeLessThanOrEqual(1);
      expect(s.ground).toBeGreaterThan(0);
      expect(s.below).toBeLessThan(1 / 3);
    }
    expect(sprites('scattered').every((s) => s.falls === 0)).toBe(true);
  });

  it('are seen from below high overhead, and drift with the wind', () => {
    const list = sprites('scattered');
    expect(list.some((s) => s.below > 0.3)).toBe(true);
    expect(list.filter((s) => s.y > view.horizon * 0.8).every((s) => s.below === 0)).toBe(true);
    // Carried along: the same clouds a little farther on.
    const moved = heapSprites(rising('scattered'), [1234.5, 567], view);
    expect(moved).not.toEqual(heapSprites(rising('scattered'), [1234, 567], view));
  });
});

describe('what a cloud can be, whatever the weather and the world', () => {
  it('lies flat on a fair day and towers as the weather builds it up, the same where the air is deep', () => {
    expect(toweringOf(rising('scattered'))).toBe(0);
    expect(toweringOf(rising('storm', { ...plains, biome: 'jungle' }))).toBe(1);
    const deep = decksOf(weatherAt(plains, 1, 0, 'scattered'), plains, 1, { scaleHeight: 15 }).convection;
    expect(deep.top).toBeGreaterThan(1.5 * rising('scattered').top);
    expect(toweringOf(deep)).toBe(0);
    for (const own of [0, 0.5, 1]) {
      // As deep as the air would let a small one be: wider, and no deeper than three quarters of that.
      const fair = builtOf(0.8, 2, 0, own);
      expect(fair.width).toBeGreaterThan(0.8);
      expect(fair.whole / fair.width).toBeLessThan(0.75);
      // A tower keeps its height, on a foot broad enough for it; a shallow cloud stays as it is.
      const tower = builtOf(2, 8, 1, own);
      expect(tower.whole).toBeCloseTo(8, 6);
      expect(tower.whole / tower.width).toBeLessThanOrEqual(1.75 + 1e-9);
      expect(builtOf(3, 0.6, 0, own)).toEqual({ width: 3, whole: 0.6 });
    }
  });

  it('is never a pillar in the sky, on any world (the owner: a scene set by hand was good, the real weather’s was not)', () => {
    let skies = 0;
    for (let seed = 1; seed <= 160; seed++) {
      const env = seededPlanet(seed);
      if (env.atmosphere.pressure < 0.05) continue;
      for (const at of [1.7965e12, 1.7965e12 + 9_137_000]) {
        const decks = decksOf(weatherAt(env, seed, at), env, seed, planetBody(env, seed));
        const cv = decks.convection;
        if (cv.share < 0.01) continue;
        skies++;
        const fair = toweringOf(cv) === 0;
        // (A part of a cloud, or a cloud too small to see its parts: never much taller than wide. The tallest of each sky, not an expect for every one.)
        const tallest = read(heapSprites(cv, cv.origin, view, decks.air)).reduce((most, s) => (Number.isNaN(most) || s.tall <= most ? most : s.tall), 0);
        expect(tallest, `${seed} ${env.biome}`).toBeLessThanOrEqual(fair ? 1 : 1.2);
      }
    }
    expect(skies).toBeGreaterThan(60);
  }, 30_000);

  it('goes as the low deck closes under it', () => {
    const whole = read(heapSprites(rising('scattered'), [1234, 567], view));
    const half = read(heapSprites(rising('scattered'), [1234, 567], view, undefined, 0.5));
    expect(Math.max(...half.map((s) => s.shows))).toBeCloseTo(0.5 * Math.max(...whole.map((s) => s.shows)), 2);
    expect(heapSprites(rising('scattered'), [1234, 567], view, undefined, 0)).toHaveLength(0);
  });
});

describe('a fair day’s heap, as a few domes on one base', () => {
  const heap = (seed: number, ratio = 0.5, detail: 0 | 1 | 2 = 2) => heapLobes((k) => cellHash(seed, 11, k), ratio, 0.4, detail);
  const wide = (lobes: ReturnType<typeof heap>) => [Math.min(...lobes.map((l) => l.x - l.w / 2)), Math.max(...lobes.map((l) => l.x + l.w / 2))] as const;

  it('is as high as it is said, on a base about as wide as it is, no part of it a finger', () => {
    for (let seed = 1; seed <= 100; seed++)
      for (const detail of [0, 1, 2] as const) {
        const lobes = heap(seed, 0.5, detail);
        const top = Math.max(...lobes.map((l) => l.y + l.h));
        expect(top, String(seed)).toBeGreaterThan(0.5 * 0.75);
        expect(top, String(seed)).toBeLessThan(0.5 * 1.35);
        const [left, right] = wide(lobes);
        expect(right - left, String(seed)).toBeGreaterThan(0.8);
        expect(right - left, String(seed)).toBeLessThan(1.7);
        for (const l of lobes) expect(l.h / l.w, String(seed)).toBeLessThan(1);
      }
  });

  it('has domes of its own, the tallest anywhere along it, and keeps its parts as it grows', () => {
    const peaks = Array.from({ length: 200 }, (_, i) => heap(i + 1).reduce((a, b) => (b.y + b.h > a.y + a.h ? b : a)).x);
    expect(peaks.filter((x) => x < -0.12).length).toBeGreaterThan(20);
    expect(peaks.filter((x) => x > 0.12).length).toBeGreaterThan(20);
    expect(new Set(Array.from({ length: 60 }, (_, i) => heap(i + 1).length)).size).toBeGreaterThan(2);
    for (let seed = 1; seed <= 40; seed++) {
      const [a, b] = [heap(seed, 0.5), heap(seed, 0.505)];
      expect(b.length).toBe(a.length);
      a.forEach((l, i) => expect(Math.abs(l.x - b[i]!.x) + Math.abs(l.y - b[i]!.y) + Math.abs(l.w - b[i]!.w) + Math.abs(l.h - b[i]!.h), String(seed)).toBeLessThan(0.05));
    }
  });

  it('has fewer parts the smaller it looks', () => {
    const mean = (detail: 0 | 1 | 2) => Array.from({ length: 200 }, (_, i) => heap(i + 1, 0.5, detail).length).reduce((a, b) => a + b, 0) / 200;
    expect(mean(0)).toBeLessThan(5);
    expect(mean(1)).toBeLessThan(15);
    expect(mean(2)).toBeLessThan(38);
  });
});

describe('the clouds that rise, as the weather changes', () => {
  const jungle = { ...plains, biome: 'jungle' as const };
  const [fair, storm] = [rising('few'), rising('storm', jungle)];
  // From a fair sky to a storm's, the air holding still.
  const between = (t: number): Convection => ({ ...storm, cell: fair.cell + (storm.cell - fair.cell) * t, share: fair.share + (storm.share - fair.share) * t, top: fair.top + (storm.top - fair.top) * t, anvil: storm.anvil * t, rain: storm.rain * t });
  // Each cloud by where it stands (a tower's parts all say the tower's own place): how plainly it is seen (a speck far
  // off counts for little).
  const seen = (t: number) => {
    const clouds = new Map<string, number>();
    for (const s of read(heapSprites(between(t), [1234, 567], view))) {
      // (Those well within the view.)
      if (Math.abs(s.bearing) > 0.9) continue;
      const key = `${s.bearing.toFixed(3)}|${s.dist.toFixed(1)}`;
      clouds.set(key, Math.max(clouds.get(key) ?? 0, s.shows * Math.min(1, s.half / 6)));
    }
    return clouds;
  };

  it('stay where they are: none crosses the sky as a storm builds (the owner: towers zooming)', () => {
    // (A few stretches of a change in 600 steps: some ten minutes of weather, a second a step.)
    let born = 0;
    for (const from of [0, 0.22, 0.45, 0.62, 0.8]) {
      let last = seen(from);
      for (let i = 1; i <= 24; i++) {
        const now = seen(from + i / 600);
        // One that wasn't there comes as a faint wisp; one that was is still there, a little more or less of it.
        for (const [key, plain] of now) {
          if (!last.has(key)) born++;
          expect(Math.abs(plain - (last.get(key) ?? 0)), key).toBeLessThan(0.35);
        }
        for (const [key, plain] of last) if (!now.has(key)) expect(plain, key).toBeLessThan(0.35);
        last = now;
      }
    }
    expect(born).toBeGreaterThan(20);
  });

  it('are of the two nearest of a few fixed sizes, all of them together the weather\'s share', () => {
    for (const cell of [0.5, 0.7, 1, 1.4, 2, 3.7, 8.1, 20, 40]) {
      const fields = heapFields({ cell, share: 0.4 });
      expect(fields.length).toBeLessThanOrEqual(2);
      for (const f of fields) expect(HEAP_CELLS).toContain(f.cell);
      // (And a few more: the last to form are still growing.)
      const all = fields.reduce((sum, f) => sum + f.share, 0);
      expect(all).toBeGreaterThanOrEqual(0.4);
      expect(all).toBeLessThan(0.46);
    }
    expect(heapFields({ cell: 1.4, share: 0.4 }).map((f) => f.cell)).toEqual([1.4]);
    expect(heapFields({ cell: 1.4, share: 0 })).toEqual([]);
  });

  it('gather in groups, as many of them in all', () => {
    const all = Array.from({ length: 60 * 60 }, (_, c) => gathered(c % 60, Math.floor(c / 60), 3));
    expect(all.reduce((a, b) => a + b, 0) / all.length).toBeCloseTo(1, 1);
    expect(all.filter((v) => v < 0.75).length / all.length).toBeGreaterThan(0.1);
    expect(all.filter((v) => v > 1.25).length / all.length).toBeGreaterThan(0.1);
    // A cell much as the next one.
    for (let i = 0; i < 59; i++) expect(Math.abs(all[i + 1]! - all[i]!)).toBeLessThan(0.7);
  });

  it('grow from nothing as their turn to form comes, the last ones still growing', () => {
    expect(grownOf(0.3, 0.3)).toBe(0);
    expect(grownOf(0.1, 0.3)).toBe(1);
    expect(grownOf(0.275, 0.3)).toBeCloseTo(0.5, 6);
    expect(grownOf(0.4, 0.3)).toBe(0);
  });
});

describe('a tower, as piles of heaps', () => {
  const numbers = (seed: number) => (k: number) => cellHash(seed, 7, k);
  const tower = (seed: number, ratio = 1.2, anvil = 0, detail: 0 | 1 | 2 = 2) => towerLobes(numbers(seed), ratio, 0.6, anvil, detail);
  const kindOf = (seed: number) => towerOf(numbers(seed)(0));
  const outline = (seed: number) => {
    const lobes = tower(seed);
    return [0.1, 0.4, 0.65, 0.85].map((y) => {
      const here = lobes.filter((l) => l.y <= y * 1.2 && l.y + l.h >= y * 1.2);
      return Math.max(...here.map((l) => l.x + l.w / 2)) - Math.min(...here.map((l) => l.x - l.w / 2));
    });
  };

  it('stands on a broad foot, as high as it is, every foot above that hidden behind the row in front', () => {
    for (let seed = 1; seed <= 120; seed++) {
      const lobes = tower(seed);
      const foot = lobes.filter((l) => l.y < 0.045);
      expect(foot.length, String(seed)).toBeGreaterThan(1);
      expect(Math.max(...foot.map((l) => l.x + l.w / 2)) - Math.min(...foot.map((l) => l.x - l.w / 2)), String(seed)).toBeGreaterThan(0.75);
      const top = Math.max(...lobes.map((l) => l.y + l.h));
      expect(top, String(seed)).toBeGreaterThan(0.8 * 1.2);
      expect(top, String(seed)).toBeLessThan(1.3 * 1.2);
      lobes.forEach((l, i) => {
        if (l.y > 0.3 && l.w > 0.25) expect(lobes.slice(i + 1).some((o) => o.y < l.y && o.y + o.h > l.y && Math.abs(o.x - l.x) < (o.w + l.w) / 2), `${seed} ${i}`).toBe(true);
      });
    }
  });

  it('is built one way or another (the owner: "a bit too samey"), slim or massive, of great heaps or small ones', () => {
    const seeds = Array.from({ length: 400 }, (_, i) => i + 1);
    const kinds = Object.keys(TOWERS) as Tower[];
    expect(Object.values(TOWERS).reduce((a, b) => a + b, 0)).toBeCloseTo(1, 9);
    for (const kind of kinds) expect(seeds.filter((s) => kindOf(s) === kind).length / seeds.length, kind).toBeCloseTo(TOWERS[kind], 1);
    expect([towerOf(0), towerOf(0.9999999)]).toEqual([kinds[0], kinds.at(-1)]);
    // How wide each is two thirds up, against its foot: a dome nearly as wide, a bank's turrets far from it.
    const above = (kind: Tower) => {
      const all = seeds.filter((s) => kindOf(s) === kind).map(outline);
      return all.reduce((sum, [low, , high]) => sum + high! / low!, 0) / all.length;
    };
    expect(above('dome')).toBeGreaterThan(above('steps') + 0.1);
    expect(above('swept')).toBeLessThan(above('heap') - 0.1);
    expect(seeds.filter((s) => { const [, waist, head] = outline(s); return head! > 1.15 * waist!; }).length).toBeGreaterThan(30);
    // Two heads of their own heights, apart; a swept one's thrown over, the others' hardly.
    const twin = tower(seeds.find((s) => kindOf(s) === 'twin')!);
    expect(Math.max(...twin.map((l) => l.x)) - Math.min(...twin.map((l) => l.x))).toBeGreaterThan(0.4);
    const thrown = (kind: Tower) => {
      const all = seeds.filter((s) => kindOf(s) === kind).map((s) => tower(s).reduce((a, b) => (b.y + b.h > a.y + a.h ? b : a)).x);
      return all.reduce((a, b) => a + b, 0) / all.length;
    };
    expect(thrown('swept')).toBeGreaterThan(thrown('head') + 0.15);
    const sizes = seeds.map((s) => tower(s).length);
    expect(Math.max(...sizes) / Math.min(...sizes)).toBeGreaterThan(2);
    const widths = Array.from({ length: 50 }, (_, i) => buildOf(i / 49, 2));
    expect(Math.max(...widths) / Math.min(...widths)).toBeGreaterThan(3);
  });

  it('has fewer parts the farther it is, as wide and as high with them', () => {
    const size = (lobes: ReturnType<typeof tower>) => [Math.max(...lobes.map((l) => l.x + l.w / 2)) - Math.min(...lobes.map((l) => l.x - l.w / 2)), Math.max(...lobes.map((l) => l.y + l.h))];
    for (let seed = 1; seed <= 60; seed++) {
      const [far, middle, near] = ([0, 1, 2] as const).map((detail) => tower(seed, 1.2, 0, detail));
      expect(far!.length, String(seed)).toBeLessThan(middle!.length + 1);
      expect(middle!.length, String(seed)).toBeLessThan(near!.length);
      for (const other of [far!, middle!]) size(other).forEach((v, i) => expect(v / size(near!)[i]!, String(seed)).toBeGreaterThan(0.6));
      for (const other of [far!, middle!]) size(other).forEach((v, i) => expect(v / size(near!)[i]!, String(seed)).toBeLessThan(1.6));
    }
    const mean = (detail: 0 | 1 | 2) => Array.from({ length: 200 }, (_, i) => tower(i + 1, 1.2, 0, detail).length).reduce((a, b) => a + b, 0) / 200;
    expect(mean(0)).toBeLessThan(7);
    expect(mean(1)).toBeLessThan(13);
    expect(mean(2)).toBeLessThan(32);
  });

  it('keeps its parts as it grows, each changing a little; a storm’s spreads into a flat anvil', () => {
    for (let seed = 1; seed <= 60; seed++) {
      const [a, b] = [tower(seed, 1), tower(seed, 1.01)];
      expect(b.length).toBe(a.length);
      a.forEach((l, i) => expect(Math.abs(l.x - b[i]!.x) + Math.abs(l.y - b[i]!.y) + Math.abs(l.w - b[i]!.w) + Math.abs(l.h - b[i]!.h)).toBeLessThan(0.05));
      const [anvil] = tower(seed, 1.2, 1);
      expect(anvil!.flat).toBe(true);
      expect(anvil!.w).toBeGreaterThan(5 * anvil!.h);
    }
  });
});

describe("the lenses' field", () => {
  const cells = lensCells();
  it('is made once, the same on every page', () => {
    expect(lensCells()).toBe(cells);
    expect(cells).toHaveLength(LENS_SIZE * LENS_SIZE * 4);
  });

  /** How thick the lens is at a texel. */
  const thick = (x: number, y: number) => lensThickness(cells[(y * LENS_SIZE + x) * 4]! / 255);

  it('holds a smooth disc a cell, thickest at its middle, with its own number', () => {
    const per = LENS_SIZE / GRID;
    const numbers = new Set<number>();
    for (let gy = 0; gy < GRID; gy++)
      for (let gx = 0; gx < GRID; gx++) {
        let best = 0;
        let id = 0;
        for (let y = gy * per; y < (gy + 1) * per; y++)
          for (let x = gx * per; x < (gx + 1) * per; x++)
            if (thick(x, y) > best) {
              best = thick(x, y);
              id = cells[(y * LENS_SIZE + x) * 4 + 1]!;
            }
        expect(best).toBeGreaterThan(0.98);
        numbers.add(id);
      }
    expect(numbers.size).toBeGreaterThan(GRID * GRID * 0.8);
  });

  it('keeps each lens within its cell: none overlaps the next (one not shown would cut the other off)', () => {
    const per = LENS_SIZE / GRID;
    for (let a = 0; a < LENS_SIZE; a++)
      for (let b = 0; b < GRID; b++) {
        // The texels either side of each cell's edge, across and down: never a lens on both.
        const before = (b * per - 1 + LENS_SIZE) % LENS_SIZE;
        const after = b * per;
        expect(Math.min(thick(before, a), thick(after, a))).toBe(0);
        expect(Math.min(thick(a, before), thick(a, after))).toBe(0);
      }
  });

  it("goes on past a lens's rim, its number with it, so the rim falls between the texels as a smooth line (not in steps)", () => {
    // Round each texel that holds some of a lens, its neighbours still have its number, and are as far from its middle
    // as they are (what the card reads between them is then that distance, not a step from some to none).
    // (Plain checks, the wrong ones kept: an expect for each was most of the time.)
    const wrong: string[] = [];
    for (let y = 0; y < LENS_SIZE; y++)
      for (let x = 0; x < LENS_SIZE; x++) {
        if (thick(x, y) === 0) continue;
        const i = (y * LENS_SIZE + x) * 4;
        for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
          const j = (((y + dy + LENS_SIZE) % LENS_SIZE) * LENS_SIZE + ((x + dx + LENS_SIZE) % LENS_SIZE)) * 4;
          if (cells[j + 1] !== cells[i + 1]) wrong.push(`${x}, ${y} by ${dx}, ${dy}: number ${cells[j + 1]}, not ${cells[i + 1]}`);
          if (!(Math.abs(cells[j]! - cells[i]!) < 22)) wrong.push(`${x}, ${y} by ${dx}, ${dy}: ${cells[j]} from ${cells[i]}`);
        }
      }
    expect(wrong.slice(0, 5)).toEqual([]);
  });
});

describe('the shaders', () => {
  // GLSL ES 3.0 keeps these words for itself: a shader naming a variable so does not compile, and the scene then
  // quietly falls back to SVG (the decks' `half` did).
  const RESERVED = ['half', 'fixed', 'input', 'output', 'filter', 'sample', 'sizeof', 'cast', 'namespace', 'using', 'common', 'partition', 'active', 'superp', 'long', 'short', 'double', 'unsigned', 'external', 'interface', 'goto', 'inline', 'noinline', 'volatile', 'public', 'static', 'extern', 'class', 'union', 'enum', 'typedef', 'template', 'this', 'resource', 'packed', 'asm', 'hvec2', 'hvec3', 'hvec4', 'dvec2', 'dvec3', 'dvec4', 'fvec2', 'fvec3', 'fvec4'];
  const dir = new URL('../src/lib/', import.meta.url);
  for (const file of readdirSync(dir).filter((f) => /^gl.*\.ts$/.test(f))) {
    it(`of ${file} name nothing with a word GLSL keeps`, () => {
      const src = readFileSync(new URL(file, dir), 'utf8');
      for (const [, body] of src.matchAll(/`(#version 300 es[\s\S]*?)`/g)) {
        const code = body!.replace(/\/\/[^\n]*/g, '').replace(/\/\*[\s\S]*?\*\//g, '');
        for (const word of RESERVED) expect(code, `${file}: ${word}`).not.toMatch(new RegExp(`\\b${word}\\b`));
      }
    });
  }
});
