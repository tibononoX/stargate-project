// The puddle jumper walked aboard (web/src/tuner/camera/jumperHere.ts, onFoot.ts `moved` with its floors), for `rust/sim/src/aboard.rs` and
// `foot.rs` to be held to (`rust/sim/tests/aboard.rs`). Parked as Play in 3D parks it (`parkedOn` at land.ts `SHIP_SPOT`, on a made-up slope with no
// sine in it), the walker's chart moved by `SHIFT` (CameraTrial.tsx `shift`). `aboard/walk.f64`: a line of `WALKED` numbers a moment (1/60 s): its
// ramp lowered while he stands behind it, then he walks up it to the cockpit and back down, its ramp rising a little under him; then the same with
// the jumper turned a little (its floors his ground, its boxes outlines). Aboard as CameraTrial.tsx has it. Each moment, what he looks at, how far a
// camera goes back, its lamps, its cabin as the eye takes it, whether he is in its ramp's and its door's way. `aboard.jsonl`: where it is parked,
// where one starts, the lows of its boxes; then `aboard/looks.f64`: what is looked at from places in it at each part; `aboard/lamps.f64`: its lamps'
// rules over a grid of cases; `aboard/carried.f64`: places and ways carried along.
import { moved, type Ground3 } from '../../../../web/src/tuner/camera/onFoot.ts';
import { standing, type Input, type Mover } from '../../../../web/src/lib/character/moves.ts';
import type { Solid } from '../../../../web/src/lib/character/ground.ts';
import { BUMP } from '../../../../web/src/tuner/camera/rockSolids.ts';
import { makeJumper } from '../../../../web/src/tuner/ships/jumper.ts';
import { SHAPE, JUMPER } from '../../../../web/src/tuner/ships/shape.ts';
import { solidNow, solidOf, type ShipSolid } from '../../../../web/src/tuner/ships/solid.ts';
import { RAMP } from '../../../../web/src/tuner/ships/ramp.ts';
import { BULKHEAD, FLOOR } from '../../../../web/src/tuner/ships/cabin.ts';
import { outOfShip, type Parked } from '../../../../web/src/tuner/ships/glShip.ts';
import * as J from '../../../../web/src/tuner/camera/jumperHere.ts';
import type { Out } from './out.ts';
import { lampsCases, looks } from './aboardLooks.ts';

export const SHIFT = { x: 0, z: 1000 };
const OVER = 0.008;
export const earthOf = (x: number, z: number) => 0.02 * (x - 11) + 0.015 * (z - 2);
/** Numbers a moment. */
const WALKED = 32;
/** The legs walked, in its own frame (across, along), and how fast. */
const LEGS = (): [number, number, Input['pace']][] => [
  [0, -JUMPER.long / 2 - 1.2, 'walk'], [0, RAMP.hinge[1] + 0.6, 'run'], [0, BULKHEAD + 0.7, 'walk'], [0, BULKHEAD + 1.3, 'walk'],
  [0, BULKHEAD - 0.8, 'run'], [0, RAMP.hinge[1] - 0.6, 'walk'], [0, -JUMPER.long / 2 - 3.5, 'sprint'],
];
const sum = (all: readonly Solid[]) => all.reduce((s, b) => s + b.x0 + 2 * b.x1 + 3 * b.z0 + 4 * b.z1 + 5 * b.top0 + 6 * b.top1 + 7 * (b.low ?? 0) + (b.poly ?? []).reduce((a, v) => a + v, 0), 0);
const bitsOf = (l: J.Lamps) => (l.aft ? 1 : 0) + (l.cockpit ? 2 : 0) + (l.sides ? 4 : 0) + (l.dash ? 8 : 0);
export const partOf = (p: J.ShipPart | null) => (p === null ? -1 : p === 'ramp' ? -2 : p === 'door' ? -3 : p);

