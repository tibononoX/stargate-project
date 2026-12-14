// The puddle jumper's pilot's seat (src/tuner/camera/seated.ts; docs/jumper-plan/09-flight.md, phase 4; the owner, 2026-12-14: "make you go through its
// interior to sit on the left pilot seat"): the front one on his left facing the nose; looked at from the cockpit, its key sits him in it; seated as a
// person sits, on its cushion against its back, his knees under the desk, his feet on the floor, his eyes where a pilot's are, each of the game's two
// characters; set down into it from how he stood; up again in the one place of the cockpit clear all round of him; in Play in 3D, through his eyes.
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import { pointOf, walkerAt } from '../src/lib/character/anim/body.ts';
import { inWay, type Ground } from '../src/lib/character/ground.ts';
import { standing } from '../src/lib/character/moves.ts';
import { BONE, sided } from '../src/lib/character/rig/skeleton.ts';
import { EYES } from '../src/tuner/camera/bob.ts';
import { DOWN, STANDS, blocksNear, doesTo, lookedAt } from '../src/tuner/camera/jumperHere.ts';
import { PILOT, SEATED, SIT, UP_AT, seatOf, seated } from '../src/tuner/camera/seated.ts';
import { BULKHEAD, FLOOR } from '../src/tuner/ships/cabin.ts';
import { SEATS } from '../src/tuner/ships/cockpit.ts';
import { DASH } from '../src/tuner/ships/dash.ts';
import { makeJumper } from '../src/tuner/ships/jumper.ts';
import { solidNow, solidOf, type ShipSolid } from '../src/tuner/ships/solid.ts';
import { people } from './people.ts';

let s: ShipSolid;
beforeAll(() => void (s = solidOf(makeJumper(), STANDS, DOWN)), 60_000);
const parked = { at: [0, 0, 0] as const, yaw: 0 };
const floorY = STANDS + FLOOR;
const ground = (): Ground => ({ eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 }, footing: 'buried', raised: 0, view: { width: 2e6, height: 1e3 }, free: false, solids: [], blocks: [], cover: null, earth: () => floorY, back: () => 1, line: 0, drawn: () => -4, round: false });

describe('the jumper’s pilot’s seat', () => {
  it('is the front seat on his left facing the nose (its port side)', () => {
    expect(PILOT.x).toBeGreaterThan(0);
    expect(PILOT.z).toBeCloseTo(BULKHEAD + Math.max(...SEATS.map((q) => q.d)), 9);
    expect(SIT).toBeGreaterThan(0.2);
    expect(SIT).toBeLessThan(1.2);
  });

  it('is sat in as a person sits, each of the game’s characters', () => {
    for (const who of ['man', 'woman'] as const) {
      const model = people[who];
      const m = standing({ x: UP_AT[0], y: floorY, z: UP_AT[2] }, 0);
      const w0 = walkerAt(m, ground(), model, who);
      const w = seated(w0, { at: { x: m.x, y: m.y, z: m.z, facing: 0 }, hold: w0.hold, feet: w0.feet }, seatOf(parked, STANDS, model.size, { x: 0, z: 0 }), 1);
      const at = (b: number) => w.pose.at[b]!;
      // (His hips over its cushion, against its back; his knees ahead, under the desk's edge before him; his ankles on the floor; his eyes a pilot's.)
      expect(at(0)[1] - floorY, who).toBeGreaterThan(0.55);
      expect(at(0)[1] - floorY, who).toBeLessThan(0.7);
      expect(at(0)[2] - PILOT.z, who).toBeGreaterThan(0.05);
      expect(Math.abs(at(0)[0] - PILOT.x), who).toBeLessThan(0.01);
      for (const side of [0, 1] as const) {
        const knee = at(sided('LowerLeg', side));
        expect(knee[2], who).toBeGreaterThan(at(0)[2] + 0.3);
        expect(knee[1] - floorY + 0.06, who).toBeLessThan(0.64);
        expect(knee[2], who).toBeLessThan(BULKHEAD + DASH.front);
        expect(Math.abs(at(sided('Foot', side))[1] - floorY - 0.095 * model.size), who).toBeLessThan(0.02);
      }
      const eyes = pointOf(w, BONE.head, EYES);
      expect(eyes[1] - floorY, who).toBeGreaterThan(1.15);
      expect(eyes[1] - floorY, who).toBeLessThan(1.45);
      expect(w.skin.length, who).toBeGreaterThan(0);
    }
    expect(SEATED.hips[0]).toBeLessThan(0);
  });

  it('is gone into from how he stood: as he was at first, its pose at the end', () => {
    const model = people.man;
    const m = standing({ x: UP_AT[0], y: floorY, z: UP_AT[2] }, 0);
    const w0 = walkerAt(m, ground(), model, 'man');
    const from = { at: { x: m.x, y: m.y, z: m.z, facing: 0 }, hold: w0.hold, feet: w0.feet };
    const seat = seatOf(parked, STANDS, model.size, { x: 0, z: 0 });
    expect(seated(w0, from, seat, 0).pose.at[0]![2]).toBeCloseTo(w0.pose.at[0]![2], 1);
    const half = seated(w0, from, seat, 0.5).pose.at[0]!;
    const end = seated(w0, from, seat, 1).pose.at[0]!;
    expect(half[2]).toBeGreaterThan(w0.pose.at[0]![2]);
    expect(half[2]).toBeLessThan(end[2]);
    expect(seated(w0, from, seat, 3).pose.at[0]![2]).toBeCloseTo(end[2], 9);
  });

  it('is looked at from the cockpit and sat in by its key; up again he stands where nothing of it is within his reach', () => {
    const now = solidNow(s, { turn: DOWN, door: 1 });
    const eye = { x: UP_AT[0], y: floorY + 1.6, z: UP_AT[2] };
    const to = [PILOT.x - eye.x, floorY + 0.6 - eye.y, PILOT.z + 0.2 - eye.z];
    const n = Math.hypot(...to);
    expect(lookedAt(s, now, parked, eye, to.map((v) => v / n) as [number, number, number], eye)).toBe('seat');
    expect(doesTo('seat', { ramp: 1, door: 1 })).toBe('Sit in the pilot’s seat');
    const shift = { x: 0, z: 4000 };
    const [x, z] = [UP_AT[0] + shift.x, UP_AT[2] + shift.z];
    const near = blocksNear(now.boxes, parked, shift, { x: UP_AT[0], z: UP_AT[2] }, 0.5).filter((b) => x > b.x0 - 0.26 && x < b.x1 + 0.26 && z > b.z0 - 0.26 && z < b.z1 + 0.26 && inWay(b, z, floorY + 0.012, 1.84));
    expect(near).toEqual([]);
  });

  it('in Play in 3D: its key sits him in it and stands him up, seen through his eyes while there, nothing walking him', () => {
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain("height.see('eyes');");
    expect(page).toContain('height.see(sitting.view);');
    expect(page).toContain('w = seated(w, sitting.from, sitting.seat, sitting.t);');
    expect(page).toContain("const hint = sitting ? 'Stand up' :");
    expect(page).toContain('key: shipAimed || sitting ? { ...key, pressed: false, down: false } : key');
    expect(page).toContain('const who = eyesNow ? chartOf({ x: eyesNow[0], y: eyesNow[1] - s.eyes, z: eyesNow[2] }) : chartOf(m);');
  });
});
