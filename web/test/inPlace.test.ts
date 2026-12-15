// Over to another world in place (docs/ONE_SYSTEM_PLAN.md phase 3; the owner, 2026-12-15: "Start phase 3"): the arrival held in memory the page is made
// again over; what is made ahead and kept (its air's light, its map's covers); what every scene makes the same made once a page; the world's block
// given again in the same buffer; the page going over at the hand-over's point, no page of its own made for a ship.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { airLayers } from '../src/tuner/camera/air.ts';
import { coversHeld, coversOf, keepCovers } from '../src/tuner/camera/coverMap.ts';
import type { GlobeMap } from '../src/tuner/camera/globeMap.ts';
import { cardPictures } from '../src/tuner/camera/grassCards.ts';
import { airKey, keepMany, manyHeld, manyTable, manyValues } from '../src/tuner/camera/skyLight.ts';
import { arrivalInPlace, type Following } from '../src/tuner/camera/voyage.ts';
import { bindWorld } from '../src/tuner/camera/worldBlock.ts';
import { seededPlanet } from '@stargate/shared';

const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8');

describe('the arrival held in memory (voyage.ts arrivalInPlace)', () => {
  const following = { at: [1, 2, 3], ahead: [0, 0, 1], up: [0, 1, 0], near: 239, over: 240 } as unknown as Following;
  it('gives the ship as it was the beat it went over till it is let out, then none; tells who waits once, at once after', () => {
    const a = arrivalInPlace({ address: 'abc', poo: 1 } as never, { space: 1 }, following);
    expect(a.by).toBe('ship');
    expect(a.handed).toEqual({ space: 1 });
    expect(a.follow!()).toBe(following);
    const told: string[] = [];
    a.onOut(() => told.push('before'));
    expect(told).toEqual([]);
    a.goOut();
    a.goOut();
    expect(told).toEqual(['before']);
    expect(a.follow!()).toBeNull();
    a.onOut(() => told.push('after'));
    expect(told).toEqual(['before', 'after']);
  });
});

describe('what is made ahead, kept', () => {
  it("an air's light scattered many times: the same air whatever object holds it; kept, its table is read from what was kept", () => {
    const env = seededPlanet(3000);
    const a = airLayers(env, 8500, 6_000_000);
    const b = airLayers(env, 8500, 6_000_000);
    expect(a).not.toBe(b);
    expect(airKey(a)).toBe(airKey(b));
    expect(manyHeld(a)).toBe(false);
    const values = manyValues(a);
    // (Kept so, its table reads them: a marked number shows it is those that are read.)
    const marked = values.map((v) => [...v] as [number, number, number]);
    marked[0] = [123, 456, 789];
    keepMany(b, marked);
    expect(manyHeld(a)).toBe(true);
    expect(manyTable(a).at(0, -1)).toEqual([123, 456, 789]);
    // (Another size is worked out, never read from it.)
    expect(manyTable(a, 4).at(0, -1)).not.toEqual([123, 456, 789]);
  }, 60_000);

  it("a map's covers as its worker worked them out, unless they already are", () => {
    const map = { cells: new Float32Array(0), size: 1 } as unknown as GlobeMap;
    expect(coversHeld(map)).toBe(false);
    const covers = Int8Array.from([3, 1, 4]);
    keepCovers(map, covers);
    expect(coversHeld(map)).toBe(true);
    expect(coversOf(map)).toBe(covers);
    keepCovers(map, Int8Array.from([9]));
    expect(coversOf(map)).toBe(covers);
  });
});

describe('what every scene makes the same, made once a page', () => {
  it("the grass's cards painted once", () => {
    expect(cardPictures(0, 1)).toBe(cardPictures(0, 1));
  }, 60_000);

  it("the gate and the DHD where they stand, the gate's side and back, each model's corners: kept, by the gate's palette", () => {
    const trial = source('glTrial.ts');
    expect(trial).toContain('  if (builtFor?.palette !== now) builtFor = { palette: now, made: buildIt() };');
    expect(source('gateWorld.ts')).toContain('side: uploadGate(gl, (sideOnce ??= sideMesh())), back: uploadGate(gl, (backOnce ??= backMesh()))');
    expect(source('glThings.ts')).toContain('  const kept = of.get(mesh);\n  if (kept) return kept;');
  });

  it("the world's numbers given again in the context's one block", () => {
    const made: object[] = [];
    const bound: object[] = [];
    const gl = {
      UNIFORM_BUFFER: 1,
      STATIC_DRAW: 2,
      createBuffer: () => (made.push({}), made.at(-1)),
      bindBufferBase: (_: number, __: number, b: object) => void bound.push(b),
      bufferData: () => undefined,
    } as unknown as WebGL2RenderingContext;
    bindWorld(gl);
    bindWorld(gl);
    expect(made.length).toBe(1);
    expect(bound).toEqual([made[0], made[0]]);
  });
});

describe('the page over to the world made ahead, in place (CameraTrial.tsx)', () => {
  const trial = source('CameraTrial.tsx');
  it('once it is ready and its air kept, where the ship goes over; the page made again over it, from the arrival held in memory', () => {
    expect(trial).toContain('if (held && madeAhead?.key === held.b.key && madeAhead.made.ready() && madeAhead.air() && held.near < held.over && !switching) {');
    expect(trial).toContain('        takeAhead(to.made);\n        inPlace.current = arrivalInPlace(GATE, given, following);\n        setWorldRun((n) => n + 1);');
    expect(trial).toContain('    const cameBy: Arrival | null = inPlace.current ?? ARRIVAL;');
    expect(trial).toContain('  }, [worldRun]);');
    // (Let out once the ship is placed as it was handed.)
    expect(trial).toContain("      if (cameFollowed && cameBy && 'goOut' in cameBy) (cameBy as InPlace).goOut();");
  });
  it('makes no page of its own for a ship any more', () => {
    expect(trial).not.toContain('trips.approach(');
    expect(trial).not.toContain('trips.follow(');
    expect(trial).not.toContain("asked.has('ahead')");
  });
});
