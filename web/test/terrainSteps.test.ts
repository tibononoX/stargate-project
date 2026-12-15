// The planet terrain's pieces read in small steps (docs/PLANET_TERRAIN_PLAN.md "Small steps alone", 2026-12-12). Their height maker runs in the graphics
// card's 32-bit numbers, where a place's way out from the planet's middle goes by half a metre and more: whatever was read from it trembled from point to
// point (two covers' border in teeth underfoot) and from one piece to the next (dotted lines between them). Here its arithmetic is done again, every
// number rounded to 32 bits, and held to the land in doubles.
import { describe, expect, it } from 'vitest';
import { planet, RADIUS } from '../src/tuner/camera/globe.ts';
import { WIDE_GLSL } from '../src/tuner/camera/globeGlsl.ts';
import { aside, faceWay, hash3, LEVELS, levelSize, noise3, offMap, onMap, wayFace, type V3 } from '../src/tuner/camera/globeMap.ts';
import { SLOPES_AT_GLSL, SLOPES_NORMAL_GLSL } from '../src/tuner/camera/glLandOnce.ts';
import { gapsIn } from '../src/tuner/camera/glTerrain.ts';
import { CUT, midOf, MIDS, midShift, WIDE, wideCells } from '../src/tuner/camera/place.ts';
import { across, GRID, gridAt, LEAF, nodeSide, type Node } from '../src/tuner/camera/quadtree.ts';
import { ringAxis, ringOf, SHAPE, SHAPE_GLSL } from '../src/tuner/camera/relief.ts';
import { exactAt, exactRead, EXACT_FROM, KEPT, keptFrom, keptOf, mapCellOf, mapSteps, OVERLAP, overlapAt, patchFrame, ringFrom, freshFrom, slopeFrom, slopeKept, steppedTo, wayOf, withFresh } from '../src/tuner/camera/terrain.ts';
import { MAKER_FS, TERRAIN_VS } from '../src/tuner/camera/terrainGlsl.ts';
import { worldNumbers } from '../src/tuner/camera/worldBlock.ts';

const R = 7_589_000;
const F = Math.fround;
/** Nodes of a depth all over the planet, some at their face's edges. */
const nodesOf = (depth: number, count = 24): Node[] =>
  Array.from({ length: count }, (_, k) => {
    const N = across(depth);
    return { face: k % 6, depth, i: k % 4 === 3 ? N - 1 : Math.floor(N * ((k * 0.37 + 0.05) % 1)), j: k % 8 === 7 ? 0 : Math.floor(N * ((k * 0.61 + 0.11) % 1)) };
  });

/** The card's soft noise from a whole cell of its lattice (globeGlsl.ts same3In): each of its numbers rounded to 32 bits. */
function same32(cell: ArrayLike<number>, p: readonly number[], n: number): number {
  const whole = p.map(Math.floor);
  const soft = p.map((c, i) => {
    const t = F(c - whole[i]!);
    return F(F(t * t) * F(3 - F(2 * t)));
  });
  const mix = (a: number, b: number, t: number) => F(F(a * F(1 - t)) + F(b * t));
  const at = (i: number, j: number, k: number) => F(hash3(cell[0]! + whole[0]! + i, cell[1]! + whole[1]! + j, cell[2]! + whole[2]! + k, n));
  const up = (i: number, j: number) => mix(at(i, j, 0), at(i, j, 1), soft[2]!);
  return mix(mix(up(0, 0), up(1, 0), soft[0]!), mix(up(0, 1), up(1, 1), soft[0]!), soft[1]!);
}
/** The card's rolling land (globeGlsl.ts midGlsl), each of its sizes' noise read by `read`: its number, its cells a radius. */
function rolling(read: (i: number, k: number) => number): number {
  let sum = 0;
  for (let i = 0, k = F(R / 80_000), a = 700; i < MIDS; i++, k = F(k * F(2.1)), a *= 0.5) sum = F(sum + F(a * F(read(i, k) - 0.5)));
  return sum;
}

