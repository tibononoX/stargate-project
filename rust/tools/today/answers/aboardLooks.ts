// The puddle jumper's parts looked at and used, its lamps' rules, over grids of cases (web/src/tuner/camera/jumperHere.ts), for `rust/sim/tests/aboard.rs`;
// the cases are made the same way there. `aboard/looks.f64`: for each frame (parked, turned), each state of its ramp and door, each eye, each part's
// middle: what `lookedAt` gives (-1 none, -2 the ramp, -3 the door, else a place); then `through` from each eye at each part, in its frame.
// `aboard/grid.f64`: over its plan, whether one is in its ramp's or its door's way, `floorAt`, `aboardAt` at four heights. `aboardSaid.jsonl`: `doesTo`.
// `aboard/lamps.f64`: `lampsAsked` over a grid, `lampsKept` and `lampsOn` over a run, `lampsSoon`, `lampsShown`, `lampsDim`, `panelsDim`, `flownOn`,
// `dimFlown`, the dimmers, `cabinFor`. `aboard/carried.f64`: places and ways carried along as it moves.
import { PLACES } from '../../../../web/src/tuner/camera/seated.ts';
import { RAMP } from '../../../../web/src/tuner/ships/ramp.ts';
import { BULKHEAD, FLOOR } from '../../../../web/src/tuner/ships/cabin.ts';
import { solidNow, type ShipSolid } from '../../../../web/src/tuner/ships/solid.ts';
import { intoShip, outOfShip, type Parked } from '../../../../web/src/tuner/ships/glShip.ts';
import * as J from '../../../../web/src/tuner/camera/jumperHere.ts';
import type { Out } from './out.ts';
import { partOf } from './aboard.ts';

type V3 = [number, number, number];
/** A place of its frame on the chart, as the walker's feet and eyes are (its frame `STANDS` over its foot). */
const onChart = (P: Parked, q: V3): V3 => {
  const [x, y, z] = outOfShip(P, q);
  return [x, y + J.STANDS, z];
};
const bitsOf = (l: J.Lamps) => (l.aft ? 1 : 0) + (l.cockpit ? 2 : 0) + (l.sides ? 4 : 0) + (l.dash ? 8 : 0);

export function looks(out: Out, solid: ShipSolid, parked: Parked, turned: Parked): void {
  const parts = J.usedBy(solid);
  const eyes: V3[] = [...PLACES.map((p): V3 => [p.up[0], p.up[1] + 1.6, p.up[2]]), [0, FLOOR + 1.6, RAMP.hinge[1] - 1.5], [0, FLOOR + 1.6, BULKHEAD - 1.2], [0, FLOOR + 1.6, BULKHEAD + 0.8], [0.5, FLOOR + 1.6, RAMP.hinge[1] - 3]];
  const rows: number[] = [];
  for (const P of [parked, turned])
    for (const [turn, door] of [[J.DOWN, 1], [0, 0], [0.6, 0.4]] as const) {
      const now = solidNow(solid, { turn, door });
      for (const eye of eyes)
        for (const { box } of parts) {
          const mid: V3 = [(box.lo[0] + box.hi[0]) / 2, (box.lo[1] + box.hi[1]) / 2, (box.lo[2] + box.hi[2]) / 2];
          const [e, t] = [onChart(P, eye), onChart(P, mid)];
          const d: V3 = [t[0] - e[0], t[1] - e[1], t[2] - e[2]];
          const l = Math.hypot(...d);
          const head = { x: e[0], y: e[1], z: e[2] };
          rows.push(partOf(J.lookedAt(solid, now, P, head, [d[0] / l, d[1] / l, d[2] / l], head)));
        }
    }
  for (const eye of eyes)
    for (const { box } of parts) {
      const d: V3 = [(box.lo[0] + box.hi[0]) / 2 - eye[0], (box.lo[1] + box.hi[1]) / 2 - eye[1], (box.lo[2] + box.hi[2]) / 2 - eye[2]];
      const l = Math.hypot(...d);
      const hit = J.through(eye, [d[0] / l, d[1] / l, d[2] / l], box);
      rows.push(...(hit ?? [NaN, NaN]));
    }
  out.raw('aboard/looks', Float64Array.from(rows));
  const grid: number[] = [];
  const floors = solidNow(solid, { turn: J.DOWN, door: 1 }).floors;
  for (const P of [parked, turned])
    for (let i = 0; i <= 30; i++)
      for (let j = 0; j <= 55; j++) {
        const [x, , z] = outOfShip(P, [-1.5 + i * 0.1, 0, -7 + j * 0.2]);
        grid.push(J.inItsWay('ramp', solid, P, { x, z }) ? 1 : 0, J.inItsWay('door', solid, P, { x, z }) ? 1 : 0, J.floorAt(floors, P, x, z));
        for (const up of [-0.7, 0, 1.1, 1.3]) grid.push(J.aboardAt(floors, P, { x, y: P.at[1] + J.STANDS + FLOOR + up, z }) ? 1 : 0);
      }
  out.raw('aboard/grid', Float64Array.from(grid));
  const said = out.lines('aboardSaid');
  for (const part of ['ramp', 'door', ...PLACES.keys()] as J.ShipPart[]) said([0, 0, 1, 0, 0, 1, 0.5, 0].reduce<string[]>((s, _, k, a) => (k % 2 ? s : [...s, J.doesTo(part, { ramp: a[k]!, door: a[k + 1]! })]), []));
  const carried: number[] = [];
  const to: Parked = { at: [parked.at[0] + 1.3, parked.at[1] + 0.2, parked.at[2] - 0.7], yaw: Math.PI + 0.3 };
  for (let k = 0; k < 40; k++) {
    const q: V3 = [parked.at[0] - 2 + k * 0.1, parked.at[1] + 0.3 * (k % 5), parked.at[2] - 4 + k * 0.2];
    carried.push(...J.carriedAboard(q, parked, to), ...J.turnedAboard([Math.sin(k * 0.3), 0.1 * (k % 3), Math.cos(k * 0.3)], parked, to));
  }
  out.raw('aboard/carried', Float64Array.from(carried));
}

