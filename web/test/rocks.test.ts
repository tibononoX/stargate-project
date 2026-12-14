// The rocks of the 3D world (src/tuner/rocks/; docs/land-up-close-plan/14-the-rocks.md): each world's own, cut as its bedrock breaks, worn where weather wears
// it, in the ball its kind fills in every world; painted from a grain that goes on past its sides; worn or broken by where it lies; what grows on it by its ground.
import { ROCKS } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { COVERS } from '../src/tuner/camera/cover.ts';
import { BREAKS, brokenAt, formOf, ROOMS, SHOWS } from '../src/tuner/camera/thingPlaces.ts';
import { ROCK_TINT } from '../src/tuner/camera/things.ts';
import { CELLS, CLIMBS, grainBlocks, SIDE } from '../src/tuner/rocks/grain.ts';
import { BALLS, BED, BROKEN, CORNER, FORMS, rockMesh, rocksOf, SHAPE_SIDE, STONES, STYLES, WORN, type Form, type Mesh } from '../src/tuner/rocks/make.ts';
import { GROWS, ROCK_GLSL } from '../src/tuner/rocks/paint.ts';
import { quarry } from '../src/tuner/rocks/quarry.ts';
import { ROCK_SHADERS } from '../src/tuner/rocks/glRocks.ts';

type V3 = [number, number, number];
const at = (m: Mesh, i: number): V3 => [m.corners[i * CORNER]!, m.corners[i * CORNER + 1]!, m.corners[i * CORNER + 2]!];
/** How much of a mesh's edges are sharp: of the edges two of its triangles share, those whose faces turn more than 25° from one to the other. */
function sharp(m: Mesh): number {
  const faces = new Map<string, V3[]>();
  for (let t = 0; t < m.triangles.length; t += 3) {
    const [a, b, c] = [0, 1, 2].map((k) => at(m, m.triangles[t + k]!));
    const u = [b![0] - a![0], b![1] - a![1], b![2] - a![2]];
    const v = [c![0] - a![0], c![1] - a![1], c![2] - a![2]];
    const n: V3 = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
    const l = Math.hypot(...n) || 1;
    for (const [p, q] of [[0, 1], [1, 2], [2, 0]] as const) {
      const [i, j] = [m.triangles[t + p]!, m.triangles[t + q]!];
      const key = `${Math.min(i, j)} ${Math.max(i, j)}`;
      faces.set(key, [...(faces.get(key) ?? []), [n[0] / l, n[1] / l, n[2] / l]]);
    }
  }
  const pairs = [...faces.values()].filter((f) => f.length === 2);
  return pairs.filter(([a, b]) => a![0] * b![0] + a![1] * b![1] + a![2] * b![2] < Math.cos((25 * Math.PI) / 180)).length / pairs.length;
}
/** Its three axes' lengths, the longest first: the spread of its corners over the ground, each way. */
function axes(m: Mesh): [number, number, number] {
  const n = m.corners.length / CORNER;
  const mean = [0, 1, 2].map((k) => Array.from({ length: n }, (_, i) => at(m, i)[k]!).reduce((a, b) => a + b, 0) / n);
  const cov = [0, 1, 2].map((r) => [0, 1, 2].map((c) => Array.from({ length: n }, (_, i) => (at(m, i)[r]! - mean[r]!) * (at(m, i)[c]! - mean[c]!)).reduce((a, b) => a + b, 0) / n));
  // (Its eigenvalues by turning it, over and over: Jacobi's way.)
  const a = cov.map((row) => [...row]);
  for (let sweep = 0; sweep < 30; sweep++)
    for (const [p, q] of [[0, 1], [0, 2], [1, 2]] as const) {
      if (Math.abs(a[p]![q]!) < 1e-12) continue;
      const theta = (a[q]![q]! - a[p]![p]!) / (2 * a[p]![q]!);
      const t = Math.sign(theta || 1) / (Math.abs(theta) + Math.sqrt(theta * theta + 1));
      const [c, s] = [1 / Math.sqrt(t * t + 1), t / Math.sqrt(t * t + 1)];
      for (let k = 0; k < 3; k++) [a[k]![p], a[k]![q]] = [c * a[k]![p]! - s * a[k]![q]!, s * a[k]![p]! + c * a[k]![q]!];
      for (let k = 0; k < 3; k++) [a[p]![k], a[q]![k]] = [c * a[p]![k]! - s * a[q]![k]!, s * a[p]![k]! + c * a[q]![k]!];
    }
  return [a[0]![0]!, a[1]![1]!, a[2]![2]!].map((v) => Math.sqrt(Math.max(0, v))).sort((x, y) => y - x) as [number, number, number];
}

