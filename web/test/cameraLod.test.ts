// The 3D planet's map at every level of detail (src/tuner/camera/lod.ts, globeMap.ts tileOf, mapClient.ts): its first level for the whole of it, its finer
// ones tile by tile round where one is, each the same land with finer noise.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CHANNELS, LEVELS, TILE, TILE_SIDE, cellKm, faceWay, globeMap, globePlan, levelSize, mapAt, tileId, tileOf, wayFace, type TileKey, type V3 } from '../src/tuner/camera/globeMap.ts';
import { BESIDES, FADE, Lod, NONE, reachOf, SLOTS, tilesUnder } from '../src/tuner/camera/lod.ts';
import { cardsAside, MapClient, prepareMap } from '../src/tuner/camera/mapClient.ts';

/** A small first level, for speed: what is tested is how the levels are made and read. */
const SIZE = 48;
const SEED = 3000;
const env = seededPlanet(SEED);
const system = starSystem(env, SEED);
const { map, plan } = globePlan(env, SEED, system.planet, system.star.age, SIZE);
const unit = (v: V3): V3 => {
  const n = Math.hypot(...v);
  return [v[0] / n, v[1] / n, v[2] / n];
};
/** The tile a way is in, at a level. */
const keyOf = (level: number, d: V3): TileKey => {
  const [face, s, t] = wayFace(d);
  const G = levelSize(level);
  return { level, face, i: Math.min(G / TILE - 1, Math.floor((s * G) / TILE)), j: Math.min(G / TILE - 1, Math.floor((t * G) / TILE)) };
};
const at = unit([0.31, -0.62, 0.45]);

