// The free camera's trial (src/tuner/camera/rig.ts, land.ts).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { padAsks } from '../src/tuner/camera/hand.ts';
import { isSeen, planesOf } from '../src/tuner/camera/cull.ts';
import { FROM, GROUND_SPAN, ROUND, RINGS, SECTORS, farTriangles, ringAt, sectorSees, spanFor } from '../src/tuner/camera/far.ts';
import { lightOf, reflects, starLight } from '../src/tuner/camera/light.ts';
import { DETAIL_DEFAULTS, DETAIL_RANGES, nearOf, PRESETS } from '../src/tuner/camera/detail.ts';
import { heldTo } from '../src/tuner/camera/pieces.ts';
import { CARDS_FROM, ringOf } from '../src/tuner/camera/grassCards.ts';
import { KINDS, farMesh, isRock, thingMesh, type Grown } from '../src/tuner/camera/things.ts';
import { OWN_AT } from '../src/tuner/camera/relief.ts';
import { broadOf, FINE_AT_GATE, GROVES, groundAt, groundOfPiece, heightAt, noise, ownAt, pieceAt, PIECE, points, wood, woodBy, WOODS, WOODS_COVER, woodsMean, type Stood } from '../src/tuner/camera/land.ts';
import { COVERS, STANDS, standOf, type Cover } from '../src/tuner/camera/cover.ts';
import { onSlope, tooSteep, RIG_DEFAULTS, eyeFor, rigAt, rigged, shifted, speedFor, wheeled, widened, type Ask, type Rig, type Sprung, type Who } from '../src/tuner/camera/rig.ts';

const WHO: Who = { x: 0, y: 0, z: 0, vx: 0, vz: 0, facing: Math.PI, sprints: false, crouches: false };
const ASK: Ask = { turn: 0, way: 0, drag: { x: 0, y: 0 }, view: 'middle', map: false };
const flat = () => 0;
const run = (r: Rig, seconds: number, who: Partial<Who> = {}, ask: Partial<Ask> = {}, land: (x: number, z: number) => number = flat) => {
  for (let i = 0; i < seconds * 60; i++) r = rigged(r, RIG_DEFAULTS, { ...WHO, ...who }, { ...ASK, ...ask }, land, 1 / 60);
  return r;
};
const start = rigAt(WHO);

describe('how far the land is detailed', () => {
  // (The owner, 2026-12-10: its sliders, detail.ts. What follows from how far its near land goes keeps each seam inside it, as it was set by hand for 270 m.)
  it('keeps its handovers inside its near land, whatever it is set to', () => {
    const [min, max, step] = DETAIL_RANGES.near;
    for (let near = min; near <= max; near += step) {
      const n = nearOf(near);
      expect(n.sure).toBeCloseTo(near - PIECE / Math.SQRT2, 9);
      // (The eye some metres behind whom it follows: room for it.)
      expect(n.ground[1], String(near)).toBeLessThanOrEqual(n.sure - 6);
      expect(n.ground[0]).toBeLessThan(n.ground[1]);
      // (Its far mesh left out within 80 m of its middle, made again 45 m on.)
      expect(n.hidden + 80).toBeLessThanOrEqual(n.sure);
      expect(n.under).toBeGreaterThanOrEqual(near + PIECE / Math.SQRT2 + 45);
      expect(n.fine).toBeGreaterThan(n.under);
    }
    // As it was at 270 m: its ground from 130 to 235 m.
    expect(nearOf(270).ground.map(Math.round)).toEqual([130, 235]);
    expect(heldTo({ x: 0, z: 0 }, 400).length).toBeGreaterThan(heldTo({ x: 0, z: 0 }).length);
  });
  it("keeps its finer levels' reach within what their slots hold and its first view waits for", () => {
    const [lo, hi] = DETAIL_RANGES.levels;
    expect(lo).toBeGreaterThanOrEqual(0.3);
    expect(hi).toBeLessThanOrEqual(2.5);
    expect(DETAIL_RANGES.grass[0]).toBeGreaterThan(26 - 1);
    // (Its trees: farther the better its quality, High's own the code's; there a tree 12 m high is under two pixels, flying, 1,080 of them down the window: 6.5 km,
    // the owner's choice for performance, 2026-12-13, where 10 km made it about one. Its grass the same way.)
    const far = Object.values(PRESETS).map((p) => p.trees);
    expect(far).toEqual([...far].sort((a, b) => a - b));
    for (const km of far) expect(km >= DETAIL_RANGES.trees[0] && km <= DETAIL_RANGES.trees[1]).toBe(true);
    expect((12 / (PRESETS.High.trees * 1000)) * (540 / Math.tan(Math.PI / 6))).toBeCloseTo(1.7, 1);
    expect(Object.values(PRESETS).map((p) => [p.trees, p.grass])).toEqual([[3, 200], [5, 500], [6.5, 750], [8, 1000]]);
    expect([DETAIL_DEFAULTS.trees, DETAIL_DEFAULTS.grass]).toEqual([PRESETS.High.trees, PRESETS.High.grass]);
    expect(Object.keys(DETAIL_DEFAULTS).sort()).toEqual(Object.keys(DETAIL_RANGES).sort());
  });
});

