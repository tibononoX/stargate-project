// The puddle jumper's seats (src/tuner/camera/seated.ts; docs/jumper-plan/09-flight.md, phase 4; the owner, 2026-12-14: "make you go through its
// interior to sit on the left pilot seat", then "make each seats (including the aft benches too) seatable", "Move the two cockpit back seats a bit further
// back for leg room, and minimize the seats width collision so the player can pass in the middle"): its four cockpit seats and three places on each aft
// bench, each looked at from the aisle by it and sat in by its key; seated as a person sits, his eyes where a seated man's are, each of the game's two
// characters; set down into it from how he stood; up again where nothing is within his reach; the seats behind further back, the knees of one sat
// there clear of the seat before; the seats one slim box each, the way between them walked; in Play in 3D, through his eyes.
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import { pointOf, walkerAt } from '../src/lib/character/anim/body.ts';
import { inWay, surfaceAt, type Ground } from '../src/lib/character/ground.ts';
import { moved, standing } from '../src/lib/character/moves.ts';
import { BONE, sided } from '../src/lib/character/rig/skeleton.ts';
import { EYES } from '../src/tuner/camera/bob.ts';
import { DOWN, STANDS, blocksNear, doesTo, floorsNear, lookedAt } from '../src/tuner/camera/jumperHere.ts';
import { PILOT, PLACES, SIT, seatOf, seated } from '../src/tuner/camera/seated.ts';
import { BULKHEAD, FLOOR } from '../src/tuner/ships/cabin.ts';
import { SEATS } from '../src/tuner/ships/cockpit.ts';
import { makeJumper } from '../src/tuner/ships/jumper.ts';
import { SLIM, seatBoxes, solidNow, solidOf, type ShipSolid } from '../src/tuner/ships/solid.ts';
import { people } from './people.ts';

let s: ShipSolid;
beforeAll(() => void (s = solidOf(makeJumper(), STANDS, DOWN)), 60_000);
const parked = { at: [0, 0, 0] as const, yaw: 0 };
const shift = { x: 0, z: 4000 };
const floorY = STANDS + FLOOR;
const ground = (earth = floorY): Ground => ({ eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 }, footing: 'buried', raised: 0, view: { width: 2e6, height: 1e3 }, free: false, solids: [], blocks: [], cover: null, earth: () => earth, back: () => 1, line: 0, drawn: () => -4, round: false });
/** Him seated in a place, from standing where he stands up from it. */
function sat(k: number, who: 'man' | 'woman' = 'man', t = 1) {
  const model = people[who];
  const [x, , z] = PLACES[k]!.up;
  const m = standing({ x, y: floorY, z }, 0);
  const w0 = walkerAt(m, ground(), model, who);
  return { w0, w: seated(w0, { at: { x, y: floorY, z, facing: 0 }, hold: w0.hold, feet: w0.feet }, seatOf(PLACES[k]!, parked, STANDS, model.size, { x: 0, z: 0 }), t) };
}

