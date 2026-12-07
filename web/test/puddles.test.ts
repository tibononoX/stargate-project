import { deriveEnvironment, type Biome, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { buildMount } from '../src/lib/mount.ts';
import { FLOOD_COVER, levelFor, outlinePath, outlines, puddleCapacity, puddleCover, puddleField, ringSpots, underWater, type PuddleField } from '../src/lib/puddles.ts';

const gate = { cx: 960, top: 54, size: 650 };
const box = { width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080 };
const base: Environment = { ...deriveEnvironment(4242, { front: 'green', mid: 'green', sky: 'blue' }), sky: 'atmosphere' };

function ground(seed: number, biome: Biome = 'forest', mount: Environment['mount'] = 'ramp') {
  const env: Environment = { ...base, biome, mount };
  const m = buildMount({ seed, environment: env, gate, ...box });
  const field = puddleField({ ...m.puddles, seed, biome, view: { width: 1920, height: 1080 }, s: gate.size });
  return { m, field };
}

/** The share of the wettable ground below a level. */
const share = (field: PuddleField, level: number) => field.sorted.filter((h) => h < level).length / field.sorted.length;
/** A loop's area (shoelace) and box. */
function shape(loop: number[]) {
  let area = 0;
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (let k = 0; k < loop.length; k += 2) {
    const j = (k + 2) % loop.length;
    area += loop[k]! * loop[j + 1]! - loop[j]! * loop[k + 1]!;
    minX = Math.min(minX, loop[k]!);
    maxX = Math.max(maxX, loop[k]!);
    minY = Math.min(minY, loop[k + 1]!);
    maxY = Math.max(maxY, loop[k + 1]!);
  }
  return { area: Math.abs(area) / 2, w: maxX - minX, h: maxY - minY, y: (minY + maxY) / 2 };
}

describe('puddles', () => {
  it('fill the lowest hollows first, to the share of the ground asked for', () => {
    const { field } = ground(7);
    for (const cover of [0.01, 0.05, 0.2, 0.6]) expect(share(field, levelFor(field, cover))).toBeCloseTo(cover, 2);
    expect(levelFor(field, 0)).toBe(-Infinity);
    expect(outlines(field, levelFor(field, 0))).toEqual([]);
  });

  it('lie on the near ground only: never above its edge, on the platform or its stairs, even in a flood', () => {
    for (const seed of [3, 7, 11, 19]) {
      const { m, field } = ground(seed);
      const keep = m.puddles.keepOut!;
      const top = Math.min(...m.puddles.edge.map(([, y]) => y));
      for (const loop of outlines(field, levelFor(field, FLOOD_COVER)))
        for (let k = 0; k < loop.length; k += 2) {
          const [x, y] = [loop[k]!, loop[k + 1]!];
          expect(y).toBeGreaterThanOrEqual(top);
          const onPlatform = Math.abs(x - keep.cx) < keep.halfWidth - field.dx && y < keep.bottom - field.dy;
          expect(onPlatform, `seed ${seed} at ${x},${y}`).toBe(false);
        }
    }
  });

  it('are many, irregular (not ellipses), flatter far away, and run together as they fill', () => {
    const { field } = ground(7);
    const few = outlines(field, levelFor(field, 0.04)).map(shape).filter((p) => p.w > 12);
    expect(few.length).toBeGreaterThanOrEqual(4);
    // An ellipse fills π/4 of its box; these shores wander in and out.
    const fills = few.map((p) => p.area / ((Math.PI / 4) * p.w * p.h));
    expect(Math.min(...fills)).toBeLessThan(0.8);
    // Smaller and flatter far away (higher on the screen): seen from eye height.
    const byY = [...few].sort((a, b) => a.y - b.y);
    const half = Math.floor(byY.length / 2);
    const mean = (ps: typeof few, key: 'w' | 'h') => ps.reduce((t, p) => t + p[key], 0) / ps.length;
    expect(mean(byY.slice(0, half), 'h')).toBeLessThan(mean(byY.slice(half), 'h'));
    expect(field.flatAt(700)).toBeLessThan(field.flatAt(1000));
    expect(field.scaleAt(700)).toBeLessThan(field.scaleAt(1000));
    // Fuller, they join: the biggest sheet of water holds more and more of it.
    const biggest = (cover: number) => {
      const areas = outlines(field, levelFor(field, cover)).map((l) => shape(l).area);
      return Math.max(...areas) / areas.reduce((a, b) => a + b, 0);
    };
    expect(biggest(0.4)).toBeGreaterThan(biggest(0.03));
  });

  it('hold as much as the planet allows (by seed and soil); only a flood covers most of the ground', () => {
    // The planet's own (puddleCapacity: no field to build), the same as its field's.
    const caps = Array.from({ length: 30 }, (_, i) => puddleCapacity(i + 1, 'forest'));
    expect(Math.max(...caps) / Math.min(...caps)).toBeGreaterThan(3);
    for (const c of caps) expect(c).toBeLessThan(0.2);
    expect(ground(3).field.capacity).toBe(puddleCapacity(3, 'forest'));
    const mean = (biome: Biome) => Array.from({ length: 12 }, (_, i) => puddleCapacity(i + 1, biome)).reduce((a, b) => a + b, 0) / 12;
    expect(mean('desert')).toBeLessThan(mean('forest'));
    expect(mean('swamp')).toBeGreaterThan(mean('forest'));
    const { field } = ground(7);
    expect(puddleCover(field, 1, 0)).toBeCloseTo(field.capacity, 9);
    expect(puddleCover(field, 0.5, 0)).toBeCloseTo(field.capacity / 2, 9);
    expect(puddleCover(field, 1, 1)).toBe(FLOOD_COVER);
    expect(puddleCover(field, 0, 0)).toBe(0);
  });

  it('stand in a marsh even in dry weather (its still water, in the same irregular hollows)', () => {
    for (const biome of ['swamp', 'lantern'] as const) {
      const { field } = ground(7, biome);
      expect(puddleCover(field, 0, 0)).toBeGreaterThan(0.03);
      expect(outlines(field, levelFor(field, puddleCover(field, 0, 0))).length).toBeGreaterThan(2);
      // Rain raises it from there.
      expect(puddleCover(field, 1, 0)).toBeGreaterThan(puddleCover(field, 0, 0));
    }
    expect(puddleCover(ground(7, 'forest').field, 0, 0)).toBe(0);
  });

  it('are the same for every player, and differ from planet to planet', () => {
    const a = outlinePath(outlines(ground(7).field, levelFor(ground(7).field, 0.05)));
    expect(outlinePath(outlines(ground(7).field, levelFor(ground(7).field, 0.05)))).toBe(a);
    expect(outlinePath(outlines(ground(8).field, levelFor(ground(8).field, 0.05)))).not.toBe(a);
    // A buried gate has no platform: water may stand right up to the ring's foot.
    expect(ground(7, 'forest', 'buried').m.puddles.keepOut).toBeNull();
  });

  it('are known to whoever walks in them: water where it is drawn, none out of it, off the ground or in the dry', () => {
    const { field } = ground(7);
    const level = levelFor(field, 0.08);
    for (const r of ringSpots(field, level, 16)) {
      expect(underWater(field, level, r.x, r.y)).toBe(true);
      expect(underWater(field, -Infinity, r.x, r.y)).toBe(false);
    }
    let [wet, all] = [0, 0];
    for (let j = 1; j < field.rows - 1; j += 3)
      for (let i = 1; i < field.cols - 1; i += 3)
        if (Number.isFinite(field.height[j * field.cols + i]!)) [wet, all] = [wet + (underWater(field, level, field.x0 + i * field.dx, field.y0 + j * field.dy) ? 1 : 0), all + 1];
    expect(wet / all).toBeGreaterThan(0.05);
    expect(wet / all).toBeLessThan(0.11);
    expect(underWater(field, level, -500, 100)).toBe(false);
    expect(underWater(field, level, 400, 1e5)).toBe(false);
  });

  it('ring the water with the rain, well inside it, apart', () => {
    const { field } = ground(7);
    const level = levelFor(field, 0.08);
    const rings = ringSpots(field, level, 16);
    expect(rings.length).toBeGreaterThan(5);
    for (const r of rings) {
      const i = Math.round((r.x - field.x0) / field.dx);
      const j = Math.round((r.y - field.y0) / field.dy);
      expect(field.height[j * field.cols + i]!).toBeLessThan(level);
      expect(r.ry).toBeLessThan(r.rx);
    }
    expect(ringSpots(field, -Infinity, 16)).toEqual([]);
  });
});