describe("a piece's land read in small steps from its middle", () => {
  it('has its rolling land to a fraction of a millimetre, its slopes smooth, where its way out alone made both tremble', () => {
    const shift = midShift(R);
    const most = { steps: 0, way: 0, stepsSlope: 0, waySlope: 0, cut: 0 };
    for (const n of nodesOf(LEAF)) {
      const f = patchFrame(n);
      const [cell, inside] = [new Int32Array(3 * WIDE), new Float32Array(3 * WIDE)];
      wideCells(wayOf(f, GRID / 2, GRID / 2).d, R, cell, inside);
      const from = (i: number, x: readonly number[], perM: number, salt: number) => same32(cell.slice(3 * i), [0, 1, 2].map((j) => F(inside[3 * i + j]! + F(x[j]! * perM))), salt);
      /** How far off it is at a point: by steps (globeGlsl.ts midHere), by its way out (midAt). */
      const offAt = (a: number, b: number) => {
        const { d, off } = wayOf(f, a, b);
        const x = off.map((c) => F(c * R));
        const truth = midOf(d, R);
        const cut = noise3(d[0] * (R / CUT.size) + CUT.at, d[1] * (R / CUT.size) + CUT.at, d[2] * (R / CUT.size) + CUT.at, CUT.salt);
        most.cut = Math.max(most.cut, Math.abs(from(MIDS, x, 1 / CUT.size, CUT.salt) - cut));
        return [rolling((i, k) => from(i, x, F(k / R), 60 + i)) - truth, rolling((i, k) => same32([0, 0, 0], [0, 1, 2].map((j) => F(F(F(d[j]!) * k) + F(shift[j]!))), 60 + i)) - truth] as const;
      };
      const apart = (GRID * across(LEAF)) ** -1 * 2 * R;
      for (let a = 0; a < GRID; a += 4)
        for (let b = 0; b <= GRID; b += 4) {
          const [here, next] = [offAt(a, b), offAt(a + 1, b)];
          most.steps = Math.max(most.steps, Math.abs(here[0]));
          most.way = Math.max(most.way, Math.abs(here[1]));
          most.stepsSlope = Math.max(most.stepsSlope, Math.abs(next[0] - here[0]) / apart);
          most.waySlope = Math.max(most.waySlope, Math.abs(next[1] - here[1]) / apart);
        }
    }
    expect(most.steps, 'm').toBeLessThan(0.0003);
    expect(most.stepsSlope).toBeLessThan(0.0003);
    expect(most.cut).toBeLessThan(1e-6);
    // (What made the teeth: centimetres from point to point, slopes a hundredth off where the land's own change by under two thousandths.)
    expect(most.way, 'm').toBeGreaterThan(0.005);
    expect(most.waySlope).toBeGreaterThan(0.005);
  });

  it("finds its map's place by steps at every depth, its faces' edges crossed, some centimetres off in the card's numbers, not a metre and more", () => {
    const radiusKm = R / 1000;
    const size = levelSize(LEVELS);
    for (const depth of [0, 1, 2, 4, 6, 8, 10, 12, 14, LEAF]) {
      const most = { doubles: 0, card: 0, way: 0 };
      const faces = new Set<string>();
      for (const n of nodesOf(depth)) {
        const [s, f] = [mapSteps(n, radiusKm), patchFrame(n)];
        for (const a of [-1, 0, 5, 16, 27, GRID + 1])
          for (const b of [-1, 9, 16, 30, GRID + 1]) {
            const { d, off } = wayOf(f, a, b);
            const x = off.map((c) => c * R) as unknown as V3;
            const want = mapCellOf(d, radiusKm);
            const [by, card] = [steppedTo(s, x, radiusKm), steppedTo(s, x, radiusKm, F)];
            expect([by[0], card[0]], `depth ${depth}, its face`).toEqual([want[0], want[0]]);
            faces.add(`${n.face} ${want[0]}`);
            const off_ = (p: readonly number[]) => Math.hypot(p[1]! - want[1], p[2]! - want[2]);
            most.doubles = Math.max(most.doubles, off_(by));
            most.card = Math.max(most.card, off_(card));
            // (Its way out read aside, then rounded: the best the card's own way could do.)
            const [, u, v] = wayFace(aside(d, radiusKm).map(F) as unknown as V3);
            most.way = Math.max(most.way, off_([0, u * size - 0.5, v * size - 0.5]));
          }
      }
      // (A cell of its finest level is some 600 m; pieces so coarse as the first three stretch over a third of the planet and more.)
      const some = depth < 4 ? 0.003 : 0.0003;
      expect(most.doubles, `depth ${depth}, cells`).toBeLessThan(some);
      expect(most.card, `depth ${depth}, cells`).toBeLessThan(some);
      if (depth >= 4) expect(most.way, `depth ${depth}, cells`).toBeGreaterThan(0.0012);
      // (Pieces at a face's edge read the next face's cells: the map is read aside.)
      expect([...faces].some((k) => k[0] !== k[2]), `depth ${depth}`).toBe(true);
    }
  });

  it('reads the six places round each of its points as they are, and the points two pieces share at the same places of the map', { timeout: 60_000 }, () => {
    const p = planet();
    const radiusKm = p.map.radiusKm;
    const radius = radiusKm * 1000;
    for (let depth = EXACT_FROM; depth <= LEAF; depth++) {
      const most = { round: 0, shared: 0, ring: 0 };
      let [read, pairs] = [0, 0];
      for (const n of nodesOf(depth, 16)) {
        const e = exactRead(n, radiusKm, p.turn);
        if (!e) continue;
        read++;
        for (const a of [0, 11, 25, GRID])
          for (const b of [0, 7, 20, GRID]) {
            const [x, y] = exactAt(e, a, b);
            ringOf(offMap(p.turn, faceWay(n.face, ...gridAt(n, a, b))), radius).forEach((w, k) => {
              const [, u, v] = mapCellOf(onMap(p.turn, w), radiusKm);
              const [du, dv] = ringFrom(e, k, a, b);
              most.round = Math.max(most.round, Math.hypot(x + du - u, y + dv - v));
            });
          }
        // (The piece after it along the grid: the last column of one is the first of the other.)
        const next = n.i + 1 < across(depth) ? exactRead({ ...n, i: n.i + 1 }, radiusKm, p.turn) : null;
        if (!next) continue;
        pairs++;
        for (let b = 0; b <= GRID; b += 4) {
          const [one, two] = [exactAt(e, GRID, b), exactAt(next, 0, b)];
          most.shared = Math.max(most.shared, Math.hypot(one[0] - two[0], one[1] - two[1]));
          for (let k = 0; k < 6; k++) {
            const [r1, r2] = [ringFrom(e, k, GRID, b), ringFrom(next, k, 0, b)];
            most.ring = Math.max(most.ring, Math.hypot(r1[0] - r2[0], r1[1] - r2[1]));
          }
        }
      }
      expect(read).toBeGreaterThan(10);
      expect(pairs).toBeGreaterThan(5);
      // (In cells, some 600 m each: centimetres for its valleys' places, a tenth of a millimetre for a shared point's own.)
      expect(most.round, `depth ${depth}`).toBeLessThan(depth === LEAF ? 1e-6 : 4e-5);
      expect(most.shared, `depth ${depth}`).toBeLessThan(3e-7);
      expect(most.ring, `depth ${depth}`).toBeLessThan(1e-7);
    }
  });

  it('counts its six ways round from the same axis all over a piece, or leaves them to steps', () => {
    expect([ringAxis([0.69, 0.5, 0.5]), ringAxis([0.71, 0.5, 0.5]), ringAxis([-0.9, 0.1, 0.1])]).toEqual([0, 2, 2]);
    // (Six ways, so far off, evenly round: whichever axis they are counted from.)
    for (const d of [[0.6, 0.8, 0], [0.8, 0, 0.6]] as const) {
      const ring = ringOf(d, R);
      expect(ring).toHaveLength(6);
      for (const w of ring) expect(Math.hypot(w[0] - d[0], w[1] - d[1], w[2] - d[2]) * R).toBeCloseTo(SHAPE.ring, 1);
      for (const c of [0, 1, 2] as const) expect(ring.reduce((s, w) => s + w[c] - d[c], 0) * R).toBeCloseTo(6 * d[c] * (-(SHAPE.ring ** 2) / 2 / R), 1);
    }
  });
});

