// The planet terrain's patches (docs/PLANET_TERRAIN_PLAN.md phase 2, web/src/tuner/camera/terrain.ts): each vertex where the quadtree has it
// (quadtree.ts vertexAt), from small numbers alone; as it turns into its parent, on the parent's own triangles; the same on both sides of an edge.
import { describe, expect, it } from 'vitest';
import { facePoint, faceWay, type V3 } from '../src/tuner/camera/globeMap.ts';
import { GRID, LEAF, across, childOf, gridAt, nodeSide, type Node } from '../src/tuner/camera/quadtree.ts';
import { BESIDES } from '../src/tuner/camera/lod.ts';
import { BORDER, SIDE, SLOPES, chordHeight, inParent, levelOf, patchFrame, patchHeights, patchSlopes, placedOf, slopeFrame, slopeOf, spacingOf, stepOf, tilesRead, wayOf } from '../src/tuner/camera/terrain.ts';
import { PATCHES, quarterCode, slotCode } from '../src/tuner/camera/terrainGlsl.ts';

const R = 7_589_000;
const unit = (v: V3): V3 => {
  const l = Math.hypot(...v);
  return [v[0] / l, v[1] / l, v[2] / l];
};
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const scaled = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const len = (a: V3) => Math.hypot(a[0], a[1], a[2]);
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

/** A land for the tests: hills of every size down to the node's spacing (each depth its own, as the maker's rule), up to some kilometres. */
const heightAt = (depth: number, d: V3) => {
  let h = 0;
  for (let k = 0, size = 3e6, amp = 2000; k < 18; k++, size /= 2.2, amp /= 2.1) {
    if (size < 3 * spacingOf(depth, R) && depth < LEAF) break;
    h += amp * Math.sin((d[0] * R) / size + k) * Math.cos((d[2] * R) / (size * 1.3) - k) * Math.sin((d[1] * R) / (size * 0.9) + 2 * k);
  }
  return h;
};
/** A node of each depth somewhere on each face, and some on a face's edge. */
const nodes: Node[] = [];
for (let depth = 0; depth <= LEAF; depth++)
  for (let face = 0; face < 6; face += depth % 3 === 0 ? 1 : 2) {
    const N = across(depth);
    nodes.push({ face, depth, i: Math.floor(N * 0.37), j: Math.floor(N * 0.61) }, { face, depth, i: N - 1, j: Math.floor(N / 2) });
  }
const middleOn = (n: Node) => scaled(unit(patchFrame(n).middle), R);

