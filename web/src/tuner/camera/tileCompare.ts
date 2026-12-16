// How far apart the graphics card's tiles and the processor's are (glTiles.ts against globeMap.ts tileOf; the owner's request, 2026-12-09): the same
// tiles made by both, each number's worst and mean difference, level by level, and how long each takes. From the console of any of the tools' pages:
// (await import('/src/tuner/camera/tileCompare.ts')).compareTiles(3000).then(console.log). The two never agree to the last bit (32 bits against 64, the card's own sines);
// a rule changed in one and not the other shows here as metres.
import { levelSize, TILE, TILE_SIDE, TILE_WATER, tileOf, wayFace, type TileKey, type V3 } from './globeMap.ts';
import { TileMaker } from './glTiles.ts';
import { bedFrom, RIVERS_KEPT, riverFrom, wideFrom } from './valleys.ts';
import { worldMap } from './worldMap.ts';

const NAMES = ['height m', 'warmth', 'rain', 'mountains', 'surface m', 'river', 'salt', 'gravel', ...['one', 'two', 'three'].slice(0, RIVERS_KEPT).flatMap((n) => [`river ${n} m`, 'half width m', 'bed m', 'its number'])];
const N = NAMES.length;
/** One of a tile's numbers as it is told: a river's, unpacked (globeMap.ts NEAR). */
const told = (k: number, v: number) => (k < 8 ? v : (k & 3) === 1 ? wideFrom(v)[0] : (k & 3) === 2 ? bedFrom(v)[0] : (k & 3) === 3 ? riverFrom(v)[0] : v);
export type Compared = { level: number; tiles: number; cardMs: number; listsMs: number; processorMs: number; worst: number[]; mean: number[]; over: number[]; at: string[] };

/** The tiles round a way at a level: so many each way. */
export function tilesRound(d: V3, level: number, each = 1): TileKey[] {
  const [face, s, t] = wayFace(d);
  const T = levelSize(level) / TILE;
  const [ci, cj] = [Math.floor(s * T), Math.floor(t * T)];
  const out: TileKey[] = [];
  for (let j = Math.max(0, cj - each); j <= Math.min(T - 1, cj + each); j++) for (let i = Math.max(0, ci - each); i <= Math.min(T - 1, ci + each); i++) out.push({ level, face, i, j });
  return out;
}

/** Both makers' tiles for a seed, round its gate and (level 1) all over; `ways`: other places to look at. */
export async function compareTiles(seed: number, ways: V3[] = [], levels = [1, 2, 3, 4]): Promise<Compared[] | string> {
  const { map, plan, placed } = worldMap(seed);
  const maker = TileMaker.for(plan, map);
  if (!maker) return 'The card makes no tiles here.';
  // (Its program compiles aside: some seconds the first time.)
  for (let waited = 0; !maker.ready; waited += 50) {
    if (waited > 60_000) return 'Its program did not compile.';
    // Not an animation: waiting for the card's program.
    await new Promise((ok) => setTimeout(ok, 50));
  }
  const gate = placed.up;
  const out: Compared[] = [];
  for (const level of levels) {
    const keys = [gate, ...ways].flatMap((d) => tilesRound(d, level, 1));
    if (level === 1) for (let f = 0; f < 6; f++) keys.push({ level, face: f, i: 0, j: 0 }, { level, face: f, i: 2, j: 3 }, { level, face: f, i: 5, j: 5 });
    const r: Compared = { level, tiles: keys.length, cardMs: 0, listsMs: 0, processorMs: 0, worst: new Array(N).fill(0), mean: new Array(N).fill(0), over: new Array(N).fill(0), at: new Array(N).fill('') };
    for (const key of keys) {
      const [w1, w2] = [new Float32Array(TILE_WATER), new Float32Array(TILE_WATER)];
      const t0 = performance.now();
      const cpu = tileOf(plan, map, key, w1);
      r.processorMs += performance.now() - t0;
      const gpu = maker.tile(key, w2);
      if (!gpu) return 'The card was lost.';
      r.cardMs += maker.last.draw;
      r.listsMs += maker.last.lists;
      for (let c = 0; c < TILE_SIDE * TILE_SIDE; c++)
        for (let k = 0; k < N; k++) {
          // (Its water in blocks of four numbers a cell: globeMap.ts NEAR.)
          const at = k < 4 ? c * 4 + k : ((k >> 2) - 1) * TILE_SIDE * TILE_SIDE * 4 + c * 4 + (k & 3);
          const [own, card] = k < 4 ? [cpu[at]!, gpu[at]!] : [w1[at]!, w2[at]!];
          const diff = Math.abs(told(k, own) - told(k, card));
          r.mean[k] = r.mean[k]! + diff;
          // (How many cells differ by more than a little: a metre, a tenth of a degree, a hundredth.)
          if (diff > (k === 0 || k === 4 || (k >= 8 && (k & 3) !== 3) ? 1 : k === 1 ? 0.15 : 0.01)) r.over[k] = r.over[k]! + 1;
          if (diff > r.worst[k]!) [r.worst[k], r.at[k]] = [diff, `${key.level}/${key.face}/${key.i}/${key.j} cell ${c % TILE_SIDE},${Math.floor(c / TILE_SIDE)}: ${own} against ${card}`];
        }
    }
    const cells = keys.length * TILE_SIDE * TILE_SIDE;
    r.mean = r.mean.map((v) => v / cells);
    r.over = r.over.map((v) => v / cells);
    [r.cardMs, r.listsMs, r.processorMs] = [r.cardMs / keys.length, r.listsMs / keys.length, r.processorMs / keys.length];
    out.push(r);
  }
  return out;
}
/** The same in words. */
export const compared = (rows: Compared[]) =>
  rows.map((r) => `level ${r.level}, ${r.tiles} tiles: card ${r.cardMs.toFixed(1)} ms + lists ${r.listsMs.toFixed(1)} ms, processor ${r.processorMs.toFixed(1)} ms\n` + NAMES.map((n, k) => `  ${n}: worst ${r.worst[k]!.toFixed(3)} (${r.at[k]}), mean ${r.mean[k]!.toFixed(4)}, over ${(100 * r.over[k]!).toFixed(2)} %`).join('\n')).join('\n');