describe('what a point of a piece keeps', () => {
  it('gives its climate and where it lies back to a step of each, as fine as a border needs', () => {
    const half = { warmth: 0.5 / KEPT.warmth.steps, rain: 0.5 / KEPT.rain.steps, hollow: 0.5 / KEPT.hollow.steps, lie: 0.5 / KEPT.lie.steps };
    for (let k = 0; k < 4000; k++) {
      const of = (by: number, low: number, high: number) => low + (high - low) * ((k * by) % 1);
      const [warmth, rain, hollow, lie] = [of(0.6180339, -112, 93), of(0.7548776, 0, 6.4), of(0.5698402, 0, 63), of(0.3819661, -1, 1)];
      const kept = keptOf(warmth, rain, [Math.max(0, lie), Math.max(0, -lie), hollow]);
      for (const v of kept) expect(Number.isInteger(v) && v >= 0 && v < 2 ** 32).toBe(true);
      const back = keptFrom(kept);
      expect(Math.abs(back.warmth - warmth)).toBeLessThanOrEqual(half.warmth + 1e-9);
      expect(Math.abs(back.rain - rain)).toBeLessThanOrEqual(half.rain + 1e-9);
      expect(Math.abs(back.shape[2] - hollow)).toBeLessThanOrEqual(half.hollow + 1e-9);
      expect(Math.abs(back.shape[0] - back.shape[1] - lie)).toBeLessThanOrEqual(half.lie + 1e-9);
      expect(Math.min(back.shape[0], back.shape[1])).toBe(0);
    }
    // (Neither a floor nor a ridge, no hollow, nor any rain: exactly none.)
    expect(keptFrom(keptOf(0, 0, [0, 0, 0]))).toEqual({ warmth: 0, rain: 0, shape: [0, 0, 0] });
    // (Past what it holds: its ends, the others untouched.)
    expect(keptFrom(keptOf(900, 99, [1, 0, 400])).shape).toEqual([1, 0, (2 ** 12 - 1) / KEPT.hollow.steps]);
    expect(keptFrom(keptOf(-900, -1, [0, 1, -3]))).toEqual({ warmth: KEPT.warmth.from, rain: 0, shape: [0, 1, 0] });
  });

  it("goes by under a decimetre of height a step of its warmth: a tree line's own place (in half floats, 2.4 m above 16 °C)", () => {
    const lapse = planet().map.land.lapse / 1000;
    expect(1 / KEPT.warmth.steps / lapse).toBeLessThan(0.1);
    expect(2 ** -6 / lapse).toBeGreaterThan(2);
  });
});