describe("the planet terrain's patches", () => {
  it('reads its heights from the map level its spacing has, and fades nothing at the finest', () => {
    expect([0, 1, 2, 3, 8, 9, 16].map((d) => levelOf(d, 4))).toEqual([0, 0, 1, 1, 4, 4, 4]);
    expect(spacingOf(LEAF, R)).toBe(0);
    expect(spacingOf(LEAF - 1, R)).toBeCloseTo((2 * nodeSide(LEAF, R)) / GRID, 6);
    expect(SIDE).toBe(GRID + 3);
  });

  it('is made from a few of the map’s tiles, its own level’s and its parent’s: never more than are kept for those waiting', () => {
    expect(tilesRead({ face: 2, depth: 1, i: 3, j: 3 }, 4, R / 1000)).toEqual([]);
    expect(tilesRead({ face: 2, depth: 9, i: 700, j: 700 }, 0, R / 1000)).toEqual([]);
    // (Of every depth whose vertices are no finer than its level's cells, where it reads the most: in a face's middle, by its edges, at its corners.)
    let most = 0;
    const levels = new Set<string>();
    for (const radiusKm of [3000, R / 1000, 12_000])
      for (let depth = 2; depth <= 9; depth++) {
        const N = across(depth);
        for (const face of [0, 3])
          for (const i of [0, 1, N >> 1, N - 1])
            for (const j of [0, 1, N >> 1, N - 1]) {
              const read = tilesRead({ face, depth, i, j }, 4, radiusKm);
              most = Math.max(most, read.length);
              levels.add(`${depth}: ${[...new Set(read.map((k) => k.level))].join(' ')}`);
            }
      }
    expect(most).toBeGreaterThan(8);
    expect(most).toBeLessThanOrEqual(BESIDES);
    expect([...levels]).toEqual(['2: 1', '3: 1', '4: 2 1', '5: 2', '6: 3 2', '7: 3', '8: 4 3', '9: 4']);
  });

  it('has each way where the cube has it, and its offset from the middle exact', () => {
    let worst = 0;
    for (const n of nodes) {
      const f = patchFrame(n);
      const middle = unit(f.middle);
      for (const [a, b] of [[-1, -1], [0, 0], [7, 30], [GRID, GRID], [GRID + 1, 5], [16, 16]] as const) {
        const { d, off } = wayOf(f, a, b);
        const truth = faceWay(n.face, ...gridAt(n, a, b));
        worst = Math.max(worst, len(sub(d, truth)), len(sub(off, sub(truth, middle))) - 1e-15);
      }
    }
    expect(worst).toBeLessThan(1e-14);
    // (A step along the grid is the same everywhere on the patch: the cube's straight lines.)
    const n = nodes[20]!;
    const f = patchFrame(n);
    expect(len(sub(sub(facePoint(n.face, ...gridAt(n, 30, 4)), facePoint(n.face, ...gridAt(n, 16, 16))), stepOf(f, 30, 4)))).toBeLessThan(4e-15);
  });

  it('puts each vertex where the quadtree has it, and on its parent once turned into it', () => {
    let [own, onParent, checked] = [0, 0, 0];
    for (const n of nodes) {
      const f = patchFrame(n);
      const heights = patchHeights(n, f, R, heightAt);
      const middle = middleOn(n);
      for (let y = 0; y < SIDE; y += 3)
        for (let x = 0; x < SIDE; x += 2) {
          const [a, b] = [x - BORDER, y - BORDER];
          const [h, g] = [heights[(y * SIDE + x) * 2]!, heights[(y * SIDE + x) * 2 + 1]!];
          const at = (k: number) => add(middle, placedOf(f, R, a, b, h, g, k));
          const d = unit(faceWay(n.face, ...gridAt(n, a, b)));
          own = Math.max(own, len(sub(at(0), scaled(d, R + heightAt(n.depth, d)))));
          if (n.depth === 0) continue;
          // (The parent's two vertices it lies between, or the one it is; on the line between them once turned.)
          const parent = (da: number, db: number) => {
            const w = unit(faceWay(n.face, ...gridAt(n, a + da, b + db)));
            return scaled(w, R + heightAt(n.depth - 1, w));
          };
          const [oa, ob] = [Math.abs(a % 2) === 1, Math.abs(b % 2) === 1];
          const e: [number, number] = oa && ob ? [1, 1] : oa ? [1, 0] : ob ? [0, 1] : [0, 0];
          const [p, q] = [parent(-e[0], -e[1]), parent(e[0], e[1])];
          const line = sub(q, p);
          const off = len(line) === 0 ? len(sub(at(1), p)) : len(cross(sub(at(1), p), line)) / len(line);
          onParent = Math.max(onParent, off);
          checked++;
        }
    }
    expect(checked).toBeGreaterThan(5000);
    expect(own).toBeLessThan(0.002);
    expect(onParent).toBeLessThan(0.002);
  });

  it('works out the line between two points from small numbers, with its bulge under the sphere', () => {
    // (A coarse node's: some kilometres under the sphere midway; a fine one's: nothing to speak of.)
    for (const depth of [1, 4, 10, LEAF]) {
      const n: Node = { face: 2, depth, i: across(depth) >> 1, j: across(depth) >> 1 };
      const f = patchFrame(n);
      const [x1, x, x2] = [stepOf(f, 14, 16), stepOf(f, 15, 16), stepOf(f, 16, 16)];
      const [w1, w2, w] = [unit(add(f.middle, x1)), unit(add(f.middle, x2)), unit(add(f.middle, x))];
      for (const [h1, h2] of [[0, 0], [300, -40], [5000, 5200]]) {
        const p = scaled(w1, R + h1!);
        const q = scaled(w2, R + h2!);
        // (Where the line meets the way: solved directly, in doubles, against the small numbers' answer.)
        const t = len(cross(p, q)) / len(cross(w, sub(q, p)));
        expect(chordHeight(f, R, x, x1, h1!, x2, h2!)).toBeCloseTo(t - R, depth < 4 ? 3 : 2);
      }
    }
  });

  it('has the same vertex on both sides of an edge between patches, across faces too', () => {
    let worst = 0;
    let checked = 0;
    for (const depth of [0, 3, 9, LEAF]) {
      const N = across(depth);
      for (const face of [0, 2, 5]) {
        const n: Node = { face, depth, i: N - 1, j: N >> 1 };
        const f = patchFrame(n);
        for (let b = 0; b <= GRID; b += 4) {
          // (The vertex on its right edge; the patch on the other side, whichever face that is, found by the way to it.)
          const { d } = wayOf(f, GRID, b);
          const out = unit(add(d, scaled(sub(wayOf(f, GRID + 1, b).d, d), 0.5)));
          const there = nodeOf(out, depth);
          if (!there) continue;
          const g = patchFrame(there.node);
          const mine = add(middleOn(n), placedOf(f, R, GRID, b, 1234, 1234, 0));
          // (Its vertex there: the grid point of the other patch nearest it.)
          const [a2, b2] = [Math.round(there.a), Math.round(there.b)];
          const theirs = add(middleOn(there.node), placedOf(g, R, a2, b2, 1234, 1234, 0));
          worst = Math.max(worst, len(sub(mine, theirs)));
          checked++;
        }
      }
    }
    expect(checked).toBeGreaterThan(30);
    expect(worst).toBeLessThan(0.001);
  });

  it("makes its children's targets their parent's own heights", () => {
    const parent: Node = { face: 4, depth: 7, i: 100, j: 77 };
    const pf = patchFrame(parent);
    const mine = patchHeights(parent, pf, R, heightAt);
    for (let q = 0; q < 4; q++) {
      const child = childOf(parent, q);
      const kid = patchHeights(child, patchFrame(child), R, heightAt);
      for (let y = BORDER; y < SIDE - BORDER; y += 2)
        for (let x = BORDER; x < SIDE - BORDER; x += 2) {
          const [a, b] = [(q & 1) * (GRID / 2) + (x - BORDER) / 2, (q >> 1) * (GRID / 2) + (y - BORDER) / 2];
          expect(kid[(y * SIDE + x) * 2 + 1]).toBeCloseTo(mine[((b + BORDER) * SIDE + a + BORDER) * 2]!, 3);
        }
    }
  });
  it("keeps its slopes at twice its resolution where its parent keeps them: the same place, the same frame", () => {
    let checked = 0;
    for (const n of nodes.filter((n) => n.depth > 0)) {
      const parent: Node = { face: n.face, depth: n.depth - 1, i: n.i >> 1, j: n.j >> 1 };
      const [mine, its] = [patchFrame(n), patchFrame(parent)];
      for (const [a2, b2] of [[0, 0], [17, 40], [2 * GRID, 2 * GRID], [33, 1], [2 * GRID, 0]] as const) {
        const [pa, pb] = inParent(n, a2, b2);
        const d = wayOf(mine, a2 / 2, b2 / 2).d;
        expect(len(sub(d, wayOf(its, pa / 2, pb / 2).d)) * R, 'the same place, m').toBeLessThan(1e-4);
        const [e1, e2] = slopeFrame(mine, d);
        const [p1, p2] = slopeFrame(its, d);
        expect(Math.max(len(sub(e1, p1)), len(sub(e2, p2))), 'the same frame').toBeLessThan(1e-9);
        checked++;
      }
    }
    expect(checked).toBeGreaterThan(100);
  });

  it("makes its slopes the land's own: none on a land as round as the sphere, a hill's at its angle", () => {
    for (const n of nodes.filter((n) => n.depth % 4 === 1 && n.depth < LEAF)) {
      const f = patchFrame(n);
      const flat = patchSlopes(f, R, () => 0);
      // (Within a hundredth of a degree: the cube's grid's steps are not even on the sphere, the card's the same.)
      expect(Math.max(...flat.map(Math.abs)), 'round as the sphere').toBeLessThan(1.7e-4);
      // (Rising along the frame's first axis, one in ten at its middle: tipped back that way by atan(0.1).)
      const m = unit(f.middle);
      const [e1] = slopeFrame(f, m);
      const tipped = patchSlopes(f, R, (d) => 0.1 * R * (d[0] * e1[0] + d[1] * e1[1] + d[2] * e1[2]));
      const at = (GRID * SLOPES + GRID) * 2;
      expect(tipped[at]!).toBeCloseTo(-Math.sin(Math.atan(0.1)), 3);
      expect(Math.abs(tipped[at + 1]!)).toBeLessThan(1e-3);
      const up = slopeOf(f, m, [tipped[at]!, tipped[at + 1]!]);
      expect(Math.abs(len(up) - 1)).toBeLessThan(1e-9);
    }
  });

  it('has the same slopes on both sides of an edge between patches, across faces too', () => {
    let worst = 0;
    let checked = 0;
    for (const depth of [0, 3, 9, LEAF - 1]) {
      const N = across(depth);
      for (const face of [0, 2, 5]) {
        const n: Node = { face, depth, i: N - 1, j: N >> 1 };
        const f = patchFrame(n);
        const land = (d: V3) => heightAt(depth + 1, d);
        const mine = patchSlopes(f, R, land);
        for (let b2 = 0; b2 < SLOPES; b2 += 8) {
          const { d } = wayOf(f, GRID, b2 / 2);
          const out = unit(add(d, scaled(sub(wayOf(f, GRID + 1, b2 / 2).d, d), 0.5)));
          const there = nodeOf(out, depth);
          if (!there) continue;
          const g = patchFrame(there.node);
          // (Its slope point there: the other patch's, on its border, at the same place.)
          let [a, b, off] = [0, 0, Infinity];
          for (let t = 0; t < SLOPES; t++)
            for (const [x, y] of [[0, t], [2 * GRID, t], [t, 0], [t, 2 * GRID]] as const) {
              const e = len(sub(wayOf(g, x / 2, y / 2).d, d));
              if (e < off) [a, b, off] = [x, y, e];
            }
          if (off * R > 1e-3) continue;
          const theirs = patchSlopes(g, R, land);
          const k = (j: number, i: number) => (j * SLOPES + i) * 2;
          const u1 = slopeOf(f, d, [mine[k(b2, 2 * GRID)]!, mine[k(b2, 2 * GRID) + 1]!]);
          const u2 = slopeOf(g, d, [theirs[k(b, a)]!, theirs[k(b, a) + 1]!]);
          worst = Math.max(worst, len(sub(u1, u2)));
          checked++;
        }
      }
    }
    expect(checked).toBeGreaterThan(20);
    // (Within a hundredth of a degree: across a face's edge each side's points round it are on its own grid.)
    expect(worst).toBeLessThan(1.7e-4);
  });

  it('tells its vertex shader its quarter, its place in its parent, its slot and its parent’s, exactly', () => {
    for (const slot of [0, 1, 517, PATCHES - 1])
      for (const parent of [-1, 0, 300, PATCHES - 1])
        for (let quarter = 0; quarter < 4; quarter++)
          for (const n of [{ face: 0, depth: 5, i: 6, j: 9 }, { face: 3, depth: 9, i: 7, j: 10 }]) {
            const [code, slots] = [quarterCode(quarter, n), slotCode(slot, parent)];
            // (As terrainGlsl.ts TERRAIN_VS takes them apart, from 32-bit floats.)
            expect(Math.fround(slots)).toBe(slots);
            expect([code & 3, (code >> 2) & 1, (code >> 3) & 1]).toEqual([quarter, n.i & 1, n.j & 1]);
            expect([slots % PATCHES, Math.floor(slots / PATCHES) - 1]).toEqual([slot, parent]);
          }
  });
});

/** The node of a depth a way is in, its face's, and where in it. */
function nodeOf(d: V3, depth: number): { node: Node; a: number; b: number } | null {
  const [x, y, z] = d;
  const [ax, ay, az] = [Math.abs(x), Math.abs(y), Math.abs(z)];
  let face: number, sc: number, tc: number, ma: number;
  if (ax >= ay && ax >= az) [face, sc, tc, ma] = x > 0 ? [0, -z, -y, ax] : [1, z, -y, ax];
  else if (ay >= az) [face, sc, tc, ma] = y > 0 ? [2, x, z, ay] : [3, x, -z, ay];
  else [face, sc, tc, ma] = z > 0 ? [4, x, -y, az] : [5, -x, -y, az];
  const [s, t] = [(sc / ma + 1) / 2, (tc / ma + 1) / 2];
  const N = across(depth);
  const [gx, gy] = [s * N * GRID, t * N * GRID];
  const [i, j] = [Math.min(N - 1, Math.floor(gx / GRID)), Math.min(N - 1, Math.floor(gy / GRID))];
  return { node: { face, depth, i, j }, a: gx - i * GRID, b: gy - j * GRID };
}