describe('its far land from any height', () => {
  // (docs/PLANET_TERRAIN_PLAN.md phase 0, 2026-12-10.)
  it('keeps one span near the ground, and none with a hole under the eye where no near land is', () => {
    expect(spanFor(0)).toBe(GROUND_SPAN);
    expect(spanFor(50, spanFor(0))).toBe(GROUND_SPAN);
    expect(spanFor(5000)[0]).toBeGreaterThan(FROM);
    expect(spanFor(5000, GROUND_SPAN, true)[0]).toBe(FROM);
    const high = spanFor(20_000);
    expect(spanFor(21_000, high)).toBe(high);
  });
});

describe('its grass far off', () => {
  // (The owner, 2026-12-10: grass to 1 km. Past the near grass, rings twice as far out each, of cells twice as big: as many cells to each, the same cost.)
  it('has as many cells in each ring, each ring where the last ends', () => {
    const cells = (r: number) => {
      const { inner, outer, cell } = ringOf(r);
      return (Math.PI * (outer ** 2 - inner ** 2)) / cell ** 2;
    };
    expect(ringOf(0).inner).toBe(CARDS_FROM);
    for (let r = 1; r < 6; r++) {
      expect(ringOf(r).inner).toBe(ringOf(r - 1).outer);
      expect(cells(r)).toBeCloseTo(cells(0), 6);
      expect(ringOf(r).across).toBe(2 * ringOf(r - 1).across);
    }
    // (To 1 km, the most it may be set to: five rings.)
    expect(ringOf(4).outer).toBeGreaterThanOrEqual(DETAIL_RANGES.grass[1]);
  });
});