describe('the height maker and the terrain’s vertices', () => {
  // (Its own part, after the far land's and the planet's shared GLSL.)
  const own = MAKER_FS.slice(MAKER_FS.indexOf('uniform samplerCube u_map;'));

  it("reads nothing of the land from a place's way out: its map, its rolling land, how cut it is, its valleys, its relief", () => {
    expect(own.length).toBeGreaterThan(2000);
    for (const gone of ['midAt(', 'asideOf(', 'ruggedAt(', 'same3(', 'pointOf(']) expect(own, gone).not.toContain(gone);
    for (const read of ['midHere(own, g)', 'ruggedHere(own, lastMap)', 'reliefOf(own, up, g, g)', 'placeBy(at)', 'localAt(ab)']) expect(own, read).toContain(read);
    expect(WIDE_GLSL).toContain('u_wideCell[i], u_wideIn[i] + x *');
    expect(SHAPE_GLSL).not.toContain('u_toMap');
  });

  it('reads its map at its seven places in one loop, compiled once', () => {
    expect(own.split('mapThere(').length - 1, 'its definition and one call').toBe(2);
    expect(own).toContain('for (int i = 0; i < 7 + u_zero; i++)');
    expect(own).toContain('for (int j = 0; j < 3 + u_zero; j++) v[j] = same3In(');
  });

  it('keeps its slopes in even steps, however steep, read raw and brought back once', () => {
    for (let k = 0; k < 2000; k++) {
      const [a, b] = [2 * ((k * 0.6180339) % 1) - 1, 2 * ((k * 0.7548776) % 1) - 1];
      const kept = slopeKept(a, b);
      expect(Number.isInteger(kept) && kept >= 0 && kept < 2 ** 32).toBe(true);
      const [a2, b2] = slopeFrom(kept);
      expect(Math.max(Math.abs(a2 - a), Math.abs(b2 - b))).toBeLessThanOrEqual(0.5 / 32767 + 1e-9);
    }
    expect(slopeFrom(slopeKept(0, 0)).map(Math.abs)).toEqual([0, 0]);
    for (const [i, v] of slopeFrom(slopeKept(1, -1)).entries()) expect(v).toBeCloseTo(i ? -1 : 1, 9);
    expect(own).toContain('return slopeKept(');
    expect(SLOPES_AT_GLSL).toContain('return slopesFrom(mix(mix(slopesRaw(a), slopesRaw(b), w.x), mix(slopesRaw(c), slopesRaw(e), w.x), w.y));');
    for (const halves of [own, SLOPES_AT_GLSL]) expect(halves).not.toContain('ackHalf2x16');
  });

  it("keeps how fresh an airless world's craters are with them, each slope to a 16,384th, level exactly, none spilling into the next", () => {
    for (const [a, b, c, d, fresh] of [[0, 0, 0, 0, 0], [1, -1, 1, 1, 1], [-1, 1, -1, -1, 0.5], [0.123, -0.456, 0.789, -0.999, 0.03], [0.99999, 0.5, -0.00003, 1, 0.97]] as const) {
      const back = freshFrom(withFresh(slopeKept(a, b), slopeKept(c, d), fresh));
      for (const [i, v] of [a, b, c, d].entries()) expect(Math.abs(back.slopes[i]! - v), `${v}`).toBeLessThan(1 / 8000);
      expect(Math.abs(back.fresh - fresh)).toBeLessThanOrEqual(0.5 / 255 + 1e-9);
    }
    expect(freshFrom(withFresh(slopeKept(0, 0), slopeKept(0, 0), 1)).slopes.map(Math.abs)).toEqual([0, 0, 0, 0]);
    // (The world's numbers it asks for declared before it, in every shader that reads or makes them: without, none of them compiled.)
    for (const shader of [SLOPES_AT_GLSL, MAKER_FS]) {
      expect(shader.indexOf('uniform World_')).toBeGreaterThan(-1);
      expect(shader.indexOf('uniform World_')).toBeLessThan(shader.indexOf('bool freshKept()'));
    }
    // (Every other world's as they were: 16 bits each.)
    expect(SLOPES_AT_GLSL).toContain('  return vec4(v.x & 65535u, v.x >> 16, v.y & 65535u, v.y >> 16);');
    // (Blended with its parent's as its slopes are, so that nothing jumps as a piece turns into it.)
    expect(SLOPES_NORMAL_GLSL).toContain('slopeFresh_ = mix(fresh, slopeFresh_, v_abk.z);');
  });
});

