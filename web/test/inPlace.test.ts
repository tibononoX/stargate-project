// Over to another world in place (docs/ONE_SYSTEM_PLAN.md phases 3 and 6; the owner, 2026-12-15: "Finish the one star system first"): what is made ahead and kept
// (its air's light, its map's covers and bounds); what every scene makes the same made once a page; each world's numbers in a block of its own; the page going
// over to a world held with nothing made again.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { airLayers } from '../src/tuner/camera/air.ts';
import { coversHeld, coversOf, keepCovers } from '../src/tuner/camera/coverMap.ts';
import type { GlobeMap } from '../src/tuner/camera/globeMap.ts';
import { boundsHeld, boundsOf, keepBounds } from '../src/tuner/camera/quadtree.ts';
import { cardPictures } from '../src/tuner/camera/grassCards.ts';
import { airKey, keepMany, manyHeld, manyTable, manyValues } from '../src/tuner/camera/skyLight.ts';
import { useWorld, worldBuffer } from '../src/tuner/camera/worldBlock.ts';
import { seededPlanet } from '@stargate/shared';

const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n'); // (A checkout on Windows may end its lines so.)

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

  it("each world's numbers in a block of its own, every program drawing by whichever is told", () => {
    const made: object[] = [];
    const bound: object[] = [];
    const gl = {
      UNIFORM_BUFFER: 1,
      STATIC_DRAW: 2,
      createBuffer: () => (made.push({}), made.at(-1)),
      bindBuffer: () => undefined,
      bindBufferBase: (_: number, __: number, b: object) => void bound.push(b),
      bufferData: () => undefined,
    } as unknown as WebGL2RenderingContext;
    const [one, other] = [worldBuffer(gl), worldBuffer(gl)];
    expect(made).toHaveLength(2);
    for (const b of [one, other, one]) useWorld(gl, b);
    expect(bound.map((b) => made.indexOf(b))).toEqual([0, 1, 0]);
  });
});

describe('over to another world, its frame the page\'s (CameraTrial.tsx goOver, glTrial.ts enter; docs/ONE_SYSTEM_PLAN.md phase 6)', () => {
  const page = source('CameraTrial.tsx');
  const trial = source('glTrial.ts');
  const over = page.slice(page.indexOf('    const goOver = ('), page.indexOf("performance.mark('world switch');"));
  it('is the page going on: no page made, none of its run made again', () => {
    expect(over).toContain('worlds.enter(id, own);');
    for (const gone of ['takeAhead(', 'arrivalInPlace(', 'setWorldRun(', 'trips.approach(', 'sceneKept', 'JumperHanded', 'cameShip']) expect(page, gone).not.toContain(gone);
    expect(source('voyage.ts')).not.toMatch(/approach\(|abandon\(|SWAP_AT|by\?: 'ship'/);
    // (React's own showing of it a moment after, not in that beat.)
    expect(over).toMatch(/tellLater = setTimeout\(\(\) => \{\s+say\(WORLD_NAME, performance\.now\(\) \+ SAID\);\s+setPlaced\(\(n\) => n \+ 1\);/);
  });
  it('lets go of what was worked out of the world left, as seen from there', () => {
    for (const line of ['[skies, there, axis, seenAs, belt, lastEye] = [null, null, null, null, null, null];', '[bodiesWas, moonGroundsWas] = [new Map(), new Map()];', "[shipCarry, shipSpin, shipRock, carryName] = [null, null, null, ''];"]) expect(over).toContain(line);
  });
  it("swaps the scene's own whole, makes its grass, its shadows and its land's map again, nothing else", () => {
    const enter = trial.slice(trial.indexOf('  enter(next: WorldScene'), trial.indexOf("  /** All a world's scene holds on the card let go. */"));
    for (const line of ['const was = this.swap(next);', 'this.sky.carried(...exposures);', 'this.turf.forget();', '[this.shadow.key, this.shadow2.key, this.landMap.key, this.landMap.chart] = [[], [], [], []];', 'return was;']) expect(enter).toContain(line);
    expect(enter).not.toContain('new ');
    // (A scene let go of gives the card all of it back.)
    const gone = trial.slice(trial.indexOf('  letGo(scene: WorldScene) {'), trial.indexOf("  /** The eye's cells of the land's look and relief"));
    for (const line of ['scene.forest.dispose();', 'scene.woods.dispose();', 'scene.things.dispose();', 'scene.terrain.dispose();', 'this.sky.letGo(scene.sky);', 'this.gl.deleteBuffer(scene.block);']) expect(gone).toContain(line);
    expect(source('glTerrain.ts')).toContain('for (const tex of [this.atlas, this.slopes.tex, this.fine.tex, this.fine.rivers, this.pieces.tex]) gl.deleteTexture(tex);');
    expect(source('turf.ts')).toContain('  forget() {\n    this.moved(0, 0, true);\n    this.corners.clear();\n    this.cornersOf = NaN;\n  }');
  });
  it("gives the card the work of it a part a beat: its scene's parts, its trees' pictures, its ground's textures", () => {
    expect(trial).toContain("return step || steps.length || made.forest!.warm() !== 'done' ? null : (made as WorldScene);");
    const paint = source('groundPaint.ts');
    // (The first world's at once, as its page opens; another's a layer a beat, its means read once the card has them, never waited for.)
    expect(paint).toContain('if (n.layer < LAYERS) this.paint(p, n.seed, n.layer);');
    expect(paint).toContain('const state = gl.clientWaitSync(n.fence, 0, 0);');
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
    expect(source('globe.ts')).toContain("ready: () => p !== null && around.every((q) => p!.lod.ready(q)) && (typeof Worker === 'undefined' || (coversHeld(p.map) && boundsHeld(p.map))),");
    expect(source('glTerrain.ts')).toContain('this.bounds = { of: p.map, bounds: boundsOf(p.map) };');
  });
});
