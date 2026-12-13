// The ground at one's feet (docs/PLANET_TERRAIN_PLAN.md phase 5): what one stands on is the planet terrain's finest pieces' triangles (land.ts groundAt),
// their corners read as the graphics card's height maker reads them; the map's place there read exactly between nine points a patch (terrain.ts
// exactRead), not by the card's own 32-bit way, some half a metre off.
import { describe, expect, it } from 'vitest';
import { flatAt, planet, wayTo } from '../src/tuner/camera/globe.ts';
import { faceWay, offMap, onMap } from '../src/tuner/camera/globeMap.ts';
import { GROUND_BLOCK, groundAt, groundPatch, heightAt, walked } from '../src/tuner/camera/land.ts';
import { bulgeAt } from '../src/tuner/camera/bulges.ts';
import { GRID, LEAF, across, nodeAt, type Node } from '../src/tuner/camera/quadtree.ts';
import { BORDER, EXACT_FROM, exactAt, exactRead, mapCellOf } from '../src/tuner/camera/terrain.ts';

/** The finest grid's corner of a face (i, j: whole steps), as a place of the flat land. */
const whole = GRID * across(LEAF);
const cornerAt = (face: number, i: number, j: number) => flatAt(offMap(planet().turn, faceWay(face, i / whole, j / whole)));

