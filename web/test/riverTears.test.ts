// The land never tears beside a river (docs/DETAIL_PLAN.md phase 1; the owner's video, 2026-12-16: "The cliffs draw weird waves"): walked in small steps through river country,
// what its rivers make of the land changes by as much as a valley's side may rise, never all at once, wherever one river is nearer than another or is no longer known of.
import { describe, expect, it } from 'vitest';
import { aside, faceWay, LEVELS, levelSize, TILE, TILE_WATER, tileOf, tileSetup, wayFace, type V3 } from '../src/tuner/camera/globeMap.ts';
import { Lod } from '../src/tuner/camera/lod.ts';
import { BANKS, banksAt, waterOn, WETNESS, type WaterHere } from '../src/tuner/camera/nearWater.ts';
import { MAKER_FS } from '../src/tuner/camera/terrainGlsl.ts';
import { TILE_FS } from '../src/tuner/camera/tileGlsl.ts';
import { GROWN_FS } from '../src/tuner/camera/treePlacesGlsl.ts';
import { crossing, NARROWEST, streamsNear, TRIBUTARIES, type Piece } from '../src/tuner/camera/valleys.ts';
import { worldMap } from '../src/tuner/camera/worldMap.ts';

const RAD = Math.PI / 180;
const wayOf = (latitude: number, longitude: number): V3 => [Math.cos(latitude * RAD) * Math.cos(longitude * RAD), Math.sin(latitude * RAD), Math.cos(latitude * RAD) * Math.sin(longitude * RAD)];
const STEP = 10;

/** The jumps along lines across the tile a way is in: where the land its rivers make, or what they let be of its hills, changes in one step by far more than in the steps beside it. */
export function tearsIn(seed: number, ways: readonly V3[], lines = 12) {
  const { map, plan } = worldMap(seed);
  const G = levelSize(LEVELS);
  const cellM = ((Math.PI / 2) * map.radiusKm * 1000) / G;
  const jumps: number[] = [];
  let km = 0;
  for (const way of ways) {
    const [face, s, t] = wayFace(aside(way, map.radiusKm));
    const [i, j] = [Math.floor((s * G) / TILE), Math.floor((t * G) / TILE)];
    const lod = new Lod(map);
    const water = new Float32Array(TILE_WATER);
    lod.add({ level: LEVELS, face, i, j }, tileOf(plan, map, { level: LEVELS, face, i, j }, water), 0, water);
    const high = new Float32Array(9);
    const at = (x: number, y: number) => {
      const w: WaterHere = lod.waterWhole(face, x, y, LEVELS);
      const h = lod.whole(face, x, y, LEVELS, faceWay(face, (x + 0.5) / G, (y + 0.5) / G), high)[0]!;
      const b = banksAt(w, h, { ...BANKS });
      return b.base + 150 * b.hills - waterOn(w, 0, [0, 0], 1e-3, { ...WETNESS }).ground * -1;
    };
    const n = Math.floor(((TILE - 4) * cellM) / STEP);
    for (let k = 0; k < lines; k++)
      for (const flip of [false, true]) {
        const across = 2 + ((k + 0.37) * (TILE - 4)) / lines;
        const v = Array.from({ length: n }, (_, m) => {
          const along = 2 + (m * STEP) / cellM;
          return flip ? at(i * TILE + across, j * TILE + along) : at(i * TILE + along, j * TILE + across);
        });
        km += (n * STEP) / 1000;
        for (let m = 2; m < n - 1; m++) {
          const jump = Math.abs(v[m]! - v[m - 1]!) - Math.max(Math.abs(v[m - 1]! - v[m - 2]!), Math.abs(v[m + 1]! - v[m]!));
          if (jump > 8) jumps.push(Math.round(jump));
        }
      }
  }
  return { km: Math.round(km), jumps: jumps.sort((a, b) => b - a) };
}