// (Its tests work out real levels: one to two seconds each alone, over 5 s with the whole suite on the processor, 2026-12-11.)
describe("the 3D planet's levels of detail", { timeout: 20_000 }, () => {
  it('keeps its first level as it was, and finer ones a quarter of the cells each', () => {
    expect(map.cells).toEqual(globeMap(env, SEED, system.planet, system.star.age, SIZE).cells);
    expect(LEVELS).toBe(4);
    for (let l = 1; l <= LEVELS; l++) expect(cellKm(l, 7589)).toBeCloseTo(cellKm(l - 1, 7589) / 4, 9);
    // (The finest some half a km on the 3D world.)
    expect(cellKm(LEVELS, system.planet.radiusKm)).toBeLessThan(0.6);
  });

  it('makes each cell of a tile its own place: next to each other, two tiles hold the same cells at their shared edge', () => {
    const key = keyOf(3, at);
    const right = { ...key, i: key.i + 1 };
    const [a, b] = [tileOf(plan, map, key), tileOf(plan, map, right)];
    for (let y = 0; y < TILE_SIDE; y++) {
      // (The first tile's one more cell to its right is the next tile's first own; and the other way round.)
      for (let c = 0; c < CHANNELS; c++) {
        expect(a[(y * TILE_SIDE + TILE + 1) * CHANNELS + c]).toBe(b[(y * TILE_SIDE + 1) * CHANNELS + c]);
        expect(a[(y * TILE_SIDE + TILE) * CHANNELS + c]).toBe(b[(y * TILE_SIDE + 0) * CHANNELS + c]);
      }
    }
  });

  it('is the same land as its first level on the whole, finer', () => {
    for (let level = 1; level <= LEVELS; level++) {
      const key = keyOf(level, at);
      const data = tileOf(plan, map, key);
      const G = levelSize(level);
      const m = new Float32Array(CHANNELS);
      let [sum, flips, warm] = [0, 0, 0];
      for (let b = 1; b <= TILE; b++)
        for (let a = 1; a <= TILE; a++) {
          const d = faceWay(key.face, (key.i * TILE - 1 + a + 0.5) / G, (key.j * TILE - 1 + b + 0.5) / G);
          mapAt(map.cells, map.size, d, m);
          const o = (b * TILE_SIDE + a) * CHANNELS;
          sum += data[o]! - m[0]!;
          if (data[o]! > 0 !== m[0]! > 0) flips++;
          warm = Math.max(warm, Math.abs(data[o + 1]! - m[1]! + (plan.land.lapse * (Math.max(0, data[o]!) - Math.max(0, m[0]!))) / 1000));
        }
      expect(Math.abs(sum / TILE / TILE), `level ${level}`).toBeLessThan(400);
      expect(flips / TILE / TILE, `level ${level}`).toBeLessThan(0.25);
      // (Its warmth the first level's, but for its own height.)
      expect(warm, `level ${level}`).toBeLessThan(1.5);
    }
  });

  it('reads each level over the last within its reach, once its tile is there and faded in', () => {
    const lod = new Lod(map);
    const asked: TileKey[][] = [];
    lod.onWant = (keys) => asked.push(keys);
    lod.follow(at, 0, 0);
    // Its tiles asked for, the finest and nearest first: the one under the focus at every level.
    expect(asked).toHaveLength(1);
    expect(asked[0]![0]!.level).toBe(LEVELS);
    for (let l = 1; l <= LEVELS; l++) expect(asked[0]!.some((k) => tileId(k) === tileId(lod.keyAt(l, at))), `level ${l}`).toBe(true);
    // None there yet: its first level alone, and not ready.
    expect(lod.at(at)).toEqual(mapAt(map.cells, map.size, at));
    expect(lod.ready(at)).toBe(false);
    for (const key of asked[0]!) lod.add(key, tileOf(plan, map, key), 0);
    lod.tick(FADE / 2);
    expect(lod.ready(at)).toBe(false);
    lod.tick(FADE);
    expect(lod.ready(at)).toBe(true);
    // At the focus, the finest level's own numbers.
    const k = lod.keyAt(LEVELS, at);
    const data = tileOf(plan, map, { level: k.level, face: k.face, i: k.i, j: k.j });
    const [i, j] = [Math.floor(k.x), Math.floor(k.y)];
    const [u, v] = [k.x - i, k.y - j];
    const cell = (a: number, b: number) => data[(b * TILE_SIDE + a) * CHANNELS]!;
    const own = (cell(i, j) * (1 - u) + cell(i + 1, j) * u) * (1 - v) + (cell(i, j + 1) * (1 - u) + cell(i + 1, j + 1) * u) * v;
    expect(lod.at(at)[0]).toBeCloseTo(own, 3);
    // Beyond every level's reach, the first level's again.
    const far = unit([at[0] + 0.4, at[1] - 0.2, at[2] + 0.2]);
    expect(Math.hypot(far[0] - at[0], far[1] - at[1], far[2] - at[2])).toBeGreaterThan(NONE * reachOf(map.radiusKm)[0]!);
    expect(lod.at(far)).toEqual(mapAt(map.cells, map.size, far));
    expect(lod.ready(far)).toBe(true);
  });

  it('lets its finest levels go as the eye rises, and asks again for what comes into sight', () => {
    const lod = new Lod(map);
    const asked: TileKey[][] = [];
    lod.onWant = (keys) => asked.push(keys);
    lod.follow(at, 0, 0);
    lod.follow(at, 3_000_000, 1);
    expect(lod.seen[LEVELS - 1]).toBe(0);
    expect(asked).toHaveLength(2);
    expect(asked[1]!.every((k) => k.level < LEVELS)).toBe(true);
    // Without levels: its first alone, always ready.
    const off = new Lod(map, false);
    off.follow(at, 0, 0);
    expect(off.ready(at)).toBe(true);
    expect(off.at(at)).toEqual(mapAt(map.cells, map.size, at));
  });

  it("measures its reach from the eye itself for the planet terrain, never letting a level go by height alone", () => {
    const lod = new Lod(map);
    const asked: TileKey[][] = [];
    lod.onWant = (keys) => asked.push(keys);
    // (Low over the ground: as from the ground.)
    lod.follow(at, 0, 0, true);
    expect(lod.seen.every((s) => s === 1)).toBe(true);
    const low = asked.at(-1)!.length;
    expect(low).toBeGreaterThan(0);
    // (So high that no level's reach comes down to the ground: none of its tiles wanted, though every level is still "seen".)
    const high = 3_000_000;
    const lift = (map.radiusKm * 1000 + high) / (map.radiusKm * 1000);
    lod.follow([at[0] * lift, at[1] * lift, at[2] * lift], high, 1, true);
    expect(lod.seen.every((s) => s === 1)).toBe(true);
    expect(lod.wanted()).toHaveLength(0);
    expect(lod.weight(LEVELS, at)).toBe(0);
  });

  it("finds the faces and their windows from the focus's way, lifted or not: far off and moving fast, no slower than on the ground", () => {
    // (From the lifted focus itself, a face it hardly faced was taken as faced and its window was all of it: the finest levels' every tile, some 40 ms a beat,
    // the jumper flown fast a few hundred radii off planet II after going over to it in place, 2026-12-15.)
    // (Ways that hardly face one of the cube's faces: one there, its cells' y some thousandths.)
    const ways = [unit([0.7, 0.004, 0.714]), unit([0.69, 0.004, 0.724])];
    const timed = (lift: number) => {
      const lod = new Lod(map);
      lod.onWant = () => {};
      const t0 = performance.now();
      for (let k = 0; k < 40; k++) {
        const w = ways[k % 2]!;
        lod.follow([w[0] * lift, w[1] * lift, w[2] * lift], (lift - 1) * map.radiusKm * 1000, k, true);
      }
      return performance.now() - t0;
    };
    timed(1);
    const [near, far] = [timed(1.001), timed(200)];
    expect(far).toBeLessThan(3 * near + 5);
    // (Lifted a little, the same tiles as from its way on the ground: those within its reach of the lifted focus are within it of its way.)
    const [ground, low] = [new Lod(map), new Lod(map)];
    for (const lod of [ground, low]) lod.onWant = () => {};
    ground.follow(at, 0, 0, true);
    low.follow([at[0] * 1.0001, at[1] * 1.0001, at[2] * 1.0001], 0.0001 * map.radiusKm * 1000, 0, true);
    expect(low.wanted().map(tileId).sort()).toEqual(ground.wanted().map(tileId).sort());
  });

  it('gives a slot to each tile, and the one least wanted of late to a new one when all are taken', () => {
    const lod = new Lod(map, true, { slots: 2 });
    const keys = [keyOf(1, at), { ...keyOf(1, at), i: keyOf(1, at).i + 1 }, { ...keyOf(1, at), j: keyOf(1, at).j + 1 }];
    const data = tileOf(plan, map, keys[0]!);
    expect(lod.add(keys[0]!, data, 0)).toBe(true);
    expect(lod.add(keys[1]!, data, 10)).toBe(true);
    expect(lod.add(keys[0]!, data, 20)).toBe(false);
    expect(lod.add(keys[2]!, data, 30)).toBe(true);
    expect(lod.count).toBe(2);
    expect(lod.slots.map((h) => (h ? tileId(h.key) : null))).toEqual([tileId(keys[2]!), tileId(keys[1]!)]);
  });

  it("holds a footprint only once it holds every tile it reads, the one at its corner too", () => {
    // (Four tiles meeting at a corner: ways round it on all four, and a way that only reaches the diagonal one between two cells: the owner's
    // spikes, 2026-12-10, a patch made with its corner's tile missing.)
    const level = 2;
    const G = levelSize(level);
    const k = keyOf(level, at);
    const way = (x: number, y: number) => unit(faceWay(wayFace(at)[0], (x + 0.5) / G, (y + 0.5) / G));
    const [x0, y0] = [(k.i + 1) * TILE, (k.j + 1) * TILE];
    const lod = new Lod(map, true, { slots: 8 });
    const data = new Float32Array(TILE_SIDE * TILE_SIDE * CHANNELS);
    for (const [di, dj] of [[0, 0], [1, 0], [0, 1]]) lod.add({ ...k, i: k.i + di!, j: k.j + dj! }, data, 0);
    const near = [way(x0 - 3, y0 - 3), way(x0 - 3, y0 + 2), way(x0 + 2, y0 - 3)];
    expect(near.every((q) => lod.holds(level, q))).toBe(true);
    // (Its box reaches the fourth tile: not yet.)
    expect(lod.holdsAll(tilesUnder(level, near))).toBe(false);
    lod.add({ ...k, i: k.i + 1, j: k.j + 1 }, data, 0);
    expect(lod.holdsAll(tilesUnder(level, near))).toBe(true);
    expect(lod.holdsAll(tilesUnder(level, [way(x0 - 20, y0 - 20)]))).toBe(true);
  });

  it("asks for the tiles the terrain's waiting nodes read besides its own, after them, and keeps them while they are wanted", () => {
    const lod = new Lod(map, true, { slots: 4 });
    const asked: TileKey[][] = [];
    lod.onWant = (keys) => asked.push(keys);
    lod.follow(at, 0, 0);
    const own = asked.at(-1)!;
    const far = keyOf(2, unit([-0.5, 0.7, -0.2]));
    lod.also([far], 1);
    expect(asked.at(-1)!.map(tileId)).toEqual([...own.map(tileId), tileId(far)]);
    // (The same again, told by one node or by two: nothing asked.)
    lod.also([far], 2);
    lod.also([far, far, own[0]!], 2);
    expect(asked.length).toBe(2);
    // (Once it holds it, it is kept over one nobody wants, and it is not asked for again.)
    const data = new Float32Array(TILE_SIDE * TILE_SIDE * CHANNELS);
    expect(lod.add(far, data, 3)).toBe(true);
    expect(lod.lacking(tilesUnder(2, [unit([-0.5, 0.7, -0.2])]))).toEqual([]);
    lod.also([], 4);
    expect(asked.at(-1)!.map(tileId)).toEqual(own.map(tileId));
  });

  it('never gives up a tile still wanted for one wanted less, nor for one not wanted at all', () => {
    // (Before 2026-12-10 a tile that came later took the slot of one still wanted, and the land there waited till one had moved on.)
    const lod = new Lod(map, true, { slots: 3 });
    lod.follow(at, 0, 0);
    const wanted = lod.wanted();
    const data = tileOf(plan, map, wanted[0]!);
    for (let k = 0; k < 3; k++) expect(lod.add(wanted[k]!, data, 10 + k)).toBe(true);
    // (Wanted less than all three held: refused; a tile wanted by none: refused.)
    expect(lod.add(wanted[3]!, data, 50)).toBe(false);
    const far = { level: 1, face: (wanted[0]!.face + 3) % 6, i: 0, j: 0 };
    expect(lod.add(far, data, 60)).toBe(false);
    expect(lod.slots.map((h) => (h ? tileId(h.key) : null)).sort()).toEqual(wanted.slice(0, 3).map(tileId).sort());
    // Once one held is no longer wanted, it goes for one that is.
    const lone = new Lod(map, true, { slots: 1 });
    expect(lone.add(far, data, 0)).toBe(true);
    lone.follow(at, 0, 5);
    expect(lone.add(lone.wanted()[0]!, data, 10)).toBe(true);
    expect(tileId(lone.slots[0]!.key)).toBe(tileId(lone.wanted()[0]!));
  });

  it('never wants more tiles than it has slots for, wherever one is: every level reaches less far there, by the same share', () => {
    // (The planet terrain's reach, at the detail it comes with and at the most it may be set to, glTerrain.ts reachFor: over the whole planet, its cube's edges and
    // corners too. Before 2026-12-12 over a third of it wanted more, the coarsest level's the last and without a slot: the land waited for them for ever.)
    const ways = [...Array.from({ length: 60 }, (_, k): V3 => [Math.cos(k * 2.4) * Math.sqrt(1 - ((k - 29.5) / 30) ** 2), (k - 29.5) / 30, Math.sin(k * 2.4) * Math.sqrt(1 - ((k - 29.5) / 30) ** 2)]), unit([1, 1, 1]), unit([-1, 1, 0.98]), unit([1, 0, 1]), unit([0.02, 1, 0.01])];
    for (const times of [4.2353, 8]) {
      let [most, cut, uneven, missed] = [0, 0, 0, 0];
      for (const q of ways) {
        const lod = new Lod(map);
        lod.setReach(times);
        const full = [...lod.reach];
        lod.follow(q, 0, 0, true);
        const own = new Set(lod.wanted().map(tileId));
        most = Math.max(most, own.size);
        const share = lod.reach[0]! / full[0]!;
        if (share < 1) cut++;
        uneven = Math.max(uneven, ...lod.reach.map((r, l) => Math.abs(r / full[l]! - share)));
        // (Every way round within its levels' reach is still in a tile asked for.)
        const side = unit([q[2], 0.01, -q[0]]);
        const other: V3 = [q[1] * side[2] - q[2] * side[1], q[2] * side[0] - q[0] * side[2], q[0] * side[1] - q[1] * side[0]];
        for (let l = 1; l <= LEVELS; l++)
          for (let k = 0; k < 24; k++) {
            const [a, r] = [(k / 24) * 2 * Math.PI, 0.97 * NONE * lod.reach[l - 1]! * (k % 3 ? 1 : 0.5)];
            const d = unit([0, 1, 2].map((i) => q[i]! + (side[i]! * Math.cos(a) + other[i]! * Math.sin(a)) * r) as unknown as V3);
            if (lod.weight(l, d) > 0 && !own.has(tileId(lod.keyAt(l, d)))) missed++;
          }
      }
      expect(most, `${times} times`).toBeLessThanOrEqual(SLOTS - BESIDES);
      // (And no less far than it must: its slots all but given.)
      expect(most, `${times} times`).toBeGreaterThan(SLOTS - BESIDES - 4);
      expect(cut / ways.length, `${times} times`).toBeGreaterThan(times > 5 ? 0.99 : 0.4);
      expect([uneven < 1e-9, missed], `${times} times`).toEqual([true, 0]);
    }
  });

  it('has a slot for each tile it asks for: those waited for come in whatever it holds, and stay till no longer waited for', () => {
    const lod = new Lod(map);
    lod.setReach(4.2353);
    let asked: TileKey[] = [];
    lod.onWant = (keys) => (asked = keys);
    const data = new Float32Array(TILE_SIDE * TILE_SIDE * CHANNELS);
    /** What it asks for handed to it: how many it turned away. */
    const given = (now: number) => asked.filter((k) => !lod.add(k, data, now)).length;
    const tiles = (face: number, n: number): TileKey[] => Array.from({ length: n }, (_, k) => ({ level: 3, face, i: k % 90, j: Math.floor(k / 90) }));
    // (Near a corner, its own tiles as many as it has room for; all the rest of its slots taken by some that nobody waits for.)
    lod.follow(unit([1, 0.95, 0.9]), 0, 0, true);
    expect(given(1)).toBe(0);
    for (const k of tiles(1, 40)) lod.add(k, data, 2);
    expect(lod.count).toBe(SLOTS);
    // (Other pieces wait, for more than it has kept slots for: the first's come, and they stay, however often it is asked for others.)
    const waited = tiles(3, BESIDES + 10);
    lod.also(waited, 5);
    expect(asked.map(tileId)).toEqual(waited.slice(0, BESIDES).map(tileId));
    expect(given(6)).toBe(0);
    for (const k of tiles(5, 40)) lod.add(k, data, 7);
    expect(lod.holdsAll(waited.slice(0, BESIDES))).toBe(true);
    expect(lod.lacking(lod.wanted())).toEqual([]);
    // (The first made, no longer waited for: the next ones'.)
    lod.also(waited.slice(10), 8);
    expect(asked.map(tileId)).toEqual(waited.slice(BESIDES).map(tileId));
    expect(given(9)).toBe(0);
    expect(lod.holdsAll(waited.slice(10))).toBe(true);
  });

  it('reaches as far as it is set, times its own, from as high as its own: the far land made again', () => {
    const lod = new Lod(map, true);
    lod.follow(at, 0, 0);
    const [own, many, version] = [[...lod.reach], lod.wanted().length, lod.version];
    lod.setReach(2);
    expect(lod.reach.map((r, l) => r / own[l]!)).toEqual(own.map(() => 2));
    expect(lod.version).toBe(version + 1);
    lod.follow(at, 0, 1);
    expect(lod.wanted().length).toBeGreaterThan(many);
    // (Seen from as high as at its own reach: by its cells, not by how far it reaches.)
    const high = 4 * own[0]! * map.radiusKm * 1000;
    const [a, b] = [new Lod(map, true), new Lod(map, true, { reach: 80 })];
    a.follow(at, high, 0);
    b.follow(at, high, 0);
    expect(b.seen).toEqual(a.seen);
    // (The same again: nothing asked anew.)
    lod.setReach(2);
    expect(lod.version).toBe(version + 1);
  });

  it('works out its first level and its tiles in place where there is no worker', async () => {
    const client = new MapClient(SEED);
    const { map: first, placed: place } = await client.ready;
    expect(first.size).toBe(96);
    expect(place?.above).toBeGreaterThan(0);
    const key = keyOf(2, place!.up);
    const got = await new Promise<Float32Array>((resolve) => {
      client.onTile = (k, d) => tileId(k) === tileId(key) && resolve(d);
      client.want([key]);
    });
    expect(got.length).toBe(TILE_SIDE * TILE_SIDE * CHANNELS);
    // No worker, so no graphics card: none made ahead, no tile for the baked ground, and nobody told to have a card of its own.
    prepareMap();
    let baked = 0;
    client.bake([key], () => baked++);
    await new Promise((done) => setTimeout(done, 20));
    expect([baked, client.card, cardsAside()]).toEqual([0, null, false]);
    client.close();
  });
  it("asks for every tile within each level's reach, and takes new ones once its slots are all given", () => {
    const lod = new Lod(map, true, { reach: 120 });
    lod.follow(at, 0, 0);
    const asked = new Set(lod.wanted().map(tileId));
    // (Every way round the focus within where its levels count is in a tile asked for.)
    const side = unit([at[2], 0, -at[0]]);
    const other: V3 = [at[1] * side[2] - at[2] * side[1], at[2] * side[0] - at[0] * side[2], at[0] * side[1] - at[1] * side[0]];
    for (let l = 1; l <= LEVELS; l++) {
      const r = NONE * reachOf(map.radiusKm, 120)[l - 1]! * 0.98;
      for (let k = 0; k < 64; k++)
        for (const f of [0.3, 0.7, 1]) {
          const a = (k / 64) * 2 * Math.PI;
          const [c, s] = [Math.cos(a) * r * f, Math.sin(a) * r * f];
          const d = unit([at[0] + side[0] * c + other[0] * s, at[1] + side[1] * c + other[1] * s, at[2] + side[2] * c + other[2] * s]);
          expect(asked.has(tileId(lod.keyAt(l, d))), `level ${l}`).toBe(true);
        }
    }
    // (Its slots all given, shown at once: the least wanted of late gives its slot up. Given at -Infinity, none came again.)
    const blank = new Float32Array(TILE_SIDE * TILE_SIDE * CHANNELS);
    const few = new Lod(map, true, { slots: 30 });
    few.follow(at, 0, 0);
    for (const key of few.wanted().slice(0, 30)) few.add(key, blank, -Infinity);
    few.tick(1000);
    few.follow(unit([at[0] + 0.3, at[1], at[2]]), 0, 2000);
    expect(few.add(few.wanted()[0]!, blank, -Infinity)).toBe(true);
  });

  it("reads its map across its faces' edges as within a face: no step along the cube's edges", () => {
    // (Along an edge, either side of it: what it reads there closes up as the two ways do, as a step never would.)
    const across = unit([1, 0, -1]);
    const worst = (cells: number) => {
      const e = (cells * Math.PI) / 2 / SIZE;
      let most = 0;
      for (let k = 0; k <= 40; k++) {
        const edge = unit([1, -0.9 + (1.8 * k) / 40, 1]);
        const a = mapAt(map.cells, SIZE, unit([edge[0] + across[0] * e, edge[1], edge[2] + across[2] * e]));
        const b = mapAt(map.cells, SIZE, unit([edge[0] - across[0] * e, edge[1], edge[2] - across[2] * e]));
        most = Math.max(most, Math.abs(a[1]! - b[1]!));
      }
      return most;
    };
    expect(worst(0.001)).toBeLessThan(0.05);
    expect(worst(0.001)).toBeLessThan(worst(0.1) / 20);
  });
});
