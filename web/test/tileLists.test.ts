// The finer levels' tiles made on the graphics card (src/tuner/camera/glTiles.ts, tileGlsl.ts; the owner's request, 2026-12-09): what the processor
// packs for it once a tile (tileLists.ts) holds, for every cell of the tile, the very pieces its own loop reads (globeMap.ts tileSetup, valleys.ts);
// its shader's text is whole. The card itself is compared with the processor in a browser (tileCompare.ts): no card here.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { faceWay, levelSize, TILE, TILE_SIDE, TURN_MATRICES, type TileKey, type V3 } from '../src/tuner/camera/globeMap.ts';
import { TileMaker } from '../src/tuner/camera/glTiles.ts';
import { tilesRound } from '../src/tuner/camera/tileCompare.ts';
import { LIST_WIDE, TILE_FS } from '../src/tuner/camera/tileGlsl.ts';
import { LAID_TEXELS, PIECE_TEXELS, tileLists, VOLCANO_TEXELS, type TileLists } from '../src/tuner/camera/tileLists.ts';
import { spotAt, streamsNear, TRIBUTARIES, type Piece } from '../src/tuner/camera/valleys.ts';
import { worldMap } from '../src/tuner/camera/worldMap.ts';

const { map, plan, placed } = worldMap(3000);

/** The pieces the card finds for a river level's cell: looked up as its shader does (tileGlsl.ts listOf). */
function found(lists: TileLists, level: number, d: V3): { count: number; first: number[] } | null {
  const p = spotAt(lists.setup.cutter, level, d);
  for (const r of lists.rects[level]!) {
    if (r.face !== p.face) continue;
    const [x, y] = [p.i - r.i0, p.j - r.j0];
    if (x < 0 || y < 0 || x >= r.w || y >= r.h) continue;
    const e = (r.at + y * r.w + x) * 4;
    const [at, count] = [lists.texels[e]!, lists.texels[e + 1]!];
    return { count, first: [...lists.texels.subarray(at * 4, at * 4 + PIECE_TEXELS * 4)] };
  }
  return null;
}
const packed = (k: Piece) => [k.a[0], k.a[1], k.a[2], k.bedA, k.b[0], k.b[1], k.b[2], k.bedB, k.side, k.floor, k.reach, k.wide, k.pattern + (k.head ? 16 : 0) + (k.last ? 32 : 0) + (k.wave > 0 ? 64 : 0) + 128 * k.stem + (k.joins > 0 ? 2 ** 18 : 0) + 2 ** 19 * Math.round(31 * (k.fed ?? 0)), k.phase, k.into, k.step].map(Math.fround);