describe('the rocks', () => {
  it('cuts each world’s ten forms in every bedrock: in its kind’s ball, its foot in the ground, every corner facing somewhere, as few triangles as it needs', { timeout: 120_000 }, () => {
    for (const rock of ROCKS)
      for (const seed of [3000, 17]) {
        const { full, rough } = rocksOf(rock, seed, ROCK_TINT);
        let all = 0;
        for (const form of FORMS) {
          const m = full[form];
          const n = m.corners.length / CORNER;
          const { high, radius } = BALLS[form];
          let [most, lowest] = [0, Infinity];
          for (let i = 0; i < n; i++) {
            const [x, y, z] = at(m, i);
            const c = m.corners.subarray(i * CORNER, (i + 1) * CORNER);
            expect(c.every(Number.isFinite), `${rock} ${form}`).toBe(true);
            expect(Math.hypot(c[3]!, c[4]!, c[5]!), `${rock} ${form}: its way out`).toBeCloseTo(1, 3);
            // (Its tint the rock's, where it lies across its beds in its fraction: thingsGlsl.ts reads it so.)
            expect(Math.abs(c[6]! - ROCK_TINT)).toBeLessThanOrEqual(BED + 1e-6);
            expect(c[7]!, 'how light').toBeGreaterThan(0.3);
            expect(c[7]!).toBeLessThan(1.2);
            // (What is under its ground is neither seen nor painted into its pictures: thingsGlsl.ts PICTURE_FS.)
            if (y > -0.01) most = Math.max(most, Math.hypot(x, Math.max(0, y) - high, z));
            lowest = Math.min(lowest, y);
          }
          // (Held by it, and filling it: what fills it may be just under the ground, where the fit reaches straight down.)
          expect(most, `${rock} ${form}: its ball`).toBeLessThan(radius + 1e-3);
          expect(most, `${rock} ${form}: its ball`).toBeGreaterThan(radius - 0.03);
          expect(lowest, `${rock} ${form}: into the ground`).toBeLessThan(0);
          expect(lowest, `${rock} ${form}: not deeper than it need`).toBeGreaterThan(-0.4);
          expect(m.triangles.length % 3).toBe(0);
          expect(Math.max(...m.triangles)).toBeLessThan(n);
          expect(m.triangles.length / 3, `${rock} ${form}: triangles`).toBeLessThan(3600);
          all += m.triangles.length / 3;
        }
        expect(all, `${rock}: a world's rocks, triangles`).toBeLessThan(17_000);
        // (Those that throw a shadow far off, in a few faces each.)
        for (const form of [...WORN, ...BROKEN]) expect(rough[form]!.triangles.length / 3, form).toBeLessThan(120);
        for (const form of STONES) expect(rough[form]).toBeUndefined();
      }
  });

  it('gives each world rocks of its own, and the same world the same ones', () => {
    const [a, b, c] = [rockMesh('granite', 'rock', 3000, ROCK_TINT), rockMesh('granite', 'rock', 3000, ROCK_TINT), rockMesh('granite', 'rock', 3001, ROCK_TINT)];
    expect(Array.from(a.corners)).toEqual(Array.from(b.corners));
    expect(a.corners.length === c.corners.length && a.corners.every((v, i) => v === c.corners[i])).toBe(false);
  });

  it('breaks each bedrock its own way: basalt in the chunkiest blocks, limestone flatter, slaty rock in plates (1,120 fallen blocks, Wegner et al. 2021)', () => {
    const thick = (r: keyof typeof STYLES) => STYLES[r].thick;
    expect(thick('slate')).toBeLessThan(thick('sandstone'));
    expect(thick('sandstone')).toBeLessThan(thick('limestone'));
    expect(thick('limestone')).toBeLessThan(thick('granite'));
    expect(thick('granite')).toBeLessThan(thick('basalt'));
    // (Broken rock's axes some 0.7 and 0.5 of its longest on the whole: Fujiwara 1978.)
    const mean = (k: 'wide' | 'thick') => ROCKS.reduce((s, r) => s + STYLES[r][k], 0) / ROCKS.length;
    expect(mean('wide')).toBeGreaterThan(0.65);
    expect(mean('wide')).toBeLessThan(0.85);
    expect(mean('thick')).toBeGreaterThan(0.4);
    expect(mean('thick')).toBeLessThan(0.6);
    // (Measured on what is made: a slate's slab is a plate, a basalt boulder chunky.)
    const [a, , c] = axes(rockMesh('slate', 'rock6', 3000, ROCK_TINT));
    expect(c / a).toBeLessThan(0.3);
    const [a2, , c2] = axes(rockMesh('basalt', 'rock', 3000, ROCK_TINT));
    expect(c2 / a2).toBeGreaterThan(0.4);
  });

  it('wears round what weather has worn, its corners first, and leaves sharp what broke', () => {
    for (const rock of ['granite', 'limestone', 'quartz'] as const) {
      const worn = WORN.map((f) => sharp(rockMesh(rock, f, 3000, ROCK_TINT)));
      const broken = (['rock5', 'rock6', 'rock7'] as const).map((f) => sharp(rockMesh(rock, f, 3000, ROCK_TINT)));
      expect(Math.max(...worn), rock).toBeLessThan(Math.min(...broken));
    }
  });

  it('lays each as it broke or worn by where it lies: frost, dryness, bare rock and steep slopes break it; one of the four of each by its own number', () => {
    const mild = brokenAt(14, 1, 0, 0);
    expect(mild).toBeCloseTo(BREAKS.some, 6);
    expect(brokenAt(-3, 1, 0, 0)).toBeGreaterThan(mild + 0.4);
    expect(brokenAt(14, 0.1, 0, 0)).toBeGreaterThan(mild + 0.15);
    expect(brokenAt(14, 1, 1, 0)).toBeGreaterThan(mild + 0.25);
    expect(brokenAt(14, 1, 0, 0.8)).toBeGreaterThan(mild + 0.3);
    expect(brokenAt(-20, 0, 1, 2)).toBe(BREAKS.most);
    expect(formOf('rock', 0.1, 2, 0.5, 0.5)).toBe(BROKEN[2]);
    expect(formOf('rock', 0.6, 2, 0.5, 0.5)).toBe(WORN[2]);
    expect(formOf('rock', 0.1, 3, 0.5, SHOWS)).toBe('rock8');
    expect(formOf('rock', 0.1, 3, 0.5, SHOWS - 0.01)).toBe('rock5');
    expect(formOf('stone', 0.1, 0, 0.5, 0.5)).toBe('stone2');
    expect(formOf('stone', 0.6, 3, 0.5, 0.5)).toBe('stone');
  });

  it('takes as much room as it fills', () => {
    for (const form of [...WORN, ...BROKEN] as Form[]) {
      const { high, radius } = BALLS[form];
      const foot = Math.sqrt(radius * radius - high * high);
      expect(ROOMS[form as keyof typeof ROOMS], form).toBeGreaterThan(foot * 0.95);
      expect(ROOMS[form as keyof typeof ROOMS], form).toBeLessThan(foot * 1.3);
    }
  });

  it('paints from a grain that goes on past its sides, its climbs those of its noise', () => {
    const { relief, marks } = grainBlocks();
    expect(relief.length).toBe(4 * SIDE ** 3);
    expect(marks.length).toBe(4 * SIDE ** 3);
    const v = (x: number, y: number, z: number, k = 0) => relief[4 * ((((z + SIDE) % SIDE) * SIDE + ((y + SIDE) % SIDE)) * SIDE + ((x + SIDE) % SIDE)) + k]! / 255;
    // (Across its sides no more of a step than within it.)
    let [inside, across] = [0, 0];
    for (let z = 0; z < SIDE; z += 3)
      for (let y = 0; y < SIDE; y += 3) {
        inside = Math.max(inside, Math.abs(v(31, y, z) - v(32, y, z)), Math.abs(v(y, 31, z) - v(y, 32, z)));
        across = Math.max(across, Math.abs(v(SIDE - 1, y, z) - v(0, y, z)), Math.abs(v(y, SIDE - 1, z) - v(y, 0, z)), Math.abs(v(y, z, SIDE - 1) - v(y, z, 0)));
      }
    expect(across).toBeLessThanOrEqual(inside + 2 / 255);
    // (What it says it climbs, against what it does from one place to the next: a cell is SIDE / CELLS places.)
    let [error, size] = [0, 0];
    for (let z = 1; z < SIDE; z += 5)
      for (let y = 1; y < SIDE; y += 5)
        for (let x = 1; x < SIDE; x += 5) {
          const said = (v(x, y, z, 1) - 0.5) / CLIMBS;
          const does = ((v(x + 1, y, z) - v(x - 1, y, z)) / 2) * (SIDE / CELLS);
          error += Math.abs(said - does);
          size += Math.abs(does);
        }
    expect(error / size).toBeLessThan(0.2);
    // (Spots strewn, some places in them and most not; flecks of every number.)
    const spots = Array.from({ length: SIDE ** 3 }, (_, i) => marks[4 * i]!);
    const inSpots = spots.filter((s) => s > 128).length / spots.length;
    expect(inSpots).toBeGreaterThan(0.03);
    expect(inSpots).toBeLessThan(0.35);
  });

  it('lays on each ground what grows there: no moss on ice nor sand, the most in a jungle, a desert’s dark skin on its stones', () => {
    expect(Object.keys(GROWS).sort()).toEqual([...COVERS].sort());
    expect(GROWS.ice.moss + GROWS.desert.moss).toBe(0);
    expect(Math.max(...COVERS.map((c) => GROWS[c].moss))).toBe(GROWS.jungle.moss);
    expect(Math.max(...COVERS.map((c) => GROWS[c].varnish))).toBe(GROWS.desert.varnish);
    for (const c of COVERS)
      for (const v of Object.values(GROWS[c])) {
        expect(v).toBeGreaterThanOrEqual(0);
        expect(v).toBeLessThanOrEqual(1);
      }
    // (Its bedrock's grain and beds told it by uniforms, never written in its text: one program for every world, worldPrograms.test.ts.)
    for (const name of ['uniform vec4 u_grain', 'uniform vec3 u_beds', 'u_relief', 'u_marks']) expect(ROCK_GLSL).toContain(name);
  });

  it('knows its shape as whoever walks meets it: each piece’s outline holds it, its highest point, its top over each place', { timeout: 60_000 }, () => {
    for (const rock of ROCKS) {
      const { full } = rocksOf(rock, 3000, ROCK_TINT);
      for (const form of [...WORN, ...BROKEN]) {
        const m = full[form];
        const shape = m.shape!;
        expect(shape.pieces.length, `${rock} ${form}`).toBeGreaterThan(0);
        // (Every corner over the ground within its piece's outline, none higher than its peak.)
        const corners = Array.from({ length: m.corners.length / CORNER }, (_, i) => at(m, i));
        const peaks = shape.pieces.map((p) => p.peak[1]!);
        expect(Math.max(...peaks)).toBeCloseTo(Math.max(...corners.map((c) => c[1])), 5);
        const inAny = (x: number, z: number) =>
          shape.pieces.some(({ outline: o }) => {
            let [plus, minus] = [false, false];
            for (let i = 0; i < o.length; i += 3) {
              const [ax, az, bx, bz] = [o[i]!, o[i + 2]!, o[(i + 3) % o.length]!, o[(i + 5) % o.length]!];
              const c = (bx - ax) * (z - az) - (bz - az) * (x - ax);
              if (c > 1e-6) plus = true;
              if (c < -1e-6) minus = true;
            }
            return !(plus && minus);
          });
        for (const c of corners.filter((c) => c[1] > 0)) expect(inAny(c[0], c[2]), `${rock} ${form}: ${c.map((v) => v.toFixed(3))}`).toBe(true);
        // (Its top over a corner's place at least as high as the corner.)
        const cell = (2 * shape.half) / SHAPE_SIDE;
        for (const c of corners.filter((c) => c[1] > 0.05))
          expect(shape.heights[Math.round((c[2] + shape.half) / cell - 0.5) * SHAPE_SIDE + Math.round((c[0] + shape.half) / cell - 0.5)]!).toBeGreaterThanOrEqual(c[1] - 1e-5);
      }
    }
  });

  it("declares in each of the viewer's shaders every uniform it reads (glRocks.ts)", () => {
    for (const [stage, text] of Object.entries(ROCK_SHADERS)) {
      const declared = new Set([...text.matchAll(/uniform\s+([^;]+);/g)].flatMap((m) => m[1]!.split(',').flatMap((part) => part.match(/u_\w+/g) ?? [])));
      for (const read of new Set(text.match(/\bu_\w+/g))) expect(declared.has(read), `${stage}: ${read}`).toBe(true);
    }
  });

  it('makes the same rocks in place where there is no worker', async () => {
    const [made, here] = [await quarry('slate', 5, ROCK_TINT), rocksOf('slate', 5, ROCK_TINT)];
    expect(Array.from(made.full.rock8.corners)).toEqual(Array.from(here.full.rock8.corners));
    expect(made.grain.relief.length).toBe(4 * SIDE ** 3);
  }, 60_000);
});