describe('the land beside its rivers', { timeout: 120_000 }, () => {
  it('never tears at the places where it did: the video’s cliffs, the wall across the frozen river, by the gate', () => {
    // (Before, on these same lines: 28 jumps, the highest 750 m; 24, 86 m; 36, 116 m.)
    for (const at of [[-10.105, -72.682], [-2.797, -42.757], [-10.253, -72.945]] as const) expect(tearsIn(3000, [wayOf(at[0], at[1])]).jumps, at.join()).toEqual([]);
  });
  it('nor on other worlds, where their rivers meet', () => {
    for (const seed of [7, 305, 901, 2008]) {
      const { map, plan } = worldMap(seed);
      const S = map.size;
      const meet = Array.from({ length: 6 * S * S }, (_, c) => c).filter((c) => plan.water.flow[c]! > 0 && !plan.water.ocean[c] && plan.valleys.upFrom[c + 1]! - plan.valleys.upFrom[c]! > 1);
      const ways = [0.1, 0.35, 0.6, 0.85].map((k) => meet[Math.floor(k * meet.length)]!).map((c) => faceWay(Math.floor(c / S / S), ((c % S) + 0.5) / S, ((Math.floor(c / S) % S) + 0.5) / S));
      // (A steep bank may bend by so much from one step to the next: 305's 14 m.)
      for (const jump of tearsIn(seed, ways, 6).jumps) expect(jump, String(seed)).toBeLessThan(20);
    }
  });
  it('has no river over another: each that meets one ends there, its bed that one’s (the owner: "they merge at a confluence and continue downstream as a single channel")', () => {
    // (Before, one piece in twenty crossed another: 5, 9 and 4 at these three places, 8, 4 and 4 on the other worlds.)
    const places: [number, V3][] = [[3000, wayOf(-10.105, -72.682)], [3000, wayOf(-2.797, -42.757)], [3000, wayOf(-10.253, -72.945)], [305, wayOf(10, 10)], [901, wayOf(-20, 100)], [2008, wayOf(10, 10)]];
    let met = 0;
    let fed = 0;
    for (const [seed, way] of places) {
      const { map, plan } = worldMap(seed);
      const G = levelSize(LEVELS);
      const [face, s, t] = wayFace(aside(way, map.radiusKm));
      const key = { level: LEVELS, face, i: Math.floor((s * G) / TILE), j: Math.floor((t * G) / TILE) };
      const set = tileSetup(plan, map, key);
      const middle = set.cutter.warp(faceWay(face, (key.i + 0.5) * (TILE / G), (key.j + 0.5) * (TILE / G)));
      const pieces = new Map<string, Piece>();
      for (let k = 0; k < 144; k++) {
        const d = set.cutter.warp(faceWay(face, (key.i * TILE + ((k % 12) + 0.5) * (TILE / 12)) / G, (key.j * TILE + (Math.floor(k / 12) + 0.5) * (TILE / 12)) / G));
        for (const near of [set.piecesAt(d), ...Array.from({ length: TRIBUTARIES }, (_, l) => streamsNear(set.cutter, l + 1, d, set.twigs, set.streams[l]!))]) for (const p of near) if (p.wide >= NARROWEST) pieces.set([...p.a, ...p.b].join(), p);
      }
      const all = [...pieces.values()];
      expect(all.length).toBeGreaterThan(40);
      for (const [n, p] of all.entries()) {
        for (const q of all.slice(n + 1)) {
          if (p.stem === q.stem) continue;
          const x = crossing(p.a, p.b, q.a, q.b);
          expect(x !== null && x.every((v) => v > 0.01 && v < 0.99), `${seed}: ${p.stem} over ${q.stem}`).toBe(false);
        }
        // Where it ends in another, that one is, at that bed; one fed at its source begins where that stream comes to it, no narrower and no higher (its bed lay dry under a full stream, 2026-12-16).
        const from = (e: V3, q: Piece) => {
          const v = [0, 1, 2].map((n) => q.b[n]! - q.a[n]!);
          const t = Math.min(1, Math.max(0, v.reduce((sum, x, n) => sum + x * (e[n]! - q.a[n]!), 0) / v.reduce((sum, x) => sum + x * x, 0)));
          // (A long piece is a chord under the ground: what is asked is how far aside.)
          const on = v.map((x, n) => q.a[n]! + t * x);
          return { off: Math.hypot(...on.map((x, n) => x / Math.hypot(...on) - e[n]!)) * map.radiusKm * 1000, bed: q.bedA + (q.bedB - q.bedA) * t };
        };
        const inTile = (e: V3) => Math.hypot(...e.map((x, n) => x - middle[n]!)) * map.radiusKm * 1000 < 0.5 * TILE * (((Math.PI / 2) * map.radiusKm * 1000) / G);
        if (p.last && p.into && inTile(p.b)) {
          const at = all.filter((q) => q.stem === p.into).map((q) => from(p.b, q)).sort((x, y) => x.off - y.off)[0];
          expect(at && at.off < 5 && Math.abs(at.bed - p.bedB) < 1, `${seed}: ${p.stem} into ${p.into}, ${at?.off} m off`).toBe(true);
          met++;
        }
        if (p.fed && inTile(p.a)) {
          const upper = all.find((q) => q !== p && q.stem === p.stem && from(p.a, q).off < 1);
          fed++;
          expect(upper && p.fed * p.wide > upper.wide - p.wide / 31 && Math.abs(upper.bedB - p.bedA) < 1, `${seed}: ${p.stem} from its stream`).toBe(true);
        }
      }
    }
    expect(met).toBeGreaterThan(20);
    expect(fed).toBeGreaterThan(2);
  });
  it('is read on the card by the same rule, its numbers all written in', () => {
    for (const text of [MAKER_FS, GROWN_FS, TILE_FS]) expect(text).not.toContain('${');
    for (const text of [MAKER_FS, GROWN_FS]) expect(text).toContain('Water_ read = waterThere(i == 7);');
    expect(TILE_FS).toContain('void besides(int at,');
  });
});