describe('two pieces drawn a hair over each other', () => {
  const H = GRID / 2;

  it('goes past its edges a 32nd of a step where the land runs straight on, less where it bends, the edge moved by a 1,024th of a step at most', () => {
    expect(overlapAt([1, 0], 10, [12, 8, 10, 10], 2)).toEqual({ past: [1 / 32, 0], h: 10 + 2 / 32 });
    expect(overlapAt([0, -1], 10, [10, 10, 11, 9], 2)).toEqual({ past: [0, -1 / 32], h: 10 - 1 / 32 });
    const step = 38;
    for (let k = 0; k < 500; k++) {
      const of = (by: number, most: number) => most * (2 * ((k * by) % 1) - 1);
      const h = of(0.6180339, 900);
      const near = [h + of(0.7548776, 60), h + of(0.5698402, 60), h + of(0.3819661, 60), h + of(0.2451223, 60)] as const;
      const out = [1, 0] as const;
      const { past, h: there } = overlapAt(out, h, near, step);
      expect(past[0]).toBeGreaterThan(0);
      expect(past[0]).toBeLessThanOrEqual(OVERLAP.most);
      // (Its last square runs from the point a step in to the one so moved: where it crosses the edge, against the edge's own height.)
      const crosses = near[1] + (there - near[1]) / (1 + past[0]);
      expect(Math.abs(crosses - h)).toBeLessThanOrEqual(OVERLAP.bent * step + 1e-9);
    }
    const vs = TERRAIN_VS('');
    expect(vs).toContain(`past *= min(${OVERLAP.most}, bentBy_ * exp2(-float(depth)) / max(bend.x + bend.y, 1e-6));`);
    expect(worldNumbers().bentBy_).toBeCloseTo((OVERLAP.bent * nodeSide(0, RADIUS)) / GRID, 9);
  });

  it('closes the cracks their rounding leaves: of the rays from over the land that pass between two bare edges, hardly any is left', () => {
    /** Uneven land: slopes to some 40 degrees, bends to a third of a step. */
    const heightOf = (x: number, y: number) => 1.1 * Math.sin(x * 0.45 + 0.6 * y) + 0.5 * Math.sin(1.1 * x - 0.4 * y + 1) + 0.12 * Math.sin(1.9 * y + 0.7 * x);
    // (Each piece's own small error at each of its points, as the card leaves it: a 256th of a pixel where a step is ten of them.)
    const error = 1 / 2560;
    const at = (i: number, j: number) => j * (H + 1) + i;
    /** A quarter from x0 on, its points as TERRAIN_VS has them, each with an error of its own; `over`: drawn a hair past its edges. */
    const pieceFrom = (x0: number, seed: number, over: boolean) => {
      const own = (x: number, y: number) => heightOf(x, y) + error * (2 * (Math.abs(Math.sin(seed + 12.9898 * x + 78.233 * y) * 43758.5453) % 1) - 1);
      return Array.from({ length: (H + 1) ** 2 }, (_, n) => {
        const [i, j] = [n % (H + 1), Math.floor(n / (H + 1))];
        const [x, y] = [x0 + i, j];
        const out = [i === H ? 1 : i === 0 ? -1 : 0, j === H ? 1 : j === 0 ? -1 : 0] as const;
        const { past, h } = overlapAt(over ? out : [0, 0], own(x, y), [own(x + 1, y), own(x - 1, y), own(x, y + 1), own(x, y - 1)], 1);
        return [x + past[0], y + past[1], h] as const;
      });
    };
    const index: number[] = [];
    for (let j = 0; j < H; j++) for (let i = 0; i < H; i++) index.push(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j), at(i + 1, j + 1), at(i, j + 1));
    type Point = readonly [number, number, number];
    const minus = (a: Point, b: Point): Point => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    const times = (a: Point, b: Point): Point => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    const dot = (a: Point, b: Point) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    /** Whether the line through a point meets either piece within a step of it. */
    const meets = (pieces: Point[][], from: Point, way: Point) =>
      pieces.some((points) => {
        for (let n = 0; n < index.length; n += 3) {
          const [a, b, c] = [points[index[n]!]!, points[index[n + 1]!]!, points[index[n + 2]!]!];
          if (Math.min(a[0], b[0], c[0]) > 1 || Math.max(a[0], b[0], c[0]) < -1 || Math.abs(a[1] - from[1]) > 2.5) continue;
          const [u, v, to] = [minus(b, a), minus(c, a), minus(from, a)];
          const p = times(way, v);
          const det = dot(u, p);
          if (Math.abs(det) < 1e-14) continue;
          const s = dot(to, p) / det;
          const q = times(to, u);
          const t = dot(way, q) / det;
          if (s >= 0 && t >= 0 && s + t <= 1 && Math.abs(dot(v, q) / det) < 1) return true;
        }
        return false;
      });
    const bare = [pieceFrom(-H, 1, false), pieceFrom(0, 2, false)];
    const over = [pieceFrom(-H, 1, true), pieceFrom(0, 2, true)];
    let [through, left] = [0, 0];
    for (let k = 0; k < 8000; k++) {
      const of = (by: number) => (k * by) % 1;
      // (A point on the two's shared edge, between what each has there; any way down into the land from there, straight down to all but along it.)
      const y = 1 + 14 * of(0.6180339);
      const [j, t] = [Math.floor(y), y % 1];
      const edge = bare.map((points, n) => points[at(n ? 0 : H, j)]![2] * (1 - t) + points[at(n ? 0 : H, j + 1)]![2] * t);
      const from: Point = [0, y, edge[0]! + (edge[1]! - edge[0]!) * of(0.7548776)];
      const [turn, steep] = [2 * Math.PI * of(0.5698402), 0.05 + 1.5 * of(0.3819661)];
      const flat = [Math.cos(turn), Math.sin(turn)] as const;
      const rise = flat[0] * (heightOf(0.01, y) - heightOf(-0.01, y)) * 50 + flat[1] * (heightOf(0, y + 0.01) - heightOf(0, y - 0.01)) * 50;
      const way: Point = [flat[0], flat[1], rise - Math.tan(steep)];
      if (meets(bare, from, way)) continue;
      through++;
      left += meets(over, from, way) ? 0 : 1;
    }
    expect(through, 'between two bare edges').toBeGreaterThan(500);
    expect(left / through, 'left').toBeLessThan(0.01);
  });
});