describe("the trial's woods", () => {
  // (The owner, 2026-12-10: the levels' seams. One pattern from space to the gate: what the far land and the planet draw where the groves are too small
  // to see is how much of the land they cover, turf.ts woodsAt.)
  const places = Array.from({ length: 60_000 }, (_, i) => [((i * 7919) % 60_000) * 3.7 - 1e5, ((i * 104_729) % 60_000) * 2.9 - 9e4] as const);
  const smooth = (a: number, b: number, v: number) => {
    const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
    return t * t * (3 - 2 * t);
  };
  it('covers as much of the land, seen close or from afar', () => {
    const [a, b] = WOODS_COVER.map(Number) as [number, number];
    let [close, far] = [0, 0];
    for (const [x, z] of places) {
      close += wood(x, z);
      far += 1 - smooth(a, b, WOODS.at - WOODS.steep * (broadOf(x, z) - WOODS.over));
    }
    expect(close / places.length).toBeCloseTo(far / places.length, 1);
    expect(far / places.length).toBeCloseTo(WOODS.mean, 1);
  });
  it("is where its country is wooded: half of it where it is at the far land's old edge, all of it well in, none well out", () => {
    const share = (lo: number, hi: number) => {
      const at = places.filter(([x, z]) => broadOf(x, z) > lo && broadOf(x, z) < hi);
      return at.reduce((s, [x, z]) => s + wood(x, z), 0) / at.length;
    };
    expect(share(WOODS.over - 0.01, WOODS.over + 0.01)).toBeCloseTo(0.5, 1);
    expect(share(0.6, 1)).toBeGreaterThan(0.95);
    expect(share(0, 0.25)).toBeLessThan(0.05);
  });
  // (docs/biomes-plan/10, phase 6b: each cover's trees standing their own way, the owner's B15.)
  const alone = (c: Cover): Stood => [STANDS[c].closed, STANDS[c].fine, STANDS[c].over];
  /** Its gaps on a 2 m grid over four squares of 500 m: how much of the land, how many a hectare, how big in the middle and on average, m². */
  const gapsOf = (m: Stood) => {
    const areas: number[] = [];
    let [open, cells] = [0, 0];
    for (const [x0, z0] of [[1000, 2000], [-30000, 5000], [52000, -41000], [7000, 66000]] as const) {
      const N = 250;
      const g = Uint8Array.from({ length: N * N }, (_, k) => (woodBy(points.at(x0 + 2 * (k % N), z0 + 2 * Math.floor(k / N)), m) < 0.5 ? 1 : 0));
      const seen = new Uint8Array(N * N);
      for (let k = 0; k < N * N; k++) {
        cells++;
        open += g[k]!;
        if (!g[k] || seen[k]) continue;
        let n = 0;
        const stack = [k];
        seen[k] = 1;
        while (stack.length) {
          const c = stack.pop()!;
          n++;
          for (const [di, dj] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
            const [i, j] = [(c % N) + di, Math.floor(c / N) + dj];
            if (i >= 0 && j >= 0 && i < N && j < N && g[j * N + i] && !seen[j * N + i]) {
              seen[j * N + i] = 1;
              stack.push(j * N + i);
            }
          }
        }
        areas.push(4 * n);
      }
    }
    areas.sort((a, b) => a - b);
    return { share: open / cells, perHectare: areas.length / (cells * 4e-4), middle: areas[areas.length >> 1]!, mean: areas.reduce((s, a) => s + a, 0) / areas.length };
  };
  it("stands each cover's trees its own way: the same share close or from afar", () => {
    for (const c of COVERS) {
      const m = alone(c);
      const close = places.reduce((s, [x, z]) => s + woodBy(points.at(x, z), m), 0) / places.length;
      expect(close, c).toBeCloseTo(woodsMean(m), 1);
    }
    // (The groves of old as they were; a savanna's trees standing apart, on no wood's groves.)
    expect(places.every(([x, z]) => woodBy(points.at(x, z), GROVES) === wood(x, z))).toBe(true);
    expect(places.every(([x, z]) => woodBy(points.at(x, z), alone('savanna')) === 1)).toBe(true);
  });
  it("opens a closed roof in gaps of fallen trees, as many and as big as the sources' (S227, S228, S230)", () => {
    const woods = gapsOf(alone('woods'));
    // (Old broadleaf woods: 3 to 10 % of them, 2.7 to 3.6 gaps a hectare, 118 to 317 m² on average.)
    expect(woods.share).toBeGreaterThan(0.03);
    expect(woods.share).toBeLessThan(0.1);
    expect(woods.perHectare).toBeGreaterThan(2);
    expect(woods.perHectare).toBeLessThan(4.5);
    expect(woods.mean).toBeGreaterThan(100);
    expect(woods.mean).toBeLessThan(320);
    // (A jungle's smaller, a taiga's fewer: its burns make its openings, phase 6b's next.)
    const [jungle, taiga] = [gapsOf(alone('jungle')), gapsOf(alone('taiga'))];
    expect(jungle.middle).toBeLessThan(woods.middle);
    expect(taiga.share).toBeLessThan(woods.share);
  });
  it('opens more of them on ridges and sunny slopes, fewer on a valley floor, the cold woods the other way to the sun (5.4)', () => {
    const one = (c: Cover) => Float32Array.from(COVERS, (o) => (o === c ? 1 : 0));
    const over = (c: Cover, floor: number, ridge: number, sunny: number) => standOf(one(c), floor, ridge, sunny)[2];
    expect(over('woods', 0, 1, 0)).toBeLessThan(over('woods', 0, 0, 0));
    expect(over('woods', 1, 0, 0)).toBeGreaterThan(over('woods', 0, 0, 0));
    expect(over('woods', 0, 0, 1)).toBeLessThan(over('woods', 0, 0, 0));
    expect(over('taiga', 0, 0, 1)).toBeGreaterThan(over('taiga', 0, 0, 0));
    // (A wood on a ridge some four times as open as on the flat; on a valley's floor hardly open at all.)
    expect(gapsOf([1, 0, over('woods', 0, 1, 0)]).share).toBeGreaterThan(3 * gapsOf(alone('woods')).share);
    expect(gapsOf([1, 0, over('woods', 1, 0, 0)]).share).toBeLessThan(0.01);
  });
  it('measures how much its groves cover by their threshold', () => {
    const [a, b] = WOODS_COVER.map(Number) as [number, number];
    const close = places.map(([x, z]) => noise(x / 38, z / 38, 5) * 0.75 + noise(x / 15, z / 15, 6) * 0.25);
    for (const t of [0.3, 0.4, 0.5, 0.6, 0.7]) expect(close.filter((c) => c > t).length / close.length, String(t)).toBeCloseTo(1 - smooth(a, b, t), 1);
  });
});