describe('the jumper’s seats', () => {
  it('are its four cockpit seats, the pilot’s the front one on his left facing the nose, and three places on each aft bench, facing across', () => {
    expect(PLACES.length).toBe(SEATS.length + 6);
    expect(PLACES[PILOT]!.hips[0]).toBeGreaterThan(0);
    expect(PLACES[PILOT]!.hips[2]).toBeGreaterThan(BULKHEAD + Math.max(...SEATS.map((q) => q.d)));
    const benches = PLACES.filter((p) => p.name === 'Sit on the bench');
    expect(benches.length).toBe(6);
    for (const p of benches) expect(p.way[0]).toBe(-Math.sign(p.hips[0]));
    expect(SIT).toBeGreaterThan(0.2);
    expect(SIT).toBeLessThan(1.2);
  });

  it('are sat in as a person sits, each of the game’s characters, his knees clear of what is before him', () => {
    for (const who of ['man', 'woman'] as const)
      PLACES.forEach((p, k) => {
        const { w } = sat(k, who);
        const hips = w.pose.at[0]!;
        expect(hips[1] - floorY, `${who} ${k}`).toBeGreaterThan(0.5);
        expect(hips[1] - floorY, `${who} ${k}`).toBeLessThan(0.72);
        for (const side of [0, 1] as const) {
          const knee = w.pose.at[sided('LowerLeg', side)]!;
          // (Ahead of his hips the way he faces; no higher than a desk's underside; his ankles on the floor.)
          expect((knee[0] - hips[0]) * p.way[0] + (knee[2] - hips[2]) * p.way[1], `${who} ${k}`).toBeGreaterThan(0.3);
          expect(knee[1] - floorY + 0.06, `${who} ${k}`).toBeLessThan(0.64);
          expect(Math.abs(w.pose.at[sided('Foot', side)]![1] - floorY - 0.095 * people[who].size), `${who} ${k}`).toBeLessThan(0.02);
        }
        const eyes = pointOf(w, BONE.head, EYES);
        expect(eyes[1] - floorY, `${who} ${k}`).toBeGreaterThan(1.15);
        expect(eyes[1] - floorY, `${who} ${k}`).toBeLessThan(1.45);
      });
    // (Sat behind, his knees short of the back of the seat before him: that seat's slim box.)
    for (const k of [1, 3]) {
      const knee = sat(k).w.pose.at[sided('LowerLeg', 0)]!;
      const before = seatBoxes()[k - 1]!;
      expect(knee[2] + 0.06).toBeLessThan(before.z0 + SLIM.behind - 0.05);
    }
  });

  it('is gone into from how he stood: as he was at first, its pose at the end', () => {
    const { w0, w: end } = sat(PILOT);
    const half = sat(PILOT, 'man', 0.5).w.pose.at[0]!;
    expect(sat(PILOT, 'man', 0).w.pose.at[0]![2]).toBeCloseTo(w0.pose.at[0]![2], 1);
    expect(half[2]).toBeGreaterThan(w0.pose.at[0]![2]);
    expect(half[2]).toBeLessThan(end.pose.at[0]![2]);
    expect(sat(PILOT, 'man', 3).w.pose.at[0]![2]).toBeCloseTo(end.pose.at[0]![2], 9);
  });

  it('each is looked at from the aisle and sat in by its key; up again he stands where nothing of it is within his reach', () => {
    const now = solidNow(s, { turn: DOWN, door: 1 });
    PLACES.forEach((p, k) => {
      const [x, , z] = p.up;
      // (The cockpit's front seats from by the console, over those behind; the rest from where one stands up.)
      const eye = p.way[1] > 0 ? { x: 0, y: floorY + 1.6, z: BULKHEAD + 1.46 } : { x, y: floorY + 1.6, z };
      const to = [(p.box.lo[0] + p.box.hi[0]) / 2 - eye.x, floorY + (p.way[1] > 0 ? 0.95 : 0.55) - eye.y, (p.box.lo[2] + p.box.hi[2]) / 2 - eye.z];
      const n = Math.hypot(...to);
      expect(lookedAt(s, now, parked, eye, to.map((v) => v / n) as [number, number, number], eye), `${k}`).toBe(k);
      expect(doesTo(k, { ramp: 1, door: 1 })).toBe(p.name);
      const [wx, wz] = [x + shift.x, z + shift.z];
      const near = blocksNear(now.boxes, parked, shift, { x, z }, 0.5).filter((b) => wx > b.x0 - 0.26 && wx < b.x1 + 0.26 && wz > b.z0 - 0.26 && wz < b.z1 + 0.26 && inWay(b, wz, floorY + 0.012, 1.84));
      expect(near, `${k}`).toEqual([]);
    });
    expect(doesTo(PILOT, { ramp: 1, door: 1 })).toBe('Sit in the pilot’s seat');
  });

  it('has its seats behind further back, and lets one walk between them from the door to the console', () => {
    expect(SEATS.filter((q) => q.d < 1.5).map((q) => q.d)).toEqual([1.0, 1.0]);
    const now = solidNow(s, { turn: DOWN, door: 1 });
    const g = ground(0);
    let m = standing({ x: shift.x, y: 0, z: BULKHEAD + 0.72 + shift.z }, 0);
    const near = () => {
      g.solids = floorsNear(now.floors, parked, shift, { x: m.x - shift.x, z: m.z - shift.z }, 2);
      g.blocks = blocksNear(now.boxes, parked, shift, { x: m.x - shift.x, z: m.z - shift.z }, 2);
    };
    near();
    m = { ...m, y: surfaceAt(g, m.x, m.z, 1) };
    for (let t = 0; t < 4; t += 1 / 60) {
      near();
      m = moved(m, { x: 0, z: 1, pace: 'walk', jump: false, crouch: false }, g, 1 / 60);
    }
    expect(m.z - shift.z).toBeGreaterThan(BULKHEAD + 1.4);
    expect(Math.abs(m.x - shift.x)).toBeLessThan(0.05);
  });

  it('in Play in 3D: its key sits him in any of them, its own held stands him up (the owner: "to leave a seat, you have to press hold Y"), seen through his eyes while there, nothing walking him', () => {
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain("height.see('eyes');");
    expect(page).toContain('height.see(sitting.view);');
    expect(page).toContain('w = seated(w, sitting.from, sitting.seat, sitting.t);');
    expect(page).toContain("shipHintNow = sitting ? '' :");
    expect(page).toContain("const leaveRow = sitting && sitting.t >= 1 && shipLanded && leaveKey ? [{ how: 'Hold' as const");
    expect(page).toContain('const leaveNow = leavesSeat && leaveHeld >= LEAVE_HOLD && leaveWas < LEAVE_HOLD;');
    expect(page).toContain('else if (sitting && leaveNow) {');
    expect(page).toContain("seat: seatOf(PLACES[shipAimed]!, levelOf(parked), STANDS, model.size, shift)");
    expect(page).toContain('key: shipAimed !== null || (sitting && !navOn) ? { ...key, pressed: false, down: false } : key');
    expect(page).toContain('const who = eyesNow ? chartOf({ x: eyesNow[0], y: eyesNow[1] - s.eyes, z: eyesNow[2] }) : chartOf(m);');
  });
});
