// The 3D planet viewer's baked ground (src/tuner/system/surfaceTexture.ts; the owner's requests, 2026-12-09): its faces, made from a finer level's tiles
// and the faces next to them, continuous across the cube's edges; its smaller copies; read between its texels and its copies. And Apply (Tuning.tsx).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { faceWay, levelSize, mapAt, TILE, TILE_SIDE, tileId, wayFace, WET, type TileKey, type V3 } from '../src/tuner/camera/globeMap.ts';
import { Lod } from '../src/tuner/camera/lod.ts';
import { changesOf } from '../src/tuner/planet3d/Tuning.tsx';
import { madeOf } from '../src/tuner/system/made.ts';
import { paletteOf } from '../src/tuner/system/surface.ts';
import { SurfaceBake } from '../src/tuner/system/surfaceBake.ts';
import type { FromBake, ToBake } from '../src/tuner/system/surfaceWorker.ts';
import { Baked, bakeFace, FaceGrids, mipsOf, SIDE as BAKED_SIDE, tilesFor } from '../src/tuner/system/surfaceTexture.ts';
import { finerThanBaked } from '../src/tuner/system/globeGl.ts';

const SEED = 3000;
const SIDE = 64;
const made = madeOf(SEED, 32);
const { map } = made;
const p = paletteOf(made);
/** Its six faces from its first level (its tiles' level is the workers'), and their copies. */
const baked = new Baked(SIDE, 1);
for (let f = 0; f < 6; f++)
  baked.faces[f] = mipsOf(
    bakeFace(f, SIDE, p, (q, m, w) => (mapAt(map.cells, map.size, q, m), mapAt(map.wet, map.size, q, w)), (d, k) => mapAt(map.climate, map.size, d, k)),
    SIDE,
  );
const unit = (v: V3): V3 => {
  const l = Math.hypot(...v);
  return [v[0] / l, v[1] / l, v[2] / l];
};

