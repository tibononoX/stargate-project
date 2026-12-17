// All of the planet terrain's land comes, wherever one is (found 2026-12-12: at some places it never finished loading): its real pieces chosen, asked for and
// made beat by beat (src/tuner/camera/glTerrain.ts prepare) on a graphics card that draws nothing, the map's finer levels (lod.ts) fed their tiles a few a beat, as
// the map's worker makes them (what is in the tiles is not looked at: blank ones).
import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, it } from 'vitest';
import { DETAIL_RANGES, PRESETS } from '../src/tuner/camera/detail.ts';
import { chartOfLatLon, follow, landReady, movedUnder, planet, recentre } from '../src/tuner/camera/globe.ts';
import { CHANNELS, TILE_SIDE, type TileKey } from '../src/tuner/camera/globeMap.ts';
import type { Sky360 } from '../src/tuner/camera/glSky360.ts';
import { Terrain } from '../src/tuner/camera/glTerrain.ts';
import { groundAt, heightAt } from '../src/tuner/camera/land.ts';
import { LandWatch, SHOWN, landShown } from '../src/tuner/camera/landShown.ts';

/** A graphics card that answers everything and draws nothing. */
const card = () =>
  new Proxy({} as Record<string, unknown>, {
    get: (_, k) => {
      if (typeof k === 'string' && /^[A-Z][A-Z0-9_]*$/.test(k)) return k;
      if (k === 'getParameter') return (what: string) => (what === 'VIEWPORT' ? new Int32Array(4) : null);
      return k === 'isEnabled' ? () => false : () => ({});
    },
  }) as unknown as WebGL2RenderingContext;
const program = () => ({ p: {} as WebGLProgram, u: new Proxy({}, { get: () => ({}) }) as Record<string, WebGLUniformLocation> });
const sky = { setLand: () => {} } as unknown as Sky360;

/** The view's matrix, 60° tall and as wide as a screen, looking down by 20° and turned by `yaw`, from the eye (glTrial.ts drawn's). */
function seen(yaw: number): number[] {
  const f = 1 / Math.tan(Math.PI / 6);
  const [c, s, ca, sa] = [Math.cos(0.35), Math.sin(0.35), Math.cos(yaw), Math.sin(yaw)];
  const [right, up, back] = [[ca, 0, -sa], [-sa * s, c, -ca * s], [sa * c, s, ca * c]] as const;
  return [...[0, 1, 2].flatMap((i) => [(right[i]! * f * 9) / 16, up[i]! * f, -back[i]!, -back[i]!]), 0, 0, -1, 0];
}

const blank = new Float32Array(TILE_SIDE * TILE_SIDE * CHANNELS);
let now = 0;
type Look = { detail?: { K: number; finest: number; morph: number; memory: number }; fly?: number; yaw?: number };
/**
 * Play in 3D's land there, so high over it, beat by beat till it is settled: nothing made, waiting or asked for any more, its detail as far as it was. Someone
 * stands there meanwhile, stood on it anew each time it moves under them (CameraTrial.tsx).
 */
function settled(terrain: Terrain, at: readonly [number, number], { detail = PRESETS.High, fly = 40, yaw = 0 }: Look = {}) {
  const p = planet();
  recentre('gate');
  recentre(chartOfLatLon(...at));
  let queue: TileKey[] = [];
  let [asks, lost, calm, beats] = [0, 0, 0, 0];
  let [stands, moves, off] = [groundAt(0, 0), 0, 0];
  p.lod.onWant = (keys) => ([queue, asks] = [[...keys], asks + 1]);
  // (More pieces and tiles a beat than the page makes, so that it takes fewer: some 60.)
  for (; calm < 30 && beats < 300; beats++) {
    const was = [asks, terrain.share];
    const there = movedUnder(0, 0, stands);
    if (there !== null) [stands, moves] = [there, moves + 1];
    off = Math.max(off, Math.abs(groundAt(0, 0) - stands));
    now += 1000 / 60;
    follow(0, 0, fly, now, Terrain.reachFor(detail), true);
    // (So high over the land as it stands at that beat: it moves as its finer levels come, flat ones here.)
    terrain.prepare({ x: 0, y: Math.max(p.sea, heightAt(0, 0)) + fly, z: 0 }, seen(yaw), now, sky, detail, 48, detail.memory);
    for (const key of queue.splice(0, 12)) if (!p.lod.add(key, blank, now, blank)) lost++;
    p.lod.tick(now);
    const { made, missing } = terrain.counts;
    calm = !made && !missing && !queue.length && asks === was[0] && terrain.share === was[1] ? calm + 1 : 0;
  }
  told.moves = moves;
  return { settled: calm >= 30, waiting: terrain.counts.missing, 'tiles waiting': terrain.counts.tiles, 'tiles made for nothing': lost, 'the land under one': landReady(0, 0), 'off the ground': off > 0.02 };
}
const WHOLE = { settled: true, waiting: 0, 'tiles waiting': 0, 'tiles made for nothing': 0, 'the land under one': true, 'off the ground': false };
/** How many times the ground moved under them at the last place. */
const told = { moves: 0 };

