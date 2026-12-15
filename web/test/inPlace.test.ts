// Over to another world in place (docs/ONE_SYSTEM_PLAN.md phase 3; the owner, 2026-12-15: "Start phase 3"): the arrival held in memory the page is made
// again over; what is made ahead and kept (its air's light, its map's covers); what every scene makes the same made once a page; the world's block
// given again in the same buffer; the page going over at the hand-over's point, no page of its own made for a ship.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { airLayers } from '../src/tuner/camera/air.ts';
import { coversHeld, coversOf, keepCovers } from '../src/tuner/camera/coverMap.ts';
import type { GlobeMap } from '../src/tuner/camera/globeMap.ts';
import { boundsHeld, boundsOf, keepBounds } from '../src/tuner/camera/quadtree.ts';
import { cardPictures } from '../src/tuner/camera/grassCards.ts';
import { RIG_DEFAULTS, rigAt, rigged } from '../src/tuner/camera/rig.ts';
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
    expect(trial).toContain('if (held && madeAhead?.key === held.b.key && madeAhead.made.ready() && madeAhead.air() && madeAhead.land() && held.near < held.over && !switching) {');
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

describe('the scene kept over another world in place (glTrial.ts worldPlaced)', () => {
  const trial = source('glTrial.ts');
  const page = source('CameraTrial.tsx');
  it("gives the world's numbers again, makes its land, its trees and its things anew, makes its grass, its old near land, its far land, its shadows and its land's map again", () => {
    const placed = trial.slice(trial.indexOf('  worldPlaced() {'), trial.indexOf('  /** The eye\'s cells of the land\'s look and relief'));
    for (const line of [
      'bindWorld(gl);',
      'this.forest.dispose();',
      'this.woods.dispose();',
      'this.things.dispose();',
      'this.terrain?.dispose();',
      'this.terrain = this.terrain ? new Terrain(gl, lazy) : null;',
      'this.forest = new Forest(gl, lazy);',
      'this.woods = new Woods(gl, lazy, maker);',
      'this.things = new Things(gl, lazy, { thing: this.main.thing, speck: this.main.speck, depth: this.depth.thing }, maker);',
      'this.turf.forget();',
      'this.pieces.clear();',
      'Object.assign(this.far, { land: null, at: null, stale: true });',
      '[this.shadow.key, this.shadow2.key, this.landMap.key, this.landMap.chart] = [[], [], [], []];',
    ])
      expect(placed).toContain(line);
    // (Its terrain's atlas and all it holds on the card let go, as the scene's is when it goes.)
    expect(source('glTerrain.ts')).toContain('for (const tex of [this.atlas, this.slopes.tex, this.fine.tex, this.pieces.tex]) gl.deleteTexture(tex);');
    expect(trial).toContain('    this.things.dispose();\n    this.terrain?.dispose();');
    // (Its grass made again, its covers read anew.)
    expect(source('turf.ts')).toContain('  forget() {\n    this.moved(0, 0, true);\n    this.corners.clear();\n    this.cornersOf = NaN;\n  }');
  });
  it('is passed from one run of the page to the next at the switch, never disposed then; a page that goes disposes it', () => {
    expect(page).toContain("        performance.mark('world switch');\n        passScene = true;");
    expect(page).toContain('      if (passScene) sceneKept.current = r;\n      else r.dispose();');
    expect(page).toContain('      const kept = sceneKept.current;\n      sceneKept.current = null;\n      kept?.worldPlaced();\n      r = kept ?? new TrialRenderer(canvas.current!,');
  });
});

describe('seated over another world in place in the jumper (CameraTrial)', () => {
  const page = source('CameraTrial.tsx');
  it('is seated from the first beat that has his model and the ship, his walker made then, never a beat on his feet first', () => {
    // (A beat on his feet at the chart's middle first, then seated: half a second at the few frames a second after a switch, the jumper's session's check of
    // 2026-12-15.)
    expect(page).toContain('      if (cameShip && !sitting && !pilotSat && model && parked) {\n        pilotSat = true;');
    expect(page).toContain('        w ??= walkerAt(m, ground, model, WHO);\n        sitting = {');
  });
  it('has the camera in his eyes where he sits in that same beat, not eased up to him from the ground', () => {
    expect(page).toContain("        rig = { ...rig, at: chartOf(sitting.seat.at), ...(cameShip.view === 'eyes' ? { eyes: 1, far: 0 } : {}) };");
    // (What easing does to the first picture: a beat after, a fifth of the way up to a jumper two million km high and a seventh into his eyes; the view from
    // his seat is taken from half in them on.)
    const high = 2.009e9;
    const who = { x: 0, y: high, z: 0, vx: 0, vz: 0, facing: 0, sprints: false, crouches: false };
    const ask = { turn: 0, way: 0, drag: { x: 0, y: 0 }, view: 'eyes', back: false, map: false } as unknown as Parameters<typeof rigged>[3];
    const eased = rigged({ ...rigAt({ x: 0, y: 0, z: 0 }, Math.PI), far: 0.9 }, RIG_DEFAULTS, who, ask, () => 0, 1 / 60);
    expect(eased.at.y / high).toBeCloseTo(0.208, 2);
    expect(eased.eyes).toBeLessThan(0.5);
    const placed = rigged({ ...rigAt({ x: 0, y: high, z: 0 }, Math.PI), eyes: 1, far: 0 }, RIG_DEFAULTS, who, ask, () => 0, 1 / 60);
    expect([placed.at.y, placed.eyes, placed.far]).toEqual([high, 1, 0]);
  });
});

describe("a map's bounds (quadtree.ts MapBounds: the planet terrain's, some 0.1 s a map), worked out by its worker", () => {
  it('are kept for it as they came, unless they already are; made on the page only where none came', () => {
    const map = {} as GlobeMap;
    expect(boundsHeld(map)).toBe(false);
    const parts = { levels: [{ low: new Float32Array(1), high: new Float32Array(1), mount: new Float32Array(1) }], deepest: 0, lowest: -5, highest: 9 };
    keepBounds(map, parts);
    expect(boundsHeld(map)).toBe(true);
    expect([boundsOf(map).lowest, boundsOf(map).highest]).toEqual([-5, 9]);
    keepBounds(map, { ...parts, highest: 1 });
    expect(boundsOf(map).highest).toBe(9);
  });
  it('are sent with the map, waited for before the page goes over to it, and what the terrain reads', () => {
    expect(source('mapWorker.ts')).toContain("post({ kind: 'bounds', run: m.run, bounds }, bounds.levels.flatMap((l) => [l.low.buffer, l.high.buffer, l.mount.buffer]));");
    expect(source('mapClient.ts')).toContain("if (m.kind === 'bounds') return void (got && keepBounds(got, m.bounds));");
    expect(source('globe.ts')).toContain("ready: () => p !== null && (typeof Worker === 'undefined' || (coversHeld(p.map) && boundsHeld(p.map))),");
    expect(source('glTerrain.ts')).toContain('this.bounds = { of: p.map, bounds: boundsOf(p.map) };');
  });
});
