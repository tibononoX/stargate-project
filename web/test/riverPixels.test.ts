// A river as each pixel draws it (riverPixels.ts; docs/DETAIL_PLAN.md phase 2): the same from its bank as from 10 km up. Its numbers kept and read back; its water, its threads and its bare bed the land's own rule's
// (nearWater.ts), and as much of them however wide the pixel; where each number lies in the slopes' atlas; the card's the same.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { FS_PACK, SLOPES_AT_GLSL } from '../src/tuner/camera/glLandOnce.ts';
import { bankOf, bedOf, NO_WATER_HERE, ownOf, RIVERS_AT, waterOn, WETNESS } from '../src/tuner/camera/nearWater.ts';
import { GRID } from '../src/tuner/camera/quadtree.ts';
import { BY_PIECE, hides, HIDES, RIVER_KEPT_GLSL, RIVER_PIXEL_GLSL, riverLook, secondAt, SLOT, slotFrom, slotPacked, type Slot, WHOSE_BIT } from '../src/tuner/camera/riverPixels.ts';
import { RIVERS_BY_BIT, SLOPES, waterFrom, waterPacked } from '../src/tuner/camera/terrain.ts';
import { MAKER_FS } from '../src/tuner/camera/terrainGlsl.ts';

/** How deep its water is there by the land's own rule, its bed held whole. */
const own = (off: number, W: number, threads: number, lies: readonly [number, number]) => {
  const w = Float32Array.from(NO_WATER_HERE);
  w.set([off, W, 0, 1, threads, 0], RIVERS_AT[0]!);
  return waterOn(w, 100, lies, 0.001, { ...WETNESS }).depth;
};
const KINDS = [[1.8, 0], [4.4, 0], [15, 0], [150, 0], [22, 1], [80, 1], [22, 0.5], [90, -1]] as const;
/** Where a river's threads may lie across it, as their noises go: evenly over both. */
const LIES: [number, number][] = [-0.8, -0.3, 0.2, 0.7].flatMap((a) => [-0.9, -0.4, 0.1, 0.6].map((b): [number, number] => [a, b]));
const sum = (from: number, to: number, n: number, f: (x: number) => number) => (Array.from({ length: n }, (_, k) => f(from + ((k + 0.5) * (to - from)) / n)).reduce((a, b) => a + b, 0) * (to - from)) / n;