describe('the ground at one’s feet', () => {
  it('is the finest pieces’ triangles, each square cut along its main diagonal, its corners the land there', { timeout: 60_000 }, () => {
    const p = planet();
    expect(walked.leaf).toBe(true);
    let worst = 0;
    let n = 0;
    // (Round the gate, a few hundred metres off and some kilometres: where one walks.)
    for (const [cx, cz, r] of [[0, 0, 30], [250, -120, 60], [-2800, 900, 80], [41_000, 17_000, 80]] as const)
      for (let k = 0; k < 120; k++) {
        const [x, z] = [cx + r * Math.cos(k * 2.4) * ((k % 7) / 7), cz + r * Math.sin(k * 2.4) * ((k % 5) / 5)];
        const { node, a, b } = nodeAt(onMap(p.turn, wayTo(x, z)), LEAF);
        const [i, j] = [Math.floor(a), Math.floor(b)];
        const [u, v] = [a - i, b - j];
        const h = (di: number, dj: number) => {
          const c = cornerAt(node.face, node.i * GRID + i + di, node.j * GRID + j + dj);
          return heightAt(c.x, c.z);
        };
        const want = u >= v ? h(0, 0) + (h(1, 0) - h(0, 0)) * u + (h(1, 1) - h(1, 0)) * v : h(0, 0) + (h(1, 1) - h(0, 1)) * u + (h(0, 1) - h(0, 0)) * v;
        // (And the ground pushed up round the gate's legs and the DHD over them: bulges.ts.)
        worst = Math.max(worst, Math.abs(groundAt(x, z) - bulgeAt(x, z) - want));
        n++;
      }
    // (Without the map's finer levels, as here, heightAt reads the first map as the terrain does: the same, to the float.)
    expect(n).toBe(480);
    expect(worst).toBeLessThan(1e-6);
  });

  it('has no step: across its squares, its pieces and the gate, the ground stays whole', { timeout: 60_000 }, () => {
    planet();
    let worst = 0;
    for (let k = 0; k < 4000; k++) {
      const [x, z] = [Math.cos(k * 1.7) * (k % 300), Math.sin(k * 2.9) * (k % 300)];
      const [dx, dz] = [1e-4 * Math.cos(k), 1e-4 * Math.sin(k)];
      worst = Math.max(worst, Math.abs(groundAt(x + dx, z + dz) - groundAt(x, z)));
    }
    // (A tenth of a millimetre apart: no more than its slope over it.)
    expect(worst).toBeLessThan(2e-4);
    // (On the gate's own ground: flat within 1°, as heightAt there, the gate at its ground.)
    expect(Math.abs(groundAt(0, 0))).toBeLessThan(0.01);
  });

  it('stands the grass on it exactly: a patch read as turf.ts TUFT_VS reads it is the ground, the finest grid’s or the old one’s', { timeout: 60_000 }, () => {
    planet();
    const B = GROUND_BLOCK;
    /** TUFT_VS's reading of a patch (4 m) at a place in it. */
    const read = (p: Float32Array, rx: number, rz: number) => {
      // (As the shader: its matrix's columns are a_toGrid.xy and .zw; the grid's place is a_g0.xy, its corners from a_g0.z on.)
      const [gx, gy] = [p[8]! + p[4]! * rx + p[6]! * rz, p[9]! + p[5]! * rx + p[7]! * rz];
      const [ci, cj] = [Math.min(B - 2, Math.max(0, Math.floor(gx))), Math.min(B - 2, Math.max(0, Math.floor(gy)))];
      const [fx, fy] = [gx - ci, gy - cj];
      const h = (k: number, l: number) => p[10 + (cj + l) * B + ci + k]!;
      return fx >= fy ? h(0, 0) + (h(1, 0) - h(0, 0)) * fx + (h(1, 1) - h(1, 0)) * fy : h(0, 0) + (h(1, 1) - h(0, 1)) * fx + (h(0, 1) - h(0, 0)) * fy;
    };
    for (const leaf of [true, false]) {
      walked.leaf = leaf;
      let worst = 0;
      for (let k = 0; k < 60; k++) {
        const [x0, z0] = [4 * Math.round(Math.cos(k * 1.3) * (k * 5)), 4 * Math.round(Math.sin(k * 0.7) * (k * 5))];
        const p = new Float32Array(48);
        groundPatch(x0, z0, 4, p, 4);
        for (let r = 0; r < 25; r++) {
          const [rx, rz] = [((r * 0.37) % 1) * 4, ((r * 0.61) % 1) * 4];
          // (The bulges added as the shader adds them.)
          worst = Math.max(worst, Math.abs(read(p, rx, rz) + bulgeAt(x0 + rx, z0 + rz) - groundAt(x0 + rx, z0 + rz)));
        }
      }
      // (Its grid a straight map of the flat land over 4 m: a hundredth of a millimetre.)
      expect(worst, leaf ? 'the finest grid' : 'the old one').toBeLessThan(1e-4);
    }
    walked.leaf = true;
  });

  it('reads the map exactly between nine points a patch: a hundred-thousandth of a cell off at the finest, a thousandth from EXACT_FROM', () => {
    const p = planet();
    const radiusKm = p.map.radiusKm;
    const most = new Map<number, number>();
    let none = 0;
    for (let depth = EXACT_FROM; depth <= LEAF; depth++)
      for (let k = 0; k < 24; k++) {
        const face = k % 6;
        const N = across(depth);
        const node: Node = { face, depth, i: Math.floor(N * ((k * 0.37 + 0.05) % 1)), j: Math.floor(N * ((k * 0.61 + 0.11) % 1)) };
        const e = exactRead(node, radiusKm, p.turn);
        if (!e) {
          none++;
          continue;
        }
        for (let b = -BORDER; b <= GRID + BORDER; b += 3)
          for (let a = -BORDER; a <= GRID + BORDER; a += 3) {
            const [f, x, y] = mapCellOf(faceWay(face, (node.i * GRID + a) / (GRID * N), (node.j * GRID + b) / (GRID * N)), radiusKm);
            expect(f).toBe(e.face);
            const [ex, ey] = exactAt(e, a, b);
            most.set(depth, Math.max(most.get(depth) ?? 0, Math.hypot(ex - x, ey - y)));
          }
      }
    expect(none).toBeLessThan(6);
    // (A cell of the finest level is some 0.5 km: 1e-5 of it is 5 mm.)
    expect(most.get(LEAF)!).toBeLessThan(1e-5);
    expect(most.get(LEAF - 1)!).toBeLessThan(1e-4);
    for (const [, m] of most) expect(m).toBeLessThan(1e-3);
  });
});