describe('a tile’s lists for the graphics card', () => {
  it('hold, for every cell of a tile, the rivers’ and streams’ pieces the processor’s loop reads there', { timeout: 60_000 }, () => {
    // Round the gate at each level, and tiles at a face's edge and a cube's corner (their cells wander onto the next faces).
    const keys: TileKey[] = [1, 2, 3, 4].flatMap((level) => tilesRound(placed.up, level, 0));
    keys.push({ level: 2, face: 0, i: 0, j: 5 }, { level: 1, face: 3, i: 0, j: 0 }, { level: 3, face: 4, i: levelSize(3) / TILE - 1, j: 17 });
    let [checked, withPieces] = [0, 0];
    for (const key of keys) {
      const lists = tileLists(plan, map, key);
      const { cutter, piecesAt, twigs, streams, G } = lists.setup;
      const bad: string[] = [];
      for (let b = 0; b < TILE_SIDE; b += 5)
        for (let a = 0; a < TILE_SIDE; a += 5) {
          const wd = cutter.warp(faceWay(key.face, (key.i * TILE - 1 + a + 0.5) / G, (key.j * TILE - 1 + b + 0.5) / G));
          for (let l = 0; l <= Math.min(TRIBUTARIES, key.level - 1); l++) {
            const own = l === 0 ? piecesAt(wd) : streamsNear(cutter, l, wd, twigs, streams[l - 1]!);
            const got = found(lists, l, wd);
            checked++;
            if (own.length) withPieces++;
            if (!got || got.count !== own.length || (own.length && packed(own[0]!).some((v, n) => v !== got.first[n]))) bad.push(`${key.level}/${key.face}/${key.i}/${key.j} cell ${a},${b} level ${l}`);
          }
        }
      expect(bad).toEqual([]);
      // Its volcanoes, its fans and its mouths, each as many as its set-up has, one after the other.
      expect(lists.volcanoes[1]).toBe(lists.setup.volcanoes.length);
      expect(lists.fans[1]).toBe(lists.setup.fans.length);
      expect(lists.mouths[1]).toBe(lists.setup.mouths.length);
      expect(lists.fans[0]).toBe(lists.volcanoes[0] + lists.volcanoes[1] * VOLCANO_TEXELS);
      expect(lists.mouths[0] + lists.mouths[1] * LAID_TEXELS).toBe(lists.used);
      expect(lists.used).toBeLessThan(LIST_WIDE * 512);
    }
    expect(checked).toBeGreaterThan(2000);
    expect(withPieces).toBeGreaterThan(200);
  });

  it('has a shader whose text is whole, every number of it given by the maker', () => {
    expect(TILE_FS.startsWith('#version 300 es')).toBe(true);
    expect(TILE_FS).not.toMatch(/undefined|NaN|\[object/);
    // (Its land never filled up to a river's bed after its valleys are cut, as the processor's: globeMap.ts tileOf, terrainValleys.test.ts.)
    expect(TILE_FS).not.toMatch(/valley\.bed - h/);
    expect(TILE_FS.split('{').length).toBe(TILE_FS.split('}').length);
    expect(TILE_FS.match(/mat3\(/g)).toHaveLength(TURN_MATRICES.length);
    // Each uniform it names is set by glTiles.ts, and each one set is named.
    const named = [...TILE_FS.matchAll(/^uniform \w+ (u_\w+)/gm)].map((m) => m[1]!);
    const maker = readFileSync(new URL('../src/tuner/camera/glTiles.ts', import.meta.url), 'utf8');
    const set = [...new Set([...maker.matchAll(/'(u_\w+)'/g)].map((m) => m[1]!))];
    expect(named.filter((u) => !set.includes(u))).toEqual([]);
    expect(set.filter((u) => !named.includes(u))).toEqual([]);
    expect(named.length).toBeGreaterThan(25);
  });

  it('stays cheap to compile: each big routine called from one place, the noise from few (Windows’ compiler pastes each call in whole)', () => {
    // (7.4 s to compile with the noise called from 30 places and a mouth's shape from two, 3.1 s as it is: Firefox compiles on the thread that
    // draws its canvases, and again at every load.)
    const calls = (name: string) => TILE_FS.split(name + '(').length - 2;
    for (const once of ['fbm', 'shaped', 'valleys', 'districtLake', 'domesAt', 'volcano', 'listOf']) expect(calls(once), once).toBe(1);
    expect(calls('noise3')).toBeLessThanOrEqual(10);
    // (Seven planes of the first level, each read once: the seventh its coasts', 2.14.)
    expect(calls('plane')).toBeLessThanOrEqual(7);
    // Its loops' ends the compiler cannot count: none of the lattices' copied out.
    expect(TILE_FS).toContain('uniform int u_zero;');
    expect(TILE_FS.match(/\+ u_zero/g)!.length).toBeGreaterThanOrEqual(4);
    // One picture a draw, its land then its water: a program that writes two at once is compiled again at its first draw (ANGLE on Direct3D:
    // 6 s more in Floorp, the worker held meanwhile; measured there, 2026-12-09).
    expect(TILE_FS.match(/\bout vec4\b/g)).toHaveLength(1);
    expect(TILE_FS).not.toContain('layout(location');
    expect(TILE_FS).toContain('o_tile = u_pass == 0 ? land : water;');
  });

  it('makes none where there is no card: the processor’s tiles stay', () => {
    expect(TileMaker.for(plan, map)).toBeNull();
  });
});