describe('its baked ground', () => {
  it('runs on across the cube’s edges: the texels each side of an edge as alike as two texels next to each other within a face', () => {
    const px = new Uint8ClampedArray(4);
    const colour = (d: V3) => (baked.sample(d, px, 0, 0), [px[0]!, px[1]!, px[2]!]);
    const apart = (a: number[], b: number[]) => Math.hypot(a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!);
    const step = 1.5 / SIDE;
    const [across, within]: [number[], number[]] = [[], []];
    for (let f = 0; f < 6; f++)
      for (let k = 0; k < 40; k++) {
        const t = (k + 0.5) / 40;
        // (Its left edge: a texel's width in from it, and as far past it, on the next face.)
        across.push(apart(colour(faceWay(f, step / 2, t)), colour(faceWay(f, -step / 2, t))));
        within.push(apart(colour(faceWay(f, 0.5 + step / 2, t)), colour(faceWay(f, 0.5 - step / 2, t))));
      }
    const mean = (v: number[]) => v.reduce((a, b) => a + b, 0) / v.length;
    expect(mean(across)).toBeLessThan(2 * mean(within) + 4);
  });

  it('keeps its smaller copies down to 8 texels a side, each four texels in one in linear light', () => {
    const mips = baked.faces[0]!;
    expect(mips.map((m) => Math.sqrt(m.length / 4))).toEqual([64, 32, 16, 8]);
    // (Black and white side by side are lighter than their bytes' mean: their light's.)
    const big = new Uint8ClampedArray(16 * 16 * 4);
    for (let i = 0; i < 16 * 16; i++) big.set((i + Math.floor(i / 16)) % 2 ? [255, 255, 255, 255] : [0, 0, 0, 255], i * 4);
    const half = mipsOf(big, 16)[1]!;
    expect(half[0]).toBeGreaterThan(170);
    expect(half[0]).toBeLessThan(200);
  });

  it('is read from the copy whose texels are as big as a pixel: seen from far, its copies’ mean', () => {
    const px = new Uint8ClampedArray(4);
    const d = faceWay(4, 0.5, 0.5);
    const smallest = baked.faces[4]!.at(-1)!;
    const n = Math.sqrt(smallest.length / 4);
    expect(baked.sample(d, px, 0, 10)).toBe(true);
    const mid = ((n / 2) * n + n / 2) * 4;
    // (Between the four middle texels of its smallest copy.)
    for (let c = 0; c < 3; c++) {
      const four = [smallest[mid + c]!, smallest[mid - 4 + c]!, smallest[mid - n * 4 + c]!, smallest[mid - n * 4 - 4 + c]!];
      expect(px[c]).toBeGreaterThanOrEqual(Math.min(...four) - 1);
      expect(px[c]).toBeLessThanOrEqual(Math.max(...four) + 1);
    }
    // A face not come yet: none.
    const empty = new Baked(SIDE, 1);
    expect(empty.sample(d, px, 0, 0)).toBe(false);
    expect(empty.has(d)).toBe(false);
  });

  it('asks each face its own tiles, its edges’ first, and the next faces’ tiles along the edges they share with it', () => {
    const T = levelSize(1) / TILE;
    for (let f = 0; f < 6; f++) {
      const { own, others } = tilesFor(f, 1);
      expect(own).toHaveLength(T * T);
      expect(own.slice(0, 4 * T - 4).every((k) => k.i === 0 || k.j === 0 || k.i === T - 1 || k.j === T - 1)).toBe(true);
      expect(others).toHaveLength(4 * T);
      // Each of them lies along an edge of its face that this face is across: a step past that edge, by its middle, lands on this face.
      for (const k of others) {
        const [s, t] = [(k.i + 0.5) / T, (k.j + 0.5) / T];
        const past = [k.i === 0 && [-0.01, t], k.i === T - 1 && [1.01, t], k.j === 0 && [s, -0.01], k.j === T - 1 && [s, 1.01]].filter((x): x is number[] => !!x);
        expect(past.some(([a, b]) => wayFace(faceWay(k.face, a!, b!))[0] === f)).toBe(true);
      }
      expect(new Set(others.map((k) => k.face)).size).toBe(4);
      expect(others.some((k) => k.face === f)).toBe(false);
    }
  });

  it('reads a finer level’s tiles back between their cells, and none where its tile has not come', () => {
    const grids = new FaceGrids(1);
    const key = { level: 1, face: 2, i: 3, j: 1 };
    const [data, water] = [new Float32Array(TILE_SIDE * TILE_SIDE * 4), new Float32Array(TILE_SIDE * TILE_SIDE * WET)];
    for (let c = 0; c < TILE_SIDE * TILE_SIDE; c++) [data[c * 4], water[c * WET + 2]] = [c, 0.5];
    grids.add(key, data, water);
    const G = levelSize(1);
    // (The cell (a, b) of the tile is the face's (i TILE - 1 + a, j TILE - 1 + b): its middle there.)
    const [a, b] = [10, 20];
    const d = unit(faceWay(2, (key.i * TILE - 1 + a + 0.5) / G, (key.j * TILE - 1 + b + 0.5) / G));
    const [m, w] = [new Float32Array(4), new Float32Array(WET)];
    expect(grids.read(d, m, w)).toBe(true);
    expect(m[0]).toBeCloseTo(b * TILE_SIDE + a, 1);
    expect(w[2]).toBeCloseTo(0.5, 5);
    expect(grids.read(unit(faceWay(2, 0.05, 0.05)), m, w)).toBe(false);
    expect(grids.read(unit(faceWay(0, 0.5, 0.5)), m, w)).toBe(false);
    // (Which tiles have come: a worker never makes one it was sent.)
    expect([grids.holds(key), grids.holds({ ...key, i: 4 }), grids.holds({ ...key, face: 0 })]).toEqual([true, false, false]);
  });

  it('takes its tiles from the map’s graphics card: each sent on to its face’s worker and to those of the faces next to it, counted once, no more asked for once all are there', () => {
    // (Workers that only keep what they are sent: what is tested is the page's side.)
    const posted: { to: number; m: ToBake }[] = [];
    let workers = 0;
    vi.stubGlobal(
      'Worker',
      class {
        readonly id = workers++;
        onmessage = null;
        postMessage(m: ToBake) {
          posted.push({ to: this.id, m });
        }
        terminate() {}
      },
    );
    try {
      const asked: TileKey[][] = [];
      let each: (key: TileKey, data: Float32Array, water: Float32Array) => void = () => {};
      const bake = new SurfaceBake(made, { bake: (keys, e) => (asked.push(keys), void (each = e)) }, SIDE, 1);
      const starts = posted.flatMap((x) => (x.m.kind === 'start' ? [{ to: x.to, m: x.m }] : []));
      expect(starts).toHaveLength(workers);
      expect(starts.flatMap((s) => s.m.faces).sort()).toEqual([0, 1, 2, 3, 4, 5]);
      // (Nobody has said the browser compiles its programs aside: no worker has a card of its own.)
      expect(starts.every((s) => !s.m.card)).toBe(true);
      // Asked of the card: every tile of its level, once.
      expect(asked).toHaveLength(1);
      expect(new Set(asked[0]!.map(tileId)).size).toBe(bake.total);
      expect(bake.total).toBe(6 * (levelSize(1) / TILE) ** 2);
      const owner = (face: number) => starts.find((s) => s.m.faces.includes(face))!.to;
      const [data, water] = [new Float32Array(4), new Float32Array(4)];
      posted.length = 0;
      for (const key of asked[0]!) each(key, data, water);
      // Each to whoever needs it, and to nobody else.
      const went = new Map<number, number[]>();
      for (const x of posted) if (x.m.kind === 'tile') went.set(tileId(x.m.key), [...(went.get(tileId(x.m.key)) ?? []), x.to]);
      const others = [0, 1, 2, 3, 4, 5].map((f) => new Set(tilesFor(f, 1).others.map(tileId)));
      let wrong = 0;
      for (const key of asked[0]!) {
        const needs = new Set([owner(key.face)]);
        others.forEach((ids, f) => ids.has(tileId(key)) && needs.add(owner(f)));
        const to = went.get(tileId(key)) ?? [];
        if (to.length !== needs.size || to.some((w) => !needs.has(w))) wrong++;
      }
      expect(wrong).toBe(0);
      expect([bake.fed, bake.progress]).toEqual([bake.total, 0.75]);
      // All there: the card asked for no more; one that still comes is not counted again; closed, nothing is sent on.
      expect(asked.at(-1)).toEqual([]);
      each(asked[0]![0]!, data, water);
      expect(bake.fed).toBe(bake.total);
      bake.close();
      posted.length = 0;
      each(asked[0]![1]!, data, water);
      expect(posted).toHaveLength(0);
    } finally {
      vi.unstubAllGlobals();
    }
  });

  describe('its workers', () => {
    /** Workers that only keep what they are sent and whether they have been ended; what the page is told (`say`: left, come back to). */
    class Kept {
      static all: Kept[] = [];
      readonly sent: ToBake[] = [];
      ended = false;
      onmessage: ((e: { data: FromBake }) => void) | null = null;
      constructor() {
        Kept.all.push(this);
      }
      postMessage(m: ToBake) {
        this.sent.push(m);
      }
      terminate() {
        this.ended = true;
      }
    }
    const living = () => Kept.all.filter((w) => !w.ended);
    const heard = new Map<string, Set<(e: unknown) => void>>();
    const say = (type: string, e: object = {}) => [...(heard.get(type) ?? [])].forEach((f) => f(e));
    /** Each of them, of those living, says its faces are made (`but`: not these). */
    const faces = (but: number[] = []) => {
      for (const w of living())
        for (const m of w.sent) if (m.kind === 'start') for (const face of m.faces) if (!but.includes(face)) w.onmessage?.({ data: { kind: 'face', face, mips: [], year: [] } });
    };
    beforeEach(() => {
      Kept.all = [];
      heard.clear();
      vi.stubGlobal('Worker', Kept);
      vi.stubGlobal('addEventListener', (type: string, f: (e: unknown) => void) => heard.set(type, (heard.get(type) ?? new Set()).add(f)));
      vi.stubGlobal('removeEventListener', (type: string, f: (e: unknown) => void) => heard.get(type)?.delete(f));
    });
    afterEach(() => void vi.unstubAllGlobals());

    it('end once its ground is made, not before: each holds a world, and the browser keeps the pages one has left (their tab died at the sixth planet, 2026-12-12)', () => {
      const asked: number[] = [];
      let each: (key: TileKey, data: Float32Array, water: Float32Array) => void = () => {};
      const bake = new SurfaceBake(made, { bake: (keys, e) => (asked.push(keys.length), void (each = e)) }, SIDE, 1);
      const late = each;
      const told: number[] = [];
      bake.onChange = () => told.push(bake.progress);
      const many = living().length;
      expect(many).toBeGreaterThan(0);
      faces([4]);
      expect([living().length, bake.done]).toEqual([many, false]);
      const last = living().find((w) => w.sent.some((m) => m.kind === 'start' && m.faces.includes(4)))!;
      const speaks = last.onmessage!;
      faces([0, 1, 2, 3, 5]);
      expect([living().length, bake.done, bake.progress, told.at(-1)]).toEqual([0, true, 1, 1]);
      // (The card asked for no more. What was still on its way, from it or from them, changes nothing.)
      expect(asked).toEqual([bake.total, 0]);
      const [key, data, water] = [tilesFor(0, 1).own[0]!, new Float32Array(4), new Float32Array(4)];
      const sent = Kept.all.map((w) => w.sent.length);
      late(key, data, water);
      speaks({ data: { kind: 'tile', key, data, water } });
      speaks({ data: { kind: 'made', key } });
      expect([bake.progress, Kept.all.map((w) => w.sent.length)]).toEqual([1, sent]);
      // Left and come back to, or closed: no other is made.
      say('pagehide', { persisted: true });
      say('pageshow', { persisted: true });
      bake.close();
      expect([Kept.all.length, asked.length]).toEqual([many, 2]);
    });

    it('end with a page left before its ground is made, and start again if one comes back to it', () => {
      const asked: number[] = [];
      const bake = new SurfaceBake(made, { bake: (keys) => void asked.push(keys.length) }, SIDE, 1);
      const many = living().length;
      // (As the page first shows: nothing more.)
      say('pageshow', { persisted: false });
      expect(Kept.all).toHaveLength(many);
      faces([1, 4]);
      say('pagehide', { persisted: true });
      expect([living().length, asked]).toEqual([0, [bake.total, 0]]);
      say('pageshow', { persisted: true });
      expect([living().length, Kept.all.length, asked]).toEqual([many, 2 * many, [bake.total, 0, bake.total]]);
      expect(living().flatMap((w) => w.sent.flatMap((m) => (m.kind === 'start' ? m.faces : []))).sort()).toEqual([0, 1, 2, 3, 4, 5]);
      faces();
      expect([living().length, bake.done, bake.progress]).toEqual([0, true, 1]);
      // Closed (another planet, or Apply) while it is made: ended, and never started again.
      const next = new SurfaceBake(made, null, SIDE, 1);
      expect(living()).toHaveLength(many);
      next.close();
      say('pageshow', { persisted: true });
      expect(living()).toHaveLength(0);
      expect([...heard.values()].map((f) => f.size)).toEqual([1, 1]);
    });
  });

  it('is drawn by the graphics card alone where its texels are no bigger than the pixels, the processor adding its finer levels where they are', () => {
    // (Its texels some 2 / 1,024 radians a side at a face's middle: on a globe 400 pixels across, a pixel is some 1 / 188; on one 940 across, 1 / 442.)
    const full = new Baked(BAKED_SIDE, 1);
    const finer = { finest: () => 2 };
    const none = { finest: () => 0 };
    const globe = { kind: 'globe' as const, lat: 0, lon: 0 };
    expect(finerThanBaked(globe, 400, 400, full, finer)).toBe(false);
    expect(finerThanBaked(globe, 940, 940, full, finer)).toBe(true);
    expect(finerThanBaked({ ...globe, zoom: 8 }, 400, 400, full, finer)).toBe(true);
    // (No finer level come yet, or none followed: nothing to add.)
    expect(finerThanBaked({ ...globe, zoom: 8 }, 400, 400, full, none)).toBe(false);
    expect(finerThanBaked({ ...globe, zoom: 8 }, 400, 400, full, null)).toBe(false);
    expect(finerThanBaked({ ...globe, zoom: 8 }, 400, 400, null, finer)).toBe(false);
    // A flat map's pixel at its equator: 952 pixels round the planet, far bigger than a texel.
    expect(finerThanBaked({ kind: 'flat', lon: 0 }, 952, 476, full, finer)).toBe(false);
  });

  it('shows its finer levels over it only where they have more: none where none of their tiles has come', () => {
    const lod = new Lod(made.map, true, { reach: 60, slots: 50 });
    lod.follow(made.ways[0]!, 1000, 0);
    expect(lod.finerThan(made.ways[0]!, 0)).toBe(0);
    expect(lod.finerThan(made.ways[0]!, 1)).toBe(0);
  });
});

