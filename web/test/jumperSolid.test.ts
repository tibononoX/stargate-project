// The puddle jumper as one who walks meets it (src/tuner/ships/solid.ts, camera/jumperHere.ts; docs/jumper-plan/09-flight.md, phase 2; the owner,
// 2026-12-14: "The jumper will need accurate physics ... make you go through its interior"): worked out from its own triangles; walked with the
// character's own steps (lib/character/moves.ts) on flat ground: up its ramp, through its cabin and the doorway in the wall between its rooms, into
// the cockpit and out again; kept out of its hull from outside, its benches and walls inside; its ramp shut and its door shut stop him; a camera
// stops short of its walls and hull; its floors kept when the land under them is made anew; in Play in 3D's space, turned as it is parked.
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import { surfaceAt } from '../src/lib/character/ground.ts';
import { standing } from '../src/lib/character/moves.ts';
import { moved, type Ground3 } from '../src/tuner/camera/onFoot.ts';
import { DOWN, STANDS, blockOf, blocksNear, floorOf, floorsNear } from '../src/tuner/camera/jumperHere.ts';
import { BUMP } from '../src/tuner/camera/rockSolids.ts';
import { BULKHEAD, FLOOR } from '../src/tuner/ships/cabin.ts';
import { makeJumper } from '../src/tuner/ships/jumper.ts';
import { outOfShip } from '../src/tuner/ships/glShip.ts';
import { RAMP } from '../src/tuner/ships/ramp.ts';
import { JUMPER } from '../src/tuner/ships/shape.ts';
import { CELL, WALKED, clearFor, plateOf, solidNow, solidOf, type ShipSolid } from '../src/tuner/ships/solid.ts';

let s: ShipSolid;
beforeAll(() => void (s = solidOf(makeJumper(), STANDS, DOWN)), 60_000);

// (Parked at the chart's middle, its nose along +z, on ground at 0 (or so much lower round it); his space far from the gate's ring, and what he gets up
// onto without a jump, as Play in 3D's are.)
const parked = { at: [0, 0, 0] as const, yaw: 0 };
const shift = { x: 0, z: 4000 };
const ground = (earth = 0): Ground3 => ({ eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 }, footing: 'buried', raised: 0, view: { width: 2e6, height: 1e3 }, free: false, solids: [], blocks: [], cover: null, earth: () => earth, back: () => 1, line: 0, drawn: () => -4, round: false, step: BUMP });
/** Where he is (its own frame, his feet on the chart's heights) after walking a way for so long from a place, the ship as given. */
function walk(look: { turn: number; door: number }, from: [number, number], way: [number, number], seconds: number, jumps = false, earth = 0) {
  const g = ground(earth);
  const now = solidNow(s, look);
  const near = (x: number, z: number) => {
    g.solids = floorsNear(now.floors, parked, shift, { x: x - shift.x, z: z - shift.z }, 2);
    g.blocks = blocksNear(now.boxes, parked, shift, { x: x - shift.x, z: z - shift.z }, 2);
  };
  near(from[0] + shift.x, from[1] + shift.z);
  // (Stood on what is under him no higher than the cabin's floor: not on its roof.)
  let m = standing({ x: from[0] + shift.x, y: surfaceAt(g, from[0] + shift.x, from[1] + shift.z, 1), z: from[1] + shift.z }, 0);
  let [highest, sunk] = [m.y, 0];
  for (let t = 0; t < seconds; t += 1 / 60) {
    near(m.x, m.z);
    m = moved(m, { x: way[0], z: way[1], pace: jumps ? 'run' : 'walk', jump: jumps && Math.floor(t * 2) % 2 === 0, crouch: false }, g, 1 / 60);
    highest = Math.max(highest, m.y);
    // (How far into what is there his feet are: the top of what he stands on over them.)
    if (m.grounded) sunk = Math.max(sunk, surfaceAt(g, m.x, m.z, m.y + 0.22) - m.y);
  }
  return { x: m.x - shift.x, y: m.y, z: m.z - shift.z, highest, sunk };
}
const open = { turn: DOWN, door: 1 };
const floorY = () => STANDS + s.floors[0]!.top0;
const behindRamp = -JUMPER.long / 2 - RAMP.long - 3;