describe('a river in each pixel', () => {
  it('is kept in 32 bits: how far off its middle to a 60th of its half width by its banks, the side it is on always', () => {
    for (const wide of [0.3, 1.5, 6, 45, 700])
      for (const u of [-390, -20, -1.02, -1, -0.4, 0, 0.3, 1, 1.02, 3, 60, 390]) {
        const s: Slot = { off: u * wide, wide, id: 5, threads: -1, lie: 0.5, runs: 2 };
        const got = slotFrom(slotPacked(s));
        expect(got.wide / wide).toBeGreaterThan(0.92);
        expect(got.wide / wide).toBeLessThan(1.09);
        expect(Math.abs(got.off - s.off)).toBeLessThan((wide / 60) * Math.max(1, Math.abs(u)));
        expect(Math.sign(Math.round((1000 * got.off) / wide))).toBe(Math.sign(u));
        expect([got.id, got.threads, got.runs]).toEqual([5, -1, 2]);
        expect(got.lie).toBeCloseTo(0.5, 1);
      }
    expect(slotFrom(0).id).toBe(0);
    // (The last three bits of which it is; the rest with its water's.)
    for (let id = 0; id <= SLOT.ids; id++) expect(slotFrom(slotPacked({ off: 3, wide: 9, id, threads: 1 / 3, lie: -1, runs: 1 })).id).toBe(id & 7);
  });

  it('hides of its bed what the painter has it hide, from bank to bank', () => {
    for (const deep of [0.3, 0.6, 1, 2, 5, 12]) expect(hides(deep)).toBeCloseTo(sum(0, 1, 400, (t) => 1 - Math.exp(-HIDES * deep * (1 - t * t))), 1);
  });

  it('is the land’s own rule’s under a pixel finer than it: its water as deep, as wide', () => {
    // (One whose second thread is still coming in as a whole alone, below.)
    for (const [W, threads] of KINDS.filter(([, t]) => Math.abs(t) !== 0.5))
      for (const lies of LIES)
        for (let x = -3 * W; x <= 3 * W; x += W / 7) {
          const [deep, look] = [own(x, W, threads, lies), riverLook(x, W / 2000, W, threads, lies)];
          // (Not at its very edge.)
          if (Math.abs(deep) < 0.05) continue;
          expect(look.depth > 0, `${W} ${threads} ${lies} ${x}`).toBe(deep > 0);
          if (deep > 0) expect(look.share, `${W} ${threads} ${lies} ${x}`).toBeCloseTo(1 - Math.exp(-HIDES * deep), 1);
          else expect(look.share).toBe(0);
        }
  });

  it('is as much water, and as much bare bed, however wide the pixel: never a brook that swells from 800 m up and thins from 5 km', () => {
    for (const [W, threads] of KINDS) {
      const of = (w: number, what: 'share' | 'bare') => LIES.reduce((t, lies) => t + sum(-4 * W - w, 4 * W + w, 900, (x) => riverLook(x, w, W, threads, lies)[what]), 0) / LIES.length;
      const [water, bed] = [of(W / 50, 'share'), of(W / 50, 'bare')];
      expect(water).toBeGreaterThan(0.5 * ownOf(W, threads));
      for (const w of [W / 10, W / 4, W / 2, W, 2 * W, 5 * W, 20 * W]) {
        expect(of(w, 'share') / water, `${W} ${threads}, a pixel of ${w} m`).toBeGreaterThan(0.88);
        expect(of(w, 'share') / water, `${W} ${threads}, a pixel of ${w} m`).toBeLessThan(1.12);
        if (threads === 1) expect(Math.abs(of(w, 'bare') / bed - 1), `${W}, a pixel of ${w} m`).toBeLessThan(0.12);
      }
    }
  });

  it('is told as water where nearly all of a pixel is, else as its bank, never as its reeds between', () => {
    for (const W of [3, 6, 15]) {
      const bank = bankOf(W);
      expect(riverLook(0, W, W, 0, [0, 0]).depth).toBeGreaterThan(0.1);
      for (const w of [5 * W, 20 * W]) expect(riverLook(0, w, W, 0, [0, 0]).depth).toBeLessThan(-bank);
    }
    // (A braided one's: its bars.)
    expect(riverLook(0, 200, 22, 1, [0, 0]).depth).toBeLessThan(-0.3);
  });

  it('lies beside its piece’s slopes: each point’s first river at that point, its second where no other has anything', () => {
    const at = new Map<string, string>();
    for (let j = 0; j <= GRID; j++)
      for (let i = 0; i <= GRID; i++)
        for (const [k, [x, y]] of [[2 * i, 2 * j], secondAt(i, j)].entries()) {
          expect(x! >= 0 && y! >= 0 && x! < SLOPES && y! < SLOPES).toBe(true);
          expect(at.get(`${x} ${y}`), `${i} ${j} ${k}`).toBeUndefined();
          at.set(`${x} ${y}`, `${i} ${j} ${k}`);
        }
    // (The maker's own way back, from a place of the atlas to whose it is: run here as it is written.)
    const line = MAKER_FS.slice(MAKER_FS.indexOf('if (e == ivec2(0)) river'), MAKER_FS.indexOf('o = uvec4(slopeAt(t, false)'));
    expect(line).toContain(`ivec2(${2 * GRID}, 2 * (p.x + ${GRID} * p.y)) + 1`);
    for (const [place, whose] of at) {
      const [x, y] = place.split(' ').map(Number) as [number, number];
      const [px, py] = [x >> 1, y >> 1];
      const back = !(x & 1) && !(y & 1) ? `${px} ${py} 0` : !(y & 1) ? `${px} ${py} 1` : x & 1 && py < 2 && (py === 0 || px === 0) ? `${GRID} ${px + GRID * py} 1` : '';
      expect(back, place).toBe(whose);
    }
    // (Which they are, whether one is by it: bits its water leaves free.)
    for (const depth of [-60, -0.4, 0, 12]) expect(waterPacked(depth, 3 / 127, 0.4, -1.3) & (2 ** (RIVERS_BY_BIT + 1) - 2 ** WHOSE_BIT)).toBe(0);
    expect(waterFrom(waterPacked(-5, 3 / 127, 0, 0))[1]).toBeCloseTo(3 / 127, 6);
  });

  it('is drawn on the card by the same rule, near and far, with no sampler more than the near land has room for', () => {
    expect(MAKER_FS).toContain(RIVER_KEPT_GLSL);
    expect(MAKER_FS).toContain('lastRivers = riversKept(water, lies, px);');
    for (const glsl of [RIVER_KEPT_GLSL, RIVER_PIXEL_GLSL('a')]) {
      expect(glsl).not.toContain('${');
      expect(glsl).not.toContain('NaN');
      expect(glsl).not.toContain('sampler');
    }
    expect(FS_PACK).toContain('riversOver(v_slots.x');
    expect(SLOPES_AT_GLSL.match(/uniform highp usampler2D/g)!.length).toBe(1);
    for (const v of [HIDES, BY_PIECE[0], BY_PIECE[1]]) expect(RIVER_PIXEL_GLSL('a')).toContain(String(v));
    // (Its share of a pixel kept, not a step: nearWaterPaint.ts.)
    expect(readFileSync(new URL('../src/tuner/camera/nearWaterPaint.ts', import.meta.url), 'utf8')).toContain('shareK_ / max(waterK_, 1e-3)');
    expect(bedOf(10, 1)).toBeCloseTo(25, 6);
  });
});