export function aboard(out: Out): void {
  const solid: ShipSolid = solidOf(makeJumper(SHAPE, 0), J.STANDS, J.DOWN);
  const parked = J.parkedOn(earthOf);
  const turned: Parked = { at: parked.at, yaw: Math.PI + 0.12 };
  const start = J.startBy(parked);
  const lows = solidNow(solid, { turn: J.DOWN, door: 1 }).boxes.map(J.lowOf);
  out.lines('aboard')({ parked: parked.at, start: [start.x, start.z], down: J.DOWN, lows, square: [J.isSquare(parked), J.isSquare(turned)] });
  const rows: number[] = [];
  let m: Mover = standing({ x: start.x + SHIFT.x, y: earthOf(start.x, start.z) + OVER, z: start.z + SHIFT.z }, Math.PI);
  let aboardNow = false;
  let kept: J.LampsKept = { lamps: J.LAMPS_OUT, away: 0 };
  let way: J.LampsWay = J.LAMPS_DARK;
  const dt = 1 / 60;
  for (const [phase, P] of [parked, turned].entries()) {
    const legs = LEGS();
    let [leg, since, beat] = [0, 0, 0];
    let b5 = -1;
    while (leg < legs.length) {
      const turn = phase === 0 && beat < 240 ? J.DOWN * Math.min(1, beat / 180) : phase === 0 && b5 >= 0 ? J.DOWN - 0.15 * Math.min(1, (beat - b5) / 120) : J.DOWN;
      const now = solidNow(solid, { turn, door: 1 });
      const him = { x: m.x - SHIFT.x, z: m.z - SHIFT.z };
      const walked = now.floors.slice(0, now.floors.length - solid.tops.length);
      const here = { x: him.x, y: m.y, z: him.z };
      if (aboardNow && !J.aboardAt(walked, P, here)) aboardNow = false;
      else if (!aboardNow && J.aboardAt(walked, P, here)) {
        const [x, y, z] = J.carriedAboard([here.x, here.y, here.z], P, P);
        [m, aboardNow] = [{ ...m, x: x + SHIFT.x, y, z: z + SHIFT.z }, true];
      }
      const low = aboardNow ? P.at[1] - 30 : null;
      const round = (x: number, z: number) => J.floorAt(walked, P, x, z);
      const solids = J.floorsNear(now.floors, P, SHIFT, him, 2);
      const blocks = J.blocksNear(now.boxes, P, SHIFT, him, 2);
      const earth = (x: number, z: number) => (low !== null ? Math.max(low, round(x - SHIFT.x, z - SHIFT.z)) + OVER : Math.max(earthOf(x - SHIFT.x, z - SHIFT.z) + OVER, round(x - SHIFT.x, z - SHIFT.z) + OVER));
      const ground: Ground3 = {
        eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 }, footing: 'buried', raised: 0, view: { width: 2e6, height: 1e3 }, free: false,
        solids, blocks, cover: null, earth, back: () => 1, line: 0, drawn: () => -4, round: false, step: BUMP,
      };
      let input: Input = { x: 0, z: 0, pace: 'walk', jump: false, crouch: false };
      if (!(phase === 0 && beat < 240)) {
        const [u, w, pace] = legs[leg]!;
        const [tx, , tz] = outOfShip(P, [u, 0, w]);
        const [dx, dz] = [tx - him.x, tz - him.z];
        const far = Math.hypot(dx, dz);
        if (far < 0.35 || since > 900) {
          [leg, since] = [leg + 1, 0];
          if (leg === 5 && b5 < 0) b5 = beat;
        } else {
          const much = far > 1 ? 1 : 0.6;
          input = { x: (dx / far) * much, z: (dz / far) * much, pace, jump: false, crouch: false };
          since++;
        }
      }
      m = moved(m, input, ground, dt, 1, 'empty');
      // (What he looks at, his eyes 1.6 m over his feet, turned and tipped by a little each moment.)
      const at = { x: m.x - SHIFT.x, y: m.y + 1.6, z: m.z - SHIFT.z };
      const [yaw, pitch] = [m.facing + ((beat % 11) - 5) * 0.12, ((beat % 7) - 3) * 0.08];
      const look: [number, number, number] = [Math.sin(yaw) * Math.cos(pitch), -Math.sin(pitch), Math.cos(yaw) * Math.cos(pitch)];
      const seen = J.lookedAt(solid, now, P, at, look, at);
      const room = J.shipRoom(solid, now.moving, P, at, [-look[0], -look[1], -look[2]], 4);
      kept = J.lampsKept(kept, J.lampsAsked(kept.lamps, P, { x: at.x, y: m.y, z: at.z }, leg === 3), dt);
      way = J.lampsOn(way, kept.lamps, dt);
      const cabin = J.cabinFor(P, J.lampsLook(J.lampsShown(way)).power, at, leg === 3 ? 0.8 : undefined, phase * 0.5);
      const flags = (m.grounded ? 1 : 0) + (m.crouched ? 2 : 0) + (aboardNow ? 4 : 0);
      const ways = [J.inItsWay('ramp', solid, P, at), J.inItsWay('door', solid, P, at)].map((v) => (v ? 1 : 0));
      rows.push(m.x - SHIFT.x, m.y, m.z - SHIFT.z, m.vx, m.vy, m.vz, m.facing, m.landed, m.wind, m.goX, flags, solids.length, blocks.length, sum(solids), sum(blocks));
      rows.push(partOf(seen), room, bitsOf(kept.lamps), kept.away, way.aft, way.cockpit, way.sides, way.dash, cabin.share, cabin.lux, cabin.day, ...ways, turn, phase, beat, leg);
      beat++;
    }
  }
  if (rows.length % WALKED) throw new Error('a moment is not so many numbers');
  out.raw('aboard/walk', Float64Array.from(rows));
  looks(out, solid, parked, turned);
  lampsCases(out, parked);
}