// (Walks of some seconds each, beat by beat: a second or two alone, more beside the full check's others.)
describe('the jumper, solid', { timeout: 30_000 }, () => {
  it('is worked out from its own triangles: its floors where they are laid, its ramp down a slope from its hinge to a step over the ground', () => {
    for (const f of s.floors) {
      expect(f.top0).toBeGreaterThanOrEqual(FLOOR);
      expect(f.top0).toBeLessThan(FLOOR + 0.02);
    }
    expect(s.floors[0]!.z1).toBeCloseTo(BULKHEAD, 9);
    expect(s.floors[1]!.z1).toBeGreaterThan(BULKHEAD + 3.5);
    expect(s.deck.z1).toBeCloseTo(RAMP.hinge[1], 9);
    expect(Math.abs(s.deck.top1 - FLOOR)).toBeLessThan(0.03);
    // (Its end a step over the ground: no higher than he steps.)
    expect(s.deck.top0 + STANDS).toBeGreaterThan(0);
    expect(s.deck.top0 + STANDS).toBeLessThan(0.22);
    expect(s.fixed.length).toBeLessThan(12_000);
    expect(s.tops.length).toBeGreaterThan(500);
    expect(s.leaves.map((l) => l.side)).toEqual([1, -1]);
    expect(CELL).toBe(0.04);
  });

  it('is walked into: up its ramp, along its aft cabin, through the doorway, into the cockpit, as far as its console', () => {
    const w = walk(open, [0, behindRamp], [0, 1], 9);
    expect(w.z).toBeGreaterThan(BULKHEAD + 1);
    expect(w.y).toBeCloseTo(floorY(), 2);
  });

  it('and out again, down its ramp to the ground', () => {
    const w = walk(open, [0, BULKHEAD + 1.1], [0, -1], 9);
    expect(w.z).toBeLessThan(behindRamp + 2);
    expect(w.y).toBeLessThan(0.02);
  });

  it('keeps him out of its hull from outside, and inside off its benches and walls', () => {
    expect(walk(open, [3.5, 0], [-1, 0], 4).x).toBeGreaterThan(JUMPER.wide / 2 + 0.2);
    expect(walk(open, [-3.5, 0], [1, 0], 4).x).toBeLessThan(-JUMPER.wide / 2 - 0.2);
    expect(walk(open, [0, 6], [0, -1], 5).z).toBeGreaterThan(JUMPER.long / 2 - 0.3);
    for (const side of [1, -1]) {
      const w = walk(open, [0, -1.5], [side, 0], 3);
      expect(Math.abs(w.x)).toBeGreaterThan(0.1);
      expect(Math.abs(w.x)).toBeLessThan(1.075 - 0.25);
      expect(w.y).toBeCloseTo(floorY(), 2);
    }
  });

  it('stops him at its ramp’s side, down, where it is higher than he gets up onto; lets him step off it, and walk up it from its end', () => {
    // (The owner, 2026-12-14: "there is a problem with the ramp's collision, I keep going through it (when opened)": down, it had been stood on alone;
    // then "we just need to be able to walk up the ramp": its whole plate had met him a slice ahead of his feet, over ground a little lower than the
    // jumper's.)
    const mid = (s.deck.z0 + s.deck.z1) / 2;
    for (const side of [1, -1]) {
      const into = walk(open, [side * 2.5, mid], [-side, 0], 3);
      expect(Math.abs(into.x)).toBeGreaterThan(s.deck.x1);
      expect(into.sunk).toBeLessThan(0.01);
      const off = walk(open, [0, mid], [side, 0], 3);
      expect(Math.abs(off.x)).toBeGreaterThan(s.deck.x1 + 0.5);
      expect(off.y).toBeLessThan(0.02);
    }
    // (Up it from behind over ground lower than its foot, as high as he gets up onto; lower still, stopped at its end, never under it.)
    for (const drop of [0, 0.05, 0.12]) {
      const up = walk(open, [0, behindRamp], [0, 1], 9, false, -drop);
      expect(up.z, `${drop}`).toBeGreaterThan(BULKHEAD + 1);
      expect(up.y, `${drop}`).toBeCloseTo(floorY(), 2);
    }
    const low = walk(open, [0, behindRamp], [0, 1], 9, false, -0.25);
    expect(low.z).toBeLessThan(s.deck.z0);
    expect(low.highest).toBeLessThan(-0.24);
    // (Its edges, and its end slice whole.)
    const plate = plateOf(s, DOWN).boxes;
    const ramp = solidNow(s, open).parts.ramp;
    expect(ramp[0]).toEqual(plate[0]);
    expect(ramp.length).toBe(1 + 2 * (plate.length - 1));
    for (const b of ramp.slice(1)) expect(b.x1 - b.x0).toBeCloseTo(0.1, 9);
  });

  it('in Play in 3D, what is near the ground is risen onto smoothly; the 2D game keeps its step', () => {
    // (The owner, 2026-12-14: "anything close to the ground like this shouldn't stop the player and let him "bump" up smoothly", then "Don't put it too high".)
    expect(BUMP).toBe(0.3);
    const box = { x0: -1, x1: 1, z0: 4001, z1: 4003, top0: 0.28, top1: 0.28 };
    const go = (step: number | undefined) => {
      const g = { ...ground(), solids: [box], blocks: [box], step };
      let m = standing({ x: 0, y: 0, z: 4000 }, 0);
      const ys: number[] = [];
      for (let t = 0; t < 2; t += 1 / 60) {
        m = moved(m, { x: 0, z: 1, pace: 'walk', jump: false, crouch: false }, g, 1 / 60);
        ys.push(m.y);
      }
      return { z: m.z - 4000, ys };
    };
    const bumped = go(BUMP);
    expect(bumped.z).toBeGreaterThan(2);
    expect(bumped.ys.at(-1)).toBeCloseTo(0.28, 9);
    // (Not at once: no beat rises much more than 5 cm.)
    for (let i = 1; i < bumped.ys.length; i++) expect(bumped.ys[i]! - bumped.ys[i - 1]!).toBeLessThan(0.06);
    const stepped = go(undefined);
    expect(stepped.z).toBeLessThan(1);
    expect(Math.max(...stepped.ys)).toBeLessThan(0.01);
  });

  it('is shut by its ramp shut, and parted by its door shut', () => {
    const shut = walk({ turn: 0, door: 1 }, [0, behindRamp], [0, 1], 9);
    expect(shut.z).toBeLessThan(RAMP.hinge[1] - 0.5);
    expect(shut.highest).toBeLessThan(0.02);
    expect(walk({ turn: DOWN, door: 0 }, [0, -2], [0, 1], 5).z).toBeLessThan(BULKHEAD - 0.1);
    expect(walk({ turn: DOWN, door: 0 }, [0, BULKHEAD + 1.2], [0, -1], 5).z).toBeGreaterThan(BULKHEAD + 0.2);
  });

  it('is never gone into by jumping at it: what has room over it is landed on (its nose, its side)', () => {
    const nose = walk(open, [0, 6.5], [0, -1], 6, true);
    expect(nose.sunk).toBeLessThan(0.01);
    const side = walk(open, [2.6, 0], [-1, 0], 5, true);
    expect(side.sunk).toBeLessThan(0.01);
    expect(side.x).toBeGreaterThan(JUMPER.wide / 2 + 0.2);
  });

  it('follows its ramp on its way: its plate in the way where it is, walked on once no steeper than it can be, never stepped off the cabin’s floor while steeper', { timeout: 30_000 }, () => {
    for (const k of [0.15, 0.3, 0.45, 0.6, 0.75, 0.9]) {
      const turn = DOWN * k;
      const inside = walk({ turn, door: 1 }, [0, -1.5], [0, -1], 5);
      const behind = walk({ turn, door: 1 }, [0, behindRamp], [0, 1], 8);
      expect(inside.sunk, `${k}`).toBeLessThan(0.01);
      expect(behind.highest, `${k}`).toBeLessThan(0.02);
      expect(behind.z, `${k}`).toBeLessThan(RAMP.hinge[1] - 1);
      // (Steeper than it is walked on, he stays on the floor by its hinge; else he is on the floor, on the plate, or past it on the ground.)
      if (plateOf(s, turn).floors.length === 0) {
        expect(inside.z, `${k}`).toBeGreaterThan(RAMP.hinge[1]);
        expect(inside.y, `${k}`).toBeCloseTo(floorY(), 2);
      } else expect(inside.y > floorY() - 0.02 || inside.y < 0.02, `${k}`).toBe(true);
    }
    expect(plateOf(s, DOWN * 0.15).floors).toEqual([]);
    expect(plateOf(s, DOWN * 0.9).floors.length).toBeGreaterThan(0);
    expect(WALKED).toBeCloseTo((35 * Math.PI) / 180, 9);
  });

  it('stops a camera short of its walls, its door shut and its hull, and lets it out of its open back', () => {
    expect(clearFor(s, solidNow(s, open).moving, [0, 1.6, -1.5], [1, 0, 0], 8)).toBeLessThan(1.075 - 0.2);
    expect(clearFor(s, solidNow(s, { turn: DOWN, door: 0 }).moving, [0, 1.6, BULKHEAD + 1.2], [0, 0, -1], 8)).toBeLessThan(1.5);
    expect(clearFor(s, solidNow(s, open).moving, [6, 1.2, 0], [-1, 0, 0], 8)).toBeLessThan(6 - JUMPER.wide / 2);
    expect(clearFor(s, solidNow(s, open).moving, [0, 1.8, -1.5], [0, 0, -1], 8)).toBe(8);
  });

  it('turns into Play in 3D’s space as it is parked, square to the chart', () => {
    const turned = { at: [16, 2, 16] as const, yaw: Math.PI };
    // (Forward of its nose: inside it, what hangs under a man's height is a wall to the floor, jumperHere.ts lowOf.)
    const b = blockOf({ x0: 0.1, x1: 0.3, z0: 5, z1: 6, low: 0.5, top: 1.5 }, turned, shift);
    expect([b.x0, b.x1, b.z0, b.z1].map((v) => Number(v.toFixed(9)))).toEqual([15.7, 15.9, 4010, 4011]);
    expect([b.low, b.top0, b.top1].map((v) => Number(v!.toFixed(9)))).toEqual([2 + STANDS + 0.5, 2 + STANDS + 1.5, 2 + STANDS + 1.5].map((v) => Number(v.toFixed(9))));
    // (A slope along it: its ends the other way round.)
    const f = floorOf({ x0: -0.5, x1: 0.5, z0: -4, z1: -2, top0: 0, top1: 0.2 }, turned, shift);
    expect([f.z0, f.z1]).toEqual([4018, 4020]);
    expect([f.top0, f.top1].map((v) => Number(v.toFixed(9)))).toEqual([2 + STANDS + 0.2, 2 + STANDS].map((v) => Number(v.toFixed(9))));
    // (Turned otherwise, as it lands from flight: its outline on the chart, its corners where its own frame has them.)
    const aslant = blockOf({ x0: 0, x1: 1, z0: 0, z1: 2, low: 0, top: 1 }, { at: [0, 0, 0], yaw: 0.3 }, shift);
    expect(aslant.poly).toHaveLength(8);
    const [cx, , cz] = outOfShip({ at: [0, 0, 0], yaw: 0.3 }, [1, 0, 2]);
    expect(aslant.poly![4]).toBeCloseTo(cx + shift.x, 9);
    expect(aslant.poly![5]).toBeCloseTo(cz + shift.z, 9);
    expect(aslant.top0).toBeCloseTo(STANDS + 1, 9);
  });

  it('is made apart from the page, and Play in 3D stands him on its floors, its land made anew under them leaving him there, its camera kept out of its walls', () => {
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('if (parked) void solidSoon().then(');
    expect(page).toContain('if (!free && m.grounded && !onSolid) {');
    expect(page).toContain('ground.solids = shipMet ? floorsNear(shipMet.floors, shipFrame!, shift, him_, 2) : [];');
    expect(page).toContain('...(shipMet ? blocksNear(shipMet.boxes, parked!, shift, him_, 2) : [])');
    expect(page).toContain('floorRound(x - shift.x, z - shift.z) + OVER_GROUND');
    expect(page.match(/, shipStops\)/g)?.length).toBe(2);
    const here = readFileSync(new URL('../src/tuner/camera/jumperHere.ts', import.meta.url), 'utf8');
    expect(here).toContain("new Worker(new URL('../ships/solidWorker.ts', import.meta.url), { type: 'module' })");
  });
});
