// The puddle jumper as one who walks meets it (web/src/tuner/ships/solid.ts), for `rust/forms/src/jumper/solid.rs` to be held to (`rust/forms/tests/jumper_told.rs`).
// `jumperSolid.jsonl`, one line: what `solidOf` gives of the finest ship as Play in 3D asks it (camera/jumperHere.ts: STANDS, DOWN) but its columns
// (`jumper/solid.at.u32`, `jumper/solid.runs.f32`); `runsAt` over a grid of places and at chance ones; its plate on its way (`plateOf`), what it sweeps, the
// ship as it is now (`solidNow`) at a few turns of its ramp and its door; how far a camera goes back (`clearFor`) from chance places along chance ways.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import type { Jumper } from '../../../../web/src/tuner/ships/jumper.ts';
import { rampDown } from '../../../../web/src/tuner/ships/ramp.ts';
import { JUMPER } from '../../../../web/src/tuner/ships/shape.ts';
import { CELL, GAP, SLIM, SOLID_LEVEL, WALKED, bandOf, clearFor, plateOf, runsAt, seatBoxes, solidNow, solidOf, sweptBy } from '../../../../web/src/tuner/ships/solid.ts';
import type { Out } from './out.ts';

export function jumperSolid(out: Out, ships: readonly Jumper[]): void {
  const random = seededRandom(4411, 2);
  const stands = JUMPER.hang + 0.03;
  const down = rampDown(stands);
  const s = solidOf(ships[SOLID_LEVEL]!, stands, down);
  out.raw('jumper/solid.at', s.cells.at);
  out.raw('jumper/solid.runs', s.cells.runs);
  // (A grid of places over and round its plan, then chance ones: how many runs each has, then the runs.)
  const places: [number, number][] = [];
  for (let z = -6; z <= 6; z += 0.37) for (let x = -3; x <= 3; x += 0.29) places.push([x, z]);
  for (let k = 0; k < 400; k++) places.push([5 * random() - 2.5, 11 * random() - 5.5]);
  const turns = [0, 0.0005, 0.002, 0.2, 0.5, 0.9, 1.3, down - 0.002, down - 0.0005, down, down + 0.1];
  const doors = [0, 0.3, 1];
  // (Of each, what is not the ship's own again: its boxes begin with `fixed`, its floors end with `tops`.)
  const now = turns.flatMap((turn, k) => doors.slice(0, k % 2 ? 1 : 3).map((door) => {
    const n = solidNow(s, { turn, door });
    if (n.boxes.length !== s.fixed.length + n.moving.length || n.boxes.some((b, i) => b !== (i < s.fixed.length ? s.fixed[i] : n.moving[i - s.fixed.length]))) throw new Error('its boxes are not what never moves, then what moves');
    if (s.tops.some((t, i) => n.floors[n.floors.length - s.tops.length + i] !== t)) throw new Error('its floors do not end with its tops');
    return { turn, door, floors: n.floors.slice(0, n.floors.length - s.tops.length), moving: n.moving, ramp: n.parts.ramp, leaves: n.parts.door };
  }));
  // (From in its cabin, its cockpit, behind its ramp and round it.)
  const moving = [solidNow(s, { turn: 0, door: 0 }).moving, solidNow(s, { turn: down, door: 1 }).moving, solidNow(s, { turn: 0.6, door: 0.4 }).moving];
  const clear = Array.from({ length: 240 }, (_, k) => {
    const from = k % 3 === 0 ? [1.6 * random() - 0.8, 0.4 + 1.5 * random(), 7 * random() - 4] : [8 * random() - 4, 3 * random() - 0.3, 14 * random() - 7];
    const [a, b] = [2 * Math.PI * random(), random() - 0.5];
    const way = [Math.cos(a) * Math.cos(b), Math.sin(b), Math.sin(a) * Math.cos(b)];
    const [far, keep] = [k % 4 === 0 ? 1.5 : 6, k % 5 === 0 ? 0.1 : 0.25];
    return { from, way, far, keep, which: k % 3, clear: clearFor(s, moving[k % 3]!, from as [number, number, number], way as [number, number, number], far, keep) };
  });
  out.lines('jumperSolid')({
    stands, down, consts: { CELL, GAP, SLIM, WALKED, band: bandOf(stands)[0] }, seats: seatBoxes(),
    cells: { x0: s.cells.x0, z0: s.cells.z0, nx: s.cells.nx, nz: s.cells.nz },
    fixed: s.fixed, tops: s.tops, leaves: s.leaves, shut: s.shut, floors: s.floors, deck: s.deck, swept: sweptBy(s),
    places, runs: places.map(([x, z]) => [...runsAt(s.cells, x, z)]),
    plates: turns.map((turn) => ({ turn, ...plateOf(s, turn) })), now, clear,
  });
}