/** The asks of a run: so many steps, lit as they come. */
export const askedAt = (k: number): J.Lamps => (k % 37 < 15 ? { aft: true, cockpit: k % 5 < 3, sides: k % 3 === 0, dash: false } : J.LAMPS_OUT);
export function lampsCases(out: Out, parked: Parked): void {
  const rows: number[] = [];
  const was = [J.LAMPS_OUT, { ...J.LAMPS_OUT, aft: true }, { ...J.LAMPS_OUT, aft: true, cockpit: true }, J.LAMPS_ALL];
  for (const x of [-1.3, -1.19, -1.1, 0, 0.5, 1.21])
    for (const y of [FLOOR - 0.2, FLOOR, FLOOR + 0.99, FLOOR + 1.01])
      for (let i = 0; i <= 60; i++) {
        const [fx, fy, fz] = onChart(parked, [x, y, RAMP.hinge[1] - 1.2 + i * 0.1]);
        for (const w of was) for (const seated of [false, true]) rows.push(bitsOf(J.lampsAsked(w, parked, { x: fx, y: fy, z: fz }, seated)));
      }
  let kept: J.LampsKept = { lamps: J.LAMPS_OUT, away: 0 };
  let way = J.LAMPS_DARK;
  let flown = 0;
  for (let k = 0; k < 300; k++) {
    const dt = 0.05 + (k % 4) * 0.1;
    kept = J.lampsKept(kept, askedAt(k), dt);
    way = J.lampsOn(way, askedAt(k), dt);
    flown = J.flownOn(flown, k % 23 < 9, dt);
    const [soon, shown, look] = [J.lampsSoon(askedAt(k)), J.lampsShown(way), J.lampsLook(way)];
    rows.push(bitsOf(kept.lamps), kept.away, way.aft, way.cockpit, way.sides, way.dash, flown, soon.aft, soon.cockpit, soon.sides, soon.dash);
    rows.push(shown.aft, shown.cockpit, shown.sides, shown.dash, look.power.cockpit, look.power.aft, look.panels!.sides, look.panels!.dash);
  }
  for (const o of [-1, 0, 0.1, 1, 10, 100, 333, 999, 1000, 5000]) rows.push(J.lampsDim(o), J.lampsDim(o, true), J.panelsDim(o));
  for (const p of [0.1, 1]) for (const f of [0, 0.3]) for (const w of [0, 0.25, 0.5, 1]) rows.push(J.dimFlown(p, f, w));
  for (const set of [undefined, -0.2, 0, 0.35, 1, 1.4]) rows.push(J.dimmerShare(set, 0), J.dimmerShare(set, 0.05), J.hudSeen(set));
  for (const set of [0, 0.33, 0.5, 1]) for (const n of [-3, -1, 0, 1, 2.5, 12]) rows.push(J.dimmerTurned(set, n));
  const fl = FLOOR;
  for (const x of [0, 0.9, 1.05, 1.2])
    for (const y of [fl - 0.4, fl, fl + 1.6, fl + 2.1, fl + 2.4])
      for (const z of [RAMP.hinge[1] - 0.6, RAMP.hinge[1] - 0.2, RAMP.hinge[1] + 0.5, BULKHEAD - 0.5, BULKHEAD + 0.5, 3.9, 4.3]) {
        const [ex, ey, ez] = onChart(parked, [x, y, z]);
        for (const power of [{ cockpit: 0, aft: 0 }, { cockpit: 1, aft: 0.5 }])
          for (const panels of [undefined, 0.7])
            for (const f of [0, 0.5]) {
              const c = J.cabinFor(parked, power, { x: ex, y: ey, z: ez }, panels, f);
              rows.push(c.share, c.lux, c.day);
            }
      }
  out.raw('aboard/lamps', Float64Array.from(rows));
  // (Its frame back: a check that `intoShip` is what the Rust has, its own.)
  if (Math.abs(intoShip(parked, outOfShip(parked, [1, 2, 3]))[0] - 1) > 1e-9) throw new Error('its frame does not go back');
}
