// Sitting down in the puddle jumper and standing up (web/src/tuner/camera/seated.ts), for `rust/sim/src/seated.rs` to be held to (`rust/sim/tests/seated.rs`).
// The man, parked as `aboard.ts` parks it, level and turned a little; for each place: where it is (`PLACES`), where he is seated (`seatOf`), then him
// standing in the aisle by it, set down into it at so many shares of the way (`seated`), and where he stands up. `seats.jsonl`: the places, their
// names. `seats/seat.f64`: each frame's, each place's `seatOf` (at 4, up 1, each foot 10). `seats/pose.f64`, `seats/skin.f32`: each share of the way's
// pose (28 turns, 28 places) and skin, and `seats/rest.f64` whether he is at rest, then where he stands up (3).
import { walkerAt } from '../../../../web/src/lib/character/anim/body.ts';
import { standing } from '../../../../web/src/lib/character/moves.ts';
import type { Ground3 } from '../../../../web/src/tuner/camera/onFoot.ts';
import { PILOT, PLACES, SIT, seatOf, seated } from '../../../../web/src/tuner/camera/seated.ts';
import { FLOOR } from '../../../../web/src/tuner/ships/cabin.ts';
import { outOfShip, type Parked } from '../../../../web/src/tuner/ships/glShip.ts';
import { STANDS, parkedOn } from '../../../../web/src/tuner/camera/jumperHere.ts';
import type { Out } from './out.ts';
import { modelsOf } from './personDrawn.ts';
import { SHIFT, earthOf } from './aboard.ts';

/** The shares of the way he is set down, each place. */
export const SHARES = [-0.1, 0, 0.2, 0.5, 0.6, 0.9, 1, 1.4];

export async function seats(out: Out, top: string): Promise<void> {
  const [model] = await modelsOf(top);
  const parked = parkedOn(earthOf);
  const turned: Parked = { at: parked.at, yaw: Math.PI + 0.12 };
  out.lines('seats')({ pilot: PILOT, sit: SIT, size: model!.size, places: PLACES });
  const [seat, pose, rest] = [[] as number[], [] as number[], [] as number[]];
  const skin: number[] = [];
  for (const P of [parked, turned])
    for (const [k, place] of PLACES.entries()) {
      const s = seatOf(place, P, STANDS, model!.size, SHIFT);
      seat.push(s.at.x, s.at.y, s.at.z, s.at.facing, s.up);
      for (const f of s.feet) seat.push(f.x, f.y, f.z, f.heading, f.slope, f.bend, ...f.grade, ...f.knee!);
      const [x, , z] = outOfShip(P, place.up);
      const y = P.at[1] + STANDS + FLOOR;
      const ground: Ground3 = {
        eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 }, footing: 'buried', raised: 0, view: { width: 2e6, height: 1e3 }, free: false,
        solids: [], blocks: [], cover: null, earth: () => y, back: () => 1, line: 0, drawn: () => -4, round: false, step: 0.3,
      };
      const m = standing({ x: x + SHIFT.x, y, z: z + SHIFT.z }, 0.7 * k);
      const w = walkerAt(m, ground, model!, model!.name);
      const from = { at: { x: m.x, y: m.y, z: m.z, facing: m.facing }, hold: w.hold, feet: w.feet };
      for (const t of SHARES) {
        const sat = seated(w, from, s, t);
        pose.push(...sat.pose.turns.flat(), ...sat.pose.at.flat());
        skin.push(...sat.skin);
        rest.push(sat.atRest ? 1 : 0);
      }
      rest.push(x, y, z);
    }
  out.raw('seats/seat', Float64Array.from(seat));
  out.raw('seats/pose', Float64Array.from(pose));
  out.raw('seats/skin', Float32Array.from(skin));
  out.raw('seats/rest', Float64Array.from(rest));
}
