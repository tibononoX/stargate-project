// What lies on the near ground (lib/groundCover.ts): patches of soil, water, snow; the snow piled on what stands there
// (lib/snowCaps.ts); the ground's own things (lib/mount.ts).
import { ATMOSPHERE_PRESETS, BIOMES, deriveEnvironment, type Biome, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { snowHides, snowThreshold } from '../src/lib/glCover.ts';
import { reliefTexels } from '../src/lib/glGround.ts';
import { planLand } from '../src/lib/glLand.ts';
import { SOAKED, hailLook, heightAt, holdNext, lowBox, mistField, planeOf, ruffled, seaLook, snowDepth, snowLook, soilCut, soilLook, waterLook, type Hold } from '../src/lib/groundCover.ts';
import { buildMount } from '../src/lib/mount.ts';
import { levelFor, puddleCover, puddleField } from '../src/lib/puddles.ts';
import { blot, log } from '../src/lib/shapes.ts';
import { capDepth, snowCaps } from '../src/lib/snowCaps.ts';

const view = { width: 1920, height: 1080 };
const edge: [number, number][] = [[0, 545], [1920, 545]];
const field = puddleField({ seed: 95, biome: 'forest', edge, keepOut: null, view, s: 650 });
const grey = { r: 120, g: 120, b: 120 };
const water = (cover: number, patch: object = {}) => waterLook(field, levelFor(field, cover), { clip: 'polygon(0 0)', plane: planeOf(edge, view), line: 545, ground: grey, sky: grey, snow: grey, mist: grey, rain: 0, wind: 0.6, across: 1, temperature: 12, seed: 95, flood: 0, tears: false, settles: true, blown: false, ...patch });

describe('the water on the near ground', () => {
  it('stands where the relief lies under its level, in a box of its own', () => {
    expect(water(0)).toBeNull();
    const w = water(0.05)!;
    expect(w.box).toEqual(lowBox(field, w.level + SOAKED));
    expect(w.box.y).toBeGreaterThan(540);
    expect(heightAt(field, -9999, 0)).toBe(Infinity);
  });

  it('is a mirror only in a dead calm: the least wind ruffles it', () => {
    expect(ruffled(0)).toBe(0);
    expect(ruffled(0.6)).toBe(0);
    expect(ruffled(1.7)).toBeGreaterThan(0.1);
    expect(ruffled(5)).toBeGreaterThan(0.6);
    expect(ruffled(15)).toBeGreaterThan(0.95);
  });

  it('is blown away by a hurricane, shores and all; a marsh’s still water stays, a flood too, ice is fast', () => {
    const puddles = water(puddleCover(field, 1, 0), { tears: true })!;
    expect(puddles.level - puddles.takes).toBeLessThan(field.sorted[0]! - SOAKED);
    expect([puddles.keeps, puddles.tears]).toEqual([false, true]);
    const flood = water(puddleCover(field, 1, 0.6), { tears: true, flood: 0.6 })!;
    expect([flood.takes, flood.keeps]).toEqual([0, true]);
    const marsh = { ...field, standing: 0.05 };
    const still = waterLook(marsh, levelFor(marsh, 0.12), { clip: '', plane: planeOf(edge, view), line: 545, ground: grey, sky: grey, snow: grey, mist: grey, rain: 0, wind: 30, across: 1, temperature: 12, seed: 1, flood: 0, tears: true, settles: false, blown: false })!;
    expect(still.level - still.takes).toBeCloseTo(levelFor(marsh, 0.05), 6);
    expect(still.keeps).toBe(true);
    expect(water(0.05, { tears: true, blown: true, temperature: -9 })).toMatchObject({ tears: false, blown: false });
  });

  it('goes with the next gust once the wind is strong enough, as a mist; the ground then stays bare until the wind has calmed', () => {
    const storm = { tears: true, settles: false, blown: false, rain: 60 };
    const after = (h: Hold | null, w: typeof storm, gust: number, seconds: number) => {
      let mist = 0;
      for (let t = 0; t < seconds; t += 0.05) {
        h = holdNext(h, w, gust, 35 * gust, 0.05);
        mist = Math.max(mist, h.mist);
      }
      return { ...h!, most: mist };
    };
    // A gale not strong enough, or a lull before the gust: it stands.
    expect(after(null, { ...storm, tears: false }, 1.4, 30).left).toBe(1);
    expect(after(null, storm, 0.8, 30).left).toBe(1);
    const gone = after(null, storm, 1.3, 12);
    expect([gone.left, gone.gone, gone.trail]).toEqual([0, true, 0]);
    expect(gone.most).toBeGreaterThan(0.8);
    // No refilling between the gusts, however hard it rains, nor in the gale after them.
    expect(after(gone, storm, 0.6, 60).left).toBe(0);
    expect(after(gone, { ...storm, tears: false }, 1, 60).left).toBe(0);
    // Calm again, it fills, the faster the harder it rains.
    const calm = { tears: false, settles: true, blown: false, rain: 5 };
    expect(after(gone, calm, 1, 5).left).toBeGreaterThan(0.05);
    expect(after(gone, { ...calm, rain: 60 }, 1, 5).left).toBeGreaterThan(2 * after(gone, calm, 1, 5).left);
    expect(after(gone, calm, 1, 60).left).toBe(1);
    // Come to while it blows: as the wind has left it.
    expect(holdNext(null, { ...storm, blown: true }, 1, 30, 0)).toMatchObject({ left: 0, gone: true, mist: 0 });
  });

  it('streams off downwind: nothing upwind of it, thinner the farther it is carried', () => {
    const level = levelFor(field, 0.03);
    const at = (m: ReturnType<typeof mistField>, x: number, y: number, c: 0 | 1) => m.texels[2 * (Math.floor((y - m.y) / 5) * m.cols + Math.floor((x - m.x) / 10)) + c]!;
    const right = mistField(field, planeOf(edge, view), level, 1);
    const left = mistField(field, planeOf(edge, view), level, -1);
    for (const v of right.texels) expect(v).toBeGreaterThanOrEqual(0);
    expect(Math.max(...right.texels)).toBeLessThanOrEqual(1);
    const box = lowBox(field, level)!;
    const y = Math.min(1070, box.y + box.h * 0.6);
    const sum = (m: typeof right, from: number, to: number) => {
      let s = 0;
      for (let x = from; x < to; x += 10) s += at(m, x, y, 1);
      return s;
    };
    // Carried to the right, more of it lies right of where it would to the left.
    expect(sum(right, 1000, 1900)).not.toBeCloseTo(sum(left, 1000, 1900), 1);
    const moment = (m: typeof right) => {
      let w = 0;
      let wx = 0;
      for (let k = 0; k < m.cols * m.rows; k++) (w += m.texels[2 * k + 1]!, (wx += m.texels[2 * k + 1]! * (k % m.cols)));
      return wx / w;
    };
    expect(moment(right)).toBeGreaterThan(moment(left) + 10);
  });

  it('freezes over below freezing, no rain ringing it then; the sea colder, never a mirror', () => {
    expect(water(0.05, { rain: 10 })!.rings).toBeGreaterThan(0);
    expect(water(0.05, { rain: 40 })!.rings).toBeGreaterThan(water(0.05, { rain: 2 })!.rings);
    const ice = water(0.05, { rain: 10, temperature: -8 })!;
    expect([ice.ice, ice.rings]).toEqual([1, 0]);
    const sea = (temperature: number) => seaLook({ clip: '', top: 480, view, sea: grey, sky: grey, snow: grey, rain: 0, wind: 0, across: 1, temperature });
    expect(sea(-5).ice).toBe(0);
    expect(sea(-20).ice).toBe(1);
    expect(ruffled(sea(10).wind)).toBeGreaterThan(0.2);
    expect(sea(10).field).toBeNull();
  });
});

describe('the snow and the soil', () => {
  it('covers more of the ground the more lies, all of it from four fifths on; a dusting piles on nothing', () => {
    // (lib/glCover.ts's `bare` lies between 0.2 and 0.9.)
    expect(snowThreshold(0)).toBeLessThan(0.1);
    for (let a = 0.05; a <= 1; a += 0.05) expect(snowThreshold(a)).toBeGreaterThan(snowThreshold(a - 0.05));
    expect(snowThreshold(0.85)).toBeGreaterThan(0.95);
    expect(snowHides(0.5)).toBe(1);
    expect(snowDepth(0.1)).toBe(0);
    expect(snowDepth(1)).toBe(1);
  });

  it('shows its relief most under a low sun, hardly under a closed sky', () => {
    const look = (altitude: number, sunShows: number) => snowLook(0.8, { field, clip: '', plane: planeOf(edge, view), seed: 1, snow: grey, sky: grey, sun: { across: 0.5, ahead: 0.5, altitude }, sunShows })!;
    expect(look(8, 1).relief).toBeGreaterThan(look(60, 1).relief);
    expect(look(8, 0).relief).toBeLessThan(0.3);
    expect(look(40, 0).glint).toBe(0);
    expect(snowLook(0, { field, clip: '', plane: planeOf(edge, view), seed: 1, snow: grey, sky: grey, sun: { across: 1, ahead: 0, altitude: 30 }, sunShows: 1 })).toBeNull();
  });

  it('has hailstones lying as many as fell, bigger on the worlds of violent storms; none, nothing', () => {
    const hail = (amount: number, power = 1) => hailLook(amount, { field, clip: '', plane: planeOf(edge, view), seed: 1, snow: grey, power });
    expect(hail(0)).toBeNull();
    expect(hail(0.4)!.amount).toBe(0.4);
    expect(hail(0.4, 5)!.size).toBeGreaterThan(1.3 * hail(0.4)!.size);
  });

  it('keeps the snow’s relief whole where water never lies', () => {
    const texels = reliefTexels({ cols: 3, rows: 2, height: new Float32Array([Infinity, 0.5, Infinity, Infinity, Infinity, Infinity]) });
    expect([...texels].filter((_, i) => i % 2 === 0)).toEqual([9, 0.5, 9, 9, 9, 9]);
    expect([...texels].filter((_, i) => i % 2 === 1)).toEqual([0.5, 0.5, 0.5, 0.5, 0.5, 0.5]);
  });

  it('lays patches of soil over the share of the ground asked for', () => {
    expect(soilCut(0.5)).toBeCloseTo(0.5, 2);
    expect(soilCut(0.05)).toBeCloseTo(0.5 - 0.17 * 1.645, 2);
    const look = soilLook([{ fill: 'f0', size: 20, share: 0.1, opacity: 0.5 }], { clip: '', plane: planeOf(edge, view), seed: 1, colorOf: () => grey })!;
    expect(look.layers[0]!.cut).toBeLessThan(0.35);
    expect(soilLook([], { clip: '', plane: planeOf(edge, view), seed: 1, colorOf: () => grey })).toBeNull();
  });
});

describe('the snow piled on what stands', () => {
  const box = [0, 100, 60, 100, 60, 140, 0, 140];

  it('rises from its level tops alone, rounded off at their ends, never half as deep as the thing is high', () => {
    const { shade, lit } = snowCaps([box], 14);
    expect(shade.tris.length).toBeGreaterThan(0);
    expect(shade.tris.length).toBe(shade.rise.length * 2);
    expect(lit.rise.length).toBe(shade.rise.length);
    // All along the top edge (a px sunk in it at most), risen at most its depth.
    for (let i = 1; i < shade.tris.length; i += 2) expect(shade.tris[i]!).toBeLessThan(101);
    expect(Math.min(...shade.rise)).toBeGreaterThanOrEqual(-capDepth(60, 40, 14) - 1e-9);
    expect(Math.min(...shade.rise)).toBeLessThan(-3);
    expect(Math.max(...shade.rise)).toBeCloseTo(0, 9);
    // Either way the outline turns.
    const turned = [0, 100, 0, 140, 60, 140, 60, 100];
    expect(snowCaps([turned], 14).shade.rise.length).toBeGreaterThan(0);
    expect(capDepth(400, 12, 14)).toBe(6);
  });

  it('lies on no steep side, nor on an edge another outline covers', () => {
    expect(snowCaps([[0, 100, 4, 0, 8, 100]], 14).shade.tris).toEqual([]);
    expect(snowCaps([box, [-20, 60, 90, 60, 90, 130, -20, 130]], 14).shade.tris.filter((_, i) => i % 2 === 1).every((y) => y < 62)).toBe(true);
  });

  it('is drawn over its thing, in its own group: raised by how deep the snow is', () => {
    const plan = planLand([{ shapes: [{ d: 'M0,100L60,100L60,140L0,140Z', fill: 'stone', cap: 14 }] }], 200, 200, 1);
    expect(plan.colors.map((c) => ('slot' in c ? c.slot : ''))).toEqual(['stone', 'capShade', 'cap']);
    expect(plan.groups.some((g) => g.cap)).toBe(true);
    const rise = Array.from({ length: plan.translucent.length / 4 }, (_, i) => plan.translucent[4 * i + 3]!);
    expect(Math.min(...rise)).toBeLessThan(0);
  });
});

describe('the ground’s own things round the gate', () => {
  const gate = { cx: 960, top: 54, size: 650 };
  const world = (biome: Biome, mount: Environment['mount']): Environment => ({ ...deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' }), biome, mount, atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, detail: 1 });

  it('lie flat under its water and snow or stand over them; no patch is an oval any more', () => {
    for (const biome of BIOMES)
      for (const mount of ['ramp', 'buried'] as const) {
        const m = buildMount({ seed: 12, environment: world(biome, mount), gate, width: 1920, height: 1080 });
        expect(m.flat.every((s) => s.flat), biome).toBe(true);
        expect(m.shapes.some((s) => s.flat), biome).toBe(false);
        for (const s of m.soils) {
          expect(s.share, biome).toBeLessThanOrEqual(0.22);
          expect(s.size, biome).toBeGreaterThan(0);
        }
      }
    expect(buildMount({ seed: 12, environment: world('tundra', 'buried'), gate, width: 1920, height: 1080 }).soils.length).toBe(2);
    expect(buildMount({ seed: 12, environment: world('tundra', 'buried'), gate, width: 1920, height: 1080 }).flat.length).toBeGreaterThan(0);
  });

  it('gives each patch and each fallen trunk a shape of its own, the same each time', () => {
    expect(blot(100, 50, 40, 5)).toBe(blot(100, 50, 40, 5));
    expect(blot(100, 50, 40, 5)).not.toBe(blot(140, 50, 40, 5).replaceAll('140', '100'));
    const l = log(100, 50, 80, 5, 1);
    expect(l).toEqual(log(100, 50, 80, 5, 1));
    expect(`${l.body}${l.furrows}${l.face}`).not.toMatch(/NaN|undefined/);
  });
});