describe('Apply', () => {
  it('counts the numbers changed and not applied yet, each its seed’s where it is not set', () => {
    expect(changesOf({}, {})).toBe(0);
    expect(changesOf({ tilt: 20 }, {})).toBe(1);
    expect(changesOf({ tilt: 20, dayHours: 30 }, { tilt: 20 })).toBe(1);
    expect(changesOf({}, { tilt: 20, pressure: 2 })).toBe(2);
    expect(changesOf({ tilt: 20 }, { tilt: 25 })).toBe(1);
  });
});

describe('what a face holds besides its colour (Play in 3D: a near planet\'s heights, docs/real-sky-plan/10 phase 7)', () => {
  it('is kept in each smaller copy as the four texels\' mean; a surface\'s own, none but 255, stays so', () => {
    const side = 32;
    const face = new Uint8ClampedArray(side * side * 4);
    for (let j = 0; j < side; j++) for (let i = 0; i < side; i++) face.set([128, 128, 128, 8 * i], (j * side + i) * 4);
    const mips = mipsOf(face, side);
    // (Columns 0 and 1 (0 and 8) make 4 in the next: (0 + 8 + 0 + 8) / 4.)
    expect([mips[1]![3], mips[1]![7]]).toEqual([4, 20]);
    expect(mips[2]![3]).toBe(12);
    const opaque = new Uint8ClampedArray(side * side * 4).fill(255);
    for (const m of mipsOf(opaque, side)) for (let t = 3; t < m.length; t += 4) expect(m[t]).toBe(255);
  });
});