describe('the free camera', () => {
  it('looks where the mouse turns it at once through their eyes, softly otherwise', () => {
    // (The owner, 2026-12-10: "When in 1st person, remove the smoothing on mouse view to make it snappier".)
    const drag = { x: 120, y: -40 };
    const eyes = rigged(run(start, 1, {}, { view: 'eyes' }), RIG_DEFAULTS, WHO, { ...ASK, view: 'eyes', drag }, flat, 1 / 60);
    expect(eyes.yaw).toBe(eyes.yawTo);
    expect(eyes.pitch).toBe(eyes.pitchTo);
    const behind = rigged(run(start, 1), RIG_DEFAULTS, WHO, { ...ASK, drag }, flat, 1 / 60);
    expect(Math.abs(behind.yaw - behind.yawTo)).toBeGreaterThan(0.01);
  });

  it('stands behind whoever walks, where they leave it while they stand still', () => {
    const eye = eyeFor(run(start, 3), RIG_DEFAULTS, flat);
    expect(eye.x).toBeCloseTo(0);
    expect(Math.hypot(eye.z, eye.y - RIG_DEFAULTS.high)).toBeCloseTo(RIG_DEFAULTS.far, 1);
    const turned = run(start, 0.5, {}, { turn: 1 });
    expect(run(turned, 6).yaw).toBeCloseTo(turned.yawTo, 2);
  });
  it('comes round behind whoever runs across it, not who runs towards it', () => {
    expect(run(start, 9, { vx: 3.8 }).yaw).toBeCloseTo(-Math.PI / 2, 1);
    expect(Math.abs(run({ ...start, alone: 0 }, 1, { vx: 3.8 }).yaw)).toBeLessThan(0.01);
    expect(Math.abs(run(start, 5, { vz: 3.8 }).yaw)).toBeLessThan(0.01);
    expect(run(start, 5, { vx: 3.8 }, { view: 'eyes' }).yaw).toBeCloseTo(0);
  });
  it('leaves the view alone while they walk, whichever way; and past the angle it follows within', () => {
    const up = run(start, 0.4, {}, { way: 1 });
    const walks = run(up, 8, { vx: 1.5 });
    expect([walks.yaw, walks.pitch]).toEqual([expect.closeTo(0), expect.closeTo(up.pitchTo)]);
    const back = (150 * Math.PI) / 180;
    expect(run(start, 5, { vx: 3.8 * Math.sin(back), vz: -3.8 * Math.cos(back) }).yaw).toBeCloseTo(0);
  });
  it('comes back to its slant as they walk, not while they stand', () => {
    const down = run(start, 2, {}, { way: -1 });
    expect(run(down, 6).pitch).toBeCloseTo(down.pitchTo, 2);
    expect((run(down, 8, { vz: -3.8 }).pitch * 180) / Math.PI).toBeCloseTo(RIG_DEFAULTS.rest, 0);
  });
  it('lets them drift on the screen, then comes over their shoulder, and back near the middle as they go forward', () => {
    const s = RIG_DEFAULTS;
    const going = (aside: number, v = 3.8) => ({ vx: v * Math.sin((aside * Math.PI) / 180), vz: -v * Math.cos((aside * Math.PI) / 180), facing: Math.PI - (aside * Math.PI) / 180 });
    const to = (r: Rig, seconds: number, aside: number, drift = 2, v = 1.5) => {
      for (let i = 0; i < seconds * 60; i++) r = rigged(r, { ...s, drift }, { ...WHO, ...going(aside, v) }, ASK, flat, 1 / 60);
      return r;
    };
    // Forward and aside: they drift on the screen that way, no shoulder.
    const drifts = to(start, 6, 45);
    expect([drifts.side[0], drifts.slack[0]]).toEqual([expect.closeTo(0, 1), expect.closeTo(s.slack, 1)]);
    expect(eyeFor(drifts, s, flat).x).toBeLessThan(-0.8 * s.slack);
    // Sideways: first they drift, then the shoulder.
    const first = to(start, 0.7, 90);
    expect(first.side[0]).toBeCloseTo(0);
    expect(first.slack[0]).toBeGreaterThan(0.1);
    const right = to(start, 9, 90);
    expect([right.side[0], right.slack[0]]).toEqual([expect.closeTo(s.side, 1), expect.closeTo(0, 1)]);
    expect(to(start, 2, 90, 1).side[0]).toBeGreaterThan(2 * to(start, 2, 90, 4).side[0]);
    // Forward: gently back to the middle. They stop: at rest where it is.
    expect(to(right, 0.5, 0).side[0]).toBeGreaterThan(0.7 * s.side);
    const forward = to(right, 9, 0);
    expect([forward.side[0], forward.slack[0]]).toEqual([expect.closeTo(s.keep, 1), expect.closeTo(0, 1)]);
    expect(eyeFor(to(drifts, 9, 0), s, flat).x).toBeCloseTo(-s.keep, 1);
    // (From the one, then the other: on the side it came from last.)
    expect(eyeFor(to(to(forward, 6, 45), 9, 0), s, flat).x).toBeCloseTo(-s.keep, 1);
    const rest = run(right, 4);
    expect(Math.abs(rest.side[0] - right.side[0])).toBeLessThan(0.1);
  });
  it('looks no higher and no lower than it may, and never from up high', () => {
    const down = run(start, 5, {}, { way: -1 });
    expect((down.pitch * 180) / Math.PI).toBeCloseTo(RIG_DEFAULTS.down, 0);
    expect(eyeFor(run(down, 2, {}, { view: 'far', way: -1 }), RIG_DEFAULTS, flat).y).toBeLessThan(RIG_DEFAULTS.high + 1.8 * RIG_DEFAULTS.far * Math.sin((RIG_DEFAULTS.down * Math.PI) / 180) + 0.3);
    expect((run(start, 5, {}, { way: 1 }).pitch * 180) / Math.PI).toBeCloseTo(-RIG_DEFAULTS.up, 0);
  });
  it('is brought closer by the land behind it, never into it', () => {
    const hill = (_: number, z: number) => Math.max(0, (z - 1) * 2);
    const r = run(start, 3, {}, {}, hill);
    expect(r.far).toBeLessThan(RIG_DEFAULTS.far / 2);
    const eye = eyeFor(r, RIG_DEFAULTS, hill);
    expect(eye.y).toBeGreaterThan(hill(0, eye.z) + 0.2);
  });
  it('sees through their eyes, and goes up to the map and back from there', () => {
    const eyes = run(start, 3, {}, { view: 'eyes' });
    const eye = eyeFor(eyes, RIG_DEFAULTS, flat);
    expect([eye.x, eye.y, eye.z]).toEqual([0, RIG_DEFAULTS.eyes, 0].map((v) => expect.closeTo(v, 2)));
    const map = run(eyes, 5, {}, { view: 'eyes', map: true });
    expect(eyeFor(map, RIG_DEFAULTS, flat).y).toBeGreaterThan(800);
    expect(eyeFor(run(map, 5, {}, { view: 'eyes' }), RIG_DEFAULTS, flat).y).toBeCloseTo(RIG_DEFAULTS.eyes, 1);
  });
  it('keeps their speed between the slowest and the fastest', () => {
    const s = { ...RIG_DEFAULTS, slowest: 1, fastest: 3, jogs: 2.5, jogLeast: 2.5 };
    expect([0.001, 1].map((t) => speedFor(s, t, null))).toEqual([expect.closeTo(1, 1), 3]);
    expect([0.2, 2, Infinity].map((v) => speedFor(s, 1, v))).toEqual([1, 2, 3]);
    expect([speedFor(s, 1, Infinity, 1.5), speedFor(s, 1, null, 1.5)]).toEqual([1.5, 1.5]);
  });
  it('jogs from so much asked, never slower than its slowest jog; the wheel goes past the gap both ways', () => {
    const s = { ...RIG_DEFAULTS, slowest: 1, fastest: 3.8, jogs: 2.5, jogLeast: 3.5 };
    expect([2.4, 2.5, 3.6, 5].map((v) => speedFor(s, 1, v))).toEqual([2.4, 3.5, 3.6, 3.8]);
    const at = ((2.4 - 1) / 2.8) ** (1 / s.curveWalk);
    expect([speedFor(s, at, null), speedFor(s, at, null, Infinity, true)]).toEqual([expect.closeTo(2.4), 3.5]);
    expect([wheeled(s, 3.5, -0.35), wheeled(s, 2.45, 0.35), wheeled(s, 3.5, 0.35)]).toEqual([expect.closeTo(2.45), 3.5, Infinity]);
  });
  it('goes slower up a slope, and down a steep one; a jog stays a jog', () => {
    const s = { ...RIG_DEFAULTS, jogs: 2.2, uphill: 40, downhill: 25, level: 5 };
    const five = Math.tan((4.9 * Math.PI) / 180);
    expect([0, five, -five, 1 / 3].map((g) => onSlope(s, 3.8, g))).toEqual([3.8, 3.8, 3.8, expect.closeTo(2.4, 1)]);
    expect(onSlope(s, 1.5, 1 / 3)).toBeCloseTo(0.9);
    expect(onSlope(s, 1.5, -1 / 3)).toBeLessThan(1.3);
    expect(onSlope(s, 1.5, -1 / 3)).toBeGreaterThan(onSlope(s, 1.5, 1 / 3));
    expect(onSlope(s, 3.2, 2)).toBeCloseTo(2.4);
  });
  it('sprints up no slope of 18° or more, down none of 24°, and again once it is 3° less', () => {
    const s = { ...RIG_DEFAULTS, sprintUp: 18, sprintDown: 24 };
    const at = (degrees: number, was = false) => tooSteep(s, Math.tan((degrees * Math.PI) / 180), was);
    expect([0, 17.9, 18.1, -18.1, -23.9, -24.1].map((d) => at(d))).toEqual([false, false, true, false, false, true]);
    expect([16, 14.9, -22, -20.9].map((d) => at(d, true))).toEqual([true, false, true, false]);
  });
  it('sees wider in a jog, and wider still in a sprint', () => {
    const s = { ...RIG_DEFAULTS, widerJog: 3 };
    expect([run(start, 6, { vz: -2 }), run(start, 6, { vz: -3.6 }), run(start, 6, { vz: -6, sprints: true })].map((r) => widened(r, s))).toEqual([0, s.widerJog, s.widerJog + s.wider].map((v) => expect.closeTo(v, 1)));
  });
  it('goes from a walk to a jog, and the view from one width to another, without a jolt', () => {
    let gear: Sprung = [0, 0];
    gear = shifted(gear, 3.8, RIG_DEFAULTS, 1 / 60);
    expect(gear[0]).toBeGreaterThan(2);
    gear = [1.5, 0];
    for (let i = 0; i < 120; i++) {
      const was = gear;
      gear = shifted(gear, 3.8, RIG_DEFAULTS, 1 / 60);
      expect(gear[0] - was[0]).toBeLessThan(0.1);
      expect(gear[0]).toBeLessThan(3.81);
    }
    expect(gear[0]).toBeCloseTo(3.8, 1);
    const first = run(start, 0.1, { vz: -6, sprints: true });
    expect(widened(first, RIG_DEFAULTS)).toBeLessThan(0.2 * RIG_DEFAULTS.wider);
  });
  it('reads a stick: nothing at rest, gentle near its middle', () => {
    const pad = (v: number) => padAsks({ connected: true, mapping: 'standard', axes: [0, 0, 0, v], buttons: [] });
    expect([pad(-1), pad(0.1), pad(1)]).toEqual([1, 0, -1]);
    expect(pad(-0.5)).toBeGreaterThan(0.1);
    expect(pad(-0.5)).toBeLessThan(0.4);
  });
  it('lights the land by its star and its brightest moon through its own air alone (docs/real-sky-plan/05 phase 2): nothing from nowhere', () => {
    const lum = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
    // (A plain air: what it leaves of a body's light and the sky's light from it, by the body's height's sine.)
    const through = (s: number) => (s > 0 ? ([0.9, 0.85, 0.75] as const) : ([0, 0, 0] as const));
    const sky = (s: number) => (s > -0.2 ? ([0.04, 0.07, 0.12].map((c) => c * Math.max(0, s + 0.2)) as [number, number, number]) : ([0, 0, 0] as const));
    const at = (sun: [number, number, number], more: object = {}) => starLight({ sun, bodies: [], star: [1, 1, 1], eclipsed: 0, through, sky, eye: Math.PI, ...more });
    // (The star's light as its air leaves it, the sky's as its table has it, counted as a white matte ground gives them off (over pi, times the eye).)
    const noon = at([0.4, 0.8, 0.4472]);
    noon.direct.forEach((d, i) => expect(d).toBeCloseTo(through(0.8)[i]!, 9));
    noon.ambient.forEach((a, i) => expect(a).toBeCloseTo(sky(0.8)[i]!, 9));
    expect(at([0.4, 0.8, 0.4472], { eye: 2 * Math.PI }).direct[0]).toBeCloseTo(2 * noon.direct[0]!, 9);
    // (Its shadows the sun's way, as the land lies: right, up, behind.)
    expect(noon.from[2]).toBeCloseTo(-0.4472, 4);
    // (Set: the sun's own light gone, the twilight's sky's left; deep in the night, nothing.)
    const dusk = at([0.99, -0.1, 0.1]);
    expect(lum(dusk.direct)).toBe(0);
    expect(lum(dusk.ambient)).toBeGreaterThan(0);
    expect(lum(at([0.9, -0.43, 0.1]).ambient) + lum(at([0.9, -0.43, 0.1]).direct)).toBe(0);
    // (A moon hiding half the sun: half its light, sun's and sky's.)
    expect(lum(at([0.4, 0.8, 0.4472], { eclipsed: 0.5 }).direct)).toBeCloseTo(lum(noon.direct) / 2, 9);
    // (At night a moon up: its light, a share of the star's, through the same air; the shadows its way.)
    const moon = { at: [0.6, 0.6, 0.5292] as [number, number, number], light: [2e-6, 2e-6, 1.8e-6] as [number, number, number] };
    const moonlit = at([0.9, -0.43, 0.1], { bodies: [moon] });
    expect(moonlit.from[0]).toBeCloseTo(0.6, 4);
    moonlit.direct.forEach((d, i) => expect(d).toBeCloseTo(moon.light[i]! * through(0.6)[i]!, 15));
    // (By day the moon's direct light is the weaker: on level ground with the sky's, the shadows the sun's.)
    expect(at([0.4, 0.8, 0.4472], { bodies: [moon] }).from[2]).toBeCloseTo(-0.4472, 4);
    // (Every moon, docs/real-sky-plan/05 phase 4: a second, fainter, lights as level ground has it; the shadows the strongest's, whichever comes first.)
    const faint = { at: [-0.6, 0.8, 0] as [number, number, number], light: [1e-6, 1e-6, 1e-6] as [number, number, number] };
    for (const bodies of [[moon, faint], [faint, moon]]) {
      const two = at([0.9, -0.43, 0.1], { bodies });
      expect(two.from[0]).toBeCloseTo(0.6, 4);
      two.direct.forEach((d, i) => expect(d).toBeCloseTo(moon.light[i]! * through(0.6)[i]!, 15));
      two.ambient.forEach((a, i) => expect(a).toBeCloseTo(moon.light[i]! * sky(0.6)[i]! + faint.light[i]! * (sky(0.8)[i]! + through(0.8)[i]! * 0.8), 15));
    }
    // (What a colour as written reflects: sRGB made linear, a mid-grey stone's 13 %.)
    expect(reflects(0.4)).toBeCloseTo(0.133, 3);
    expect(reflects(1)).toBeCloseTo(1, 9);
    // (The renderer gives it the real sun, the brightest moon where the eye is, the star, the eclipse, the air's table and the eye; no 2D light but
    // before its planet's air is known.)
    const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');
    expect(trial).toContain('const lit = starLight({ sun: v.sky.sun, bodies, star: globe.star, eclipsed: v.sky.eclipsed, through: (sine) => sunLeft(air, high, sine), sky, eye, night: globe.night });');
    // (Its other suns, and the giant: a second sun 2 degrees from the sun casts the same shadow, its light down it; 20 degrees off, as level ground has it.)
    const second = (deg: number) => ({ at: [Math.sin((deg * Math.PI) / 180) * 0.6, 0.8, Math.cos((deg * Math.PI) / 180) * 0.6] as [number, number, number], light: [0.5, 0.5, 0.5] as [number, number, number] });
    const sunWay: [number, number, number] = [0, 0.8, 0.6];
    const near = at(sunWay, { bodies: [second(2)] });
    near.direct.forEach((d, i) => expect(d).toBeCloseTo(1.5 * through(0.8)[i]!, 9));
    near.ambient.forEach((a, i) => expect(a).toBeCloseTo(1.5 * sky(0.8)[i]!, 9));
    const apart = at(sunWay, { bodies: [second(20)] });
    apart.direct.forEach((d, i) => expect(d).toBeCloseTo(through(0.8)[i]!, 9));
    apart.ambient.forEach((a, i) => expect(a).toBeCloseTo(1.5 * sky(0.8)[i]! + 0.5 * through(0.8)[i]! * 0.8, 9));
    expect(trial).toContain('    const lit = this.starLit(view, eye) ?? view.light;');
    expect(trial).toContain('    const landLit = { ...lit, ground: groundLight(lit, this.around) };');
    expect(trial).toContain('    const v: TrialView = { ...view, light: landLit, jumper };');
    expect(trial).not.toMatch(/shadedBy|withoutSky/);
  });
  it('lights level ground as the 2D land is, shared between the sun or a moon and the sky; nothing from nowhere', () => {
    const at = (up: number, more: object = {}) => lightOf({ light: [0.9, 0.8, 0.6], moonless: [0.9, 0.8, 0.6], sky: [0.3, 0.5, 0.8], sun: [0.4, up, Math.sqrt(0.84 - up * up)], moons: [], shows: 1, wash: null, ...more });
    for (const l of [at(0.6), at(0.08), at(-0.3), at(0.6, { shows: 0 })]) [0.9, 0.8, 0.6].forEach((c, i) => {
      expect(l.direct[i]! + l.ambient[i]!).toBeCloseTo(c, 6);
      expect(l.direct[i]).toBeGreaterThanOrEqual(0);
    });
    expect(at(0.6).direct[0]).toBeGreaterThan(0.25);
    // (The sun's is the warmer; none of it once it is down, or behind the clouds.)
    expect(at(0.6).direct[0] / at(0.6).direct[2]).toBeGreaterThan(at(0.6).ambient[0] / at(0.6).ambient[2]);
    expect([...at(-0.3).direct, ...at(0.6, { shows: 0 }).direct].every((c) => c < 1e-9)).toBe(true);
    const moons = [{ at: [0.6, 0.8, 0] as const, size: 1 }];
    expect(at(-0.3, { moons }).direct[1]).toBeLessThan(1e-9);
    expect(at(-0.3, { moons, moonless: [0.2, 0.2, 0.2] }).direct[1]).toBeGreaterThan(0.1);
    expect(at(-0.3, { moons, moonless: [0.2, 0.2, 0.2] }).from[0]).toBeCloseTo(0.6);
  });
  it('draws all that the eye sees, and not what is behind it', () => {
    // (An eye at 0, 2, 0 looking towards -z, as wide as it is high: 45° each side.)
    const planes = planesOf([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, -1, -1, 0, -2, -1, 0]);
    expect([[0, 2, -50], [45, 2, -50], [0, 2, 50], [80, 2, -50]].map(([x, y, z]) => isSeen(planes, x!, y!, z!, 1))).toEqual([true, true, false, false]);
    expect(isSeen(planes, 80, 2, -50, 30)).toBe(true);
    const shown = Array.from({ length: SECTORS }, (_, s) => sectorSees(s, 0, 0, planes));
    expect(shown.filter(Boolean).length).toBeLessThan(SECTORS / 2);
    for (let j = 0; j < ROUND; j++) {
      const a = (j / ROUND) * 2 * Math.PI;
      for (const r of [300, 5000, ringAt(RINGS - 1)]) if (isSeen(planes, r * Math.cos(a), 0, r * Math.sin(a), 0)) expect(shown[Math.floor((j * SECTORS) / ROUND)], String(j)).toBe(true);
    }
    expect(new Set(farTriangles()).size).toBe(RINGS * ROUND);
  });
  it('has things whose every corner faces somewhere, far ones of far fewer faces', () => {
    // (The rocks are each world's own: rocks.test.ts.)
    for (const kind of KINDS.filter((k): k is Grown => !isRock(k))) {
      const meshes = [thingMesh(kind), ...(kind === 'bush' ? [farMesh()] : [])];
      for (const m of meshes) {
        expect(m.length % 27).toBe(0);
        for (let i = 0; i < m.length; i += 9) expect(Math.hypot(m[i + 3]!, m[i + 4]!, m[i + 5]!), kind).toBeCloseTo(1, 3);
      }
      if (meshes[1]) expect(meshes[1].length).toBeLessThan(meshes[0]!.length / 3);
    }
  });
  it('walks a land that is the same each time, the gate on its ground, without a step between its pieces', () => {
    expect(pieceAt(2, -3)).toEqual(pieceAt(2, -3));
    // (Without its planet, its own relief alone, its finest bumps as they are at the gate: the planet puts the gate on its ground, cameraPlace.test.ts.)
    expect(heightAt(0, 0)).toBeCloseTo(ownAt(OWN_AT, 0, 0, false) + FINE_AT_GATE, 9);
    const { corners, triangles } = groundOfPiece(pieceAt(3, -2));
    for (let t = 0; t < triangles.length; t += 93) {
      const [x, y, z] = [0, 1, 2].map((k) => [0, 1, 2].reduce((sum, c) => sum + corners[triangles[t + c]! * 6 + k]! / 3, 0)) as [number, number, number];
      expect(groundAt(x, z)).toBeCloseTo(y, 3);
    }
    const [a, b] = [pieceAt(1, 1), pieceAt(2, 1)];
    expect(a.x + PIECE).toBe(b.x);
    expect(a.heights[5 * 23 + 21]).toBeCloseTo(b.heights[5 * 23 + 1]!, 4);
  });
});