describe("the planet terrain's land", { timeout: 60_000 }, () => {
  afterEach(() => {
    planet().lod.onWant = null;
    recentre('gate');
  });

  it('all comes, wherever one is', () => {
    const terrain = new Terrain(card(), program);
    // (The two places it was found at, near an edge of the cube the planet is mapped on: its cells and its pieces are small there, more of them as near than there is
    // room for; a corner, where they are the smallest.)
    for (const at of [[-42.533, 57.637], [39.392, -35.015], [35.264, 45]] as const) {
      expect(settled(terrain, at), String(at)).toEqual(WHOLE);
      expect(terrain.share, String(at)).toBeLessThan(0.9);
      expect(told.moves, String(at)).toBeGreaterThan(0);
    }
    // (Two more where it never came, told by other sessions: on foot, and from 3 km up.)
    expect(settled(terrain, [42.82, 88.21], { fly: 2 })).toEqual(WHOLE);
    expect(settled(terrain, [-33.283, 132.192], { fly: 3000 })).toEqual(WHOLE);
    // (In a face's middle all have room: in detail as far as it is set to again.)
    expect(settled(terrain, [0, 0])).toEqual(WHOLE);
    expect(terrain.share).toBe(1);
  });

  it('all comes however fine it is set and however few pieces are held, from up high and back down, and as one turns', () => {
    const terrain = new Terrain(card(), program);
    const [edge, middle] = [[39.392, -35.015], [-23.595, 166.63]] as const;
    expect(settled(terrain, middle, { detail: PRESETS.Ultra }), 'Ultra').toEqual(WHOLE);
    expect(settled(terrain, edge, { detail: PRESETS.Low }), 'Low').toEqual(WHOLE);
    expect(settled(terrain, edge, { detail: { ...PRESETS.Low, memory: DETAIL_RANGES.memory[0] } }), 'the fewest pieces').toEqual(WHOLE);
    expect(settled(terrain, edge, { fly: 30_000 }), '30 km up').toEqual(WHOLE);
    expect(settled(terrain, edge), 'back down').toEqual(WHOLE);
    expect(settled(terrain, edge, { yaw: Math.PI }), 'turned round').toEqual(WHOLE);
  });

  it('has pieces enough for what each preset sets, but Ultra, in a face’s middle', () => {
    for (const name of ['Low', 'Medium', 'High'] as const) {
      const terrain = new Terrain(card(), program);
      // (0.50, 0.44 of its face. Halfway to an edge, 0.65, 0.77, Medium lacks a hundredth or two since the climate of 2026-12-12.)
      expect(settled(terrain, [5, 90], { detail: PRESETS[name] }), name).toEqual(WHOLE);
      expect(terrain.share, name).toBe(1);
    }
  });
});

describe('Play in 3D shown', () => {
  it('once its land round him is all there, never while it is still coming; a land that has stopped coming not waited for, nor anything past a while', () => {
    // Calm, none of it missing: at once.
    expect(landShown({ calm: SHOWN.calm + 1, missing: 0, drawnFor: 1, stillFor: 0 })).toBe(true);
    // Still coming, steadily, past the old 7 s: waited for (opened a little way from the gate, the sky showed through at 7 s).
    expect(landShown({ calm: 0, missing: 37, drawnFor: 7.5, stillFor: 0.1 })).toBe(false);
    expect(landShown({ calm: SHOWN.calm + 1, missing: 3, drawnFor: 20, stillFor: 1 })).toBe(false);
    // Stopped coming: given up once it has been drawn long enough, not before.
    expect(landShown({ calm: 0, missing: 9, drawnFor: SHOWN.waits + 0.1, stillFor: SHOWN.stalls + 0.1 })).toBe(true);
    expect(landShown({ calm: 0, missing: 9, drawnFor: 2, stillFor: SHOWN.stalls + 0.1 })).toBe(false);
    // Past a while, whatever it does.
    expect(landShown({ calm: 0, missing: 9, drawnFor: SHOWN.most + 0.1, stillFor: 0 })).toBe(true);
  });

  it('knows how long its land has been still: nothing more made, asked for or held', () => {
    const watch = new LandWatch();
    expect(watch.step({ made: 16, missing: 37, nodes: 100 }, 1000)).toBe(0);
    expect(watch.step({ made: 16, missing: 37, nodes: 100 }, 3500)).toBe(2.5);
    expect(watch.step({ made: 16, missing: 30, nodes: 140 }, 4000)).toBe(0);
    expect(watch.step({ made: 0, missing: 0, nodes: 449 }, 4100)).toBe(0);
    expect(watch.step({ made: 0, missing: 0, nodes: 449 }, 9100)).toBe(5);
  });

  it('as a page opens and at the end of a trip alike', () => {
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    const lines = page.split('\n');
    expect(lines.find((l) => l.includes('if (preparingNow.current && r.firstDrawn && '))).toContain('landShown({');
    // (Nothing of it seen before, half made: the preparing view covers all of it; the owner, 2026-12-15.)
    const css = readFileSync(new URL('../src/tuner/camera/camera.css', import.meta.url), 'utf8').replace(/\r/g, '');
    expect(css).toMatch(/\.camera-trial-preparing \{[^}]*inset: 0;[^}]*background: #000;/);
    expect(lines.find((l) => l.includes('if (comes.drawn && '))).toContain('landShown({');
  });
});

describe('the units the land’s maker reads by', () => {
  it('hold its own pictures before its first draw of a beat: the cockpit’s HUD draws by one of them (the owner, 2026-12-17: the land spiky as the jumper takes off)', () => {
    const land = readFileSync(new URL('../src/tuner/camera/glTerrain.ts', import.meta.url), 'utf8');
    const making = land.slice(land.indexOf('gl.useProgram(this.maker.p);'));
    const own = making.indexOf('[[FINE_UNIT, this.fine.tex], [FINE_RIVERS_UNIT, this.fine.rivers]]');
    expect(own).toBeGreaterThan(0);
    expect(own).toBeLessThan(making.indexOf('gl.drawArrays('));
  });
});
