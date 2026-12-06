// The clouds that rise as sprites (lib/heaps.ts), the lenses' field (lib/cloudCells.ts), and the decks' shaders that
// draw them (lib/glDecks.ts): how they look is seen in the scene viewer.
import { readFileSync, readdirSync } from 'node:fs';
import { ATMOSPHERE_PRESETS, deriveEnvironment, weatherAt, type Environment, type WeatherKind } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { GRID, LENS_SIZE, lensCells, lensThickness } from '../src/lib/cloudCells.ts';
import { cellHash, HEAP_FLOATS, heapSprites, type HeapView } from '../src/lib/heaps.ts';
import { decksOf } from '../src/lib/skyDecks.ts';
import { ACROSS, UP } from '../src/lib/skyProjection.ts';

const plains: Environment = { ...deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' }), biome: 'plains', atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.5 } };
const view: HeapView = { vw: 1920, horizon: 560, width: 1920, across: ACROSS, up: UP };
const rising = (kind: WeatherKind, env = plains) => decksOf(weatherAt(env, 1, 0, kind), env, 1).convection;
const sprites = (kind: WeatherKind, env = plains, offset: [number, number] = [1234, 567]) => {
  const raw = heapSprites(rising(kind, env), offset, view);
  return Array.from({ length: raw.length / HEAP_FLOATS }, (_, n) => {
    const [x, y, half, height, seed, tall, dist, bearing, thick, below, lean, anvil] = raw.slice(n * HEAP_FLOATS, (n + 1) * HEAP_FLOATS);
    return { x: x!, y: y!, half: half!, height: height!, seed: seed!, tall: tall!, dist: dist!, bearing: bearing!, thick: thick!, below: below!, lean: lean!, anvil: anvil! };
  });
};

describe('the clouds that rise, as sprites', () => {
  it('are as many as the weather lets form: none in a clear sky, more when scattered than with few', () => {
    expect(sprites('clear')).toHaveLength(0);
    const few = sprites('few').length;
    expect(few).toBeGreaterThan(5);
    expect(sprites('scattered').length).toBeGreaterThan(few * 1.5);
  });

  it('stand above the horizon on the screen, far to near, smaller the farther', () => {
    const list = sprites('scattered');
    for (let n = 1; n < list.length; n++) expect(list[n]!.dist).toBeLessThanOrEqual(list[n - 1]!.dist);
    for (const s of list) {
      expect(s.y).toBeLessThan(view.horizon);
      expect(s.x + 5 * s.half).toBeGreaterThan(0);
      expect(s.x - 5 * s.half).toBeLessThan(view.width);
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
    const tallest = (list: typeof fair) => Math.max(...list.map((s) => s.tall));
    expect(tallest(fair)).toBeLessThan(1.6);
    expect(tallest(storm)).toBeGreaterThan(tallest(fair));
    expect(storm.some((s) => s.anvil > 0.5)).toBe(true);
    expect(fair.every((s) => s.anvil === 0)).toBe(true);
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
    for (let y = 0; y < LENS_SIZE; y++)
      for (let x = 0; x < LENS_SIZE; x++) {
        if (thick(x, y) === 0) continue;
        const i = (y * LENS_SIZE + x) * 4;
        for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
          const j = (((y + dy + LENS_SIZE) % LENS_SIZE) * LENS_SIZE + ((x + dx + LENS_SIZE) % LENS_SIZE)) * 4;
          expect(cells[j + 1]).toBe(cells[i + 1]);
          expect(Math.abs(cells[j]! - cells[i]!)).toBeLessThan(22);
        }
      }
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