describe('the gaps counted in a picture of the land', () => {
  const [w, h] = [80, 60];
  /** A land of uneven tones under a magenta sky, its skyline slanting; `share` of each pixel magenta. */
  const picture = (share: (x: number, y: number) => number) => {
    const px = new Uint8Array(w * h * 4);
    for (let y = 0; y < h; y++)
      for (let x = 0; x < w; x++) {
        const t = y < 12 + x / 10 ? 1 : share(x, y);
        const tone = 10 * Math.sin(x * 1.7 + y * 2.9);
        [170 + tone, 140 + tone, 100 + tone].forEach((v, c) => (px[((h - 1 - y) * w + x) * 4 + c] = Math.round(v + t * ([255, 0, 255][c]! - v))));
      }
    return px;
  };

  it('finds none in a whole land, its skyline and its stones not taken for any', () => {
    expect(gapsIn(picture(() => 0), w, h)).toEqual([]);
  });

  it('finds a line one sample of four wide, whichever way it runs, and a whole pixel', () => {
    const slanting = gapsIn(picture((x, y) => (y === 40 + Math.floor(x / 9) ? 0.25 : 0)), w, h);
    // (Nearly all of it: an uneven stone hides a pixel of it here and there.)
    expect(slanting.length).toBeGreaterThan(0.8 * (w - 4));
    for (const [x, y] of slanting) expect(y).toBe(40 + Math.floor(x / 9));
    const upright = gapsIn(picture((x, y) => (x === 33 && y > 40 ? 0.25 : 0)), w, h);
    expect(upright.length).toBeGreaterThan(10);
    for (const [x] of upright) expect(x).toBe(33);
    expect(gapsIn(picture((x, y) => (x === 20 && y === 45 ? 1 : 0)), w, h)).toEqual([[20, 45]]);
  });

  it("takes no tree's trunk for one", () => {
    const px = picture(() => 0);
    const put = (x: number, y: number, tone: readonly number[]) => tone.forEach((v, c) => (px[((h - 1 - y) * w + x) * 4 + c] = v));
    for (let y = 36; y < 45; y++) for (let x = 36; x < 45; x++) put(x, y, [66, 95, 49]);
    put(40, 40, [99, 95, 89]);
    expect(gapsIn(px, w, h)).toEqual([]);
  });
});
