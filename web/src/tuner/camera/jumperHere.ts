// The puddle jumper in Play in 3D (docs/jumper-plan/09-flight.md, the owner's request, 2026-12-14), asked for by `?jumper` (with `?seed=18`, the test world
// the owner chose: its flattest place for it, clear of the gate, the DHD and where the kawoosh comes out). Where it is parked on the gate's chart, its foot on
// the highest ground under it; where one starts, by its ramp; how it is shown (its ramp shut for now); its levels of detail, each made once. Pure.
import { makeJumper, type Jumper } from '../ships/jumper.ts';
import { outOfShip, type Parked, type ShipLook } from '../ships/glShip.ts';
import type { Level } from '../ships/detail.ts';
import { JUMPER } from '../ships/shape.ts';

/** Whether the page asks for it. */
export const JUMPER_ASKED = typeof location !== 'undefined' && new URLSearchParams(location.search).has('jumper');
/** Where it is parked, on the gate's chart (m), and how it is turned: its nose along -z, its ramp towards the gate's front (+z). */
export const PARKING = { x: 16, z: 16, yaw: Math.PI } as const;
/** How high its own frame's foot is over the ground it stands on, its belly just off it (the model viewer's `STANDS`). */
export const STANDS = JUMPER.hang + 0.03;

/** Parked there, its foot on the highest ground under its hull (`ground`: the land's height on the chart). */
export function parkedOn(ground: (x: number, z: number) => number): Parked {
  const at = { x: PARKING.x, y: 0, z: PARKING.z };
  const corner = (x: number, z: number) => outOfShip({ at: [at.x, 0, at.z], yaw: PARKING.yaw }, [x, 0, z]);
  let high = -Infinity;
  for (let i = 0; i <= 4; i++)
    for (let j = 0; j <= 8; j++) {
      const [x, , z] = corner(JUMPER.wide * (i / 4 - 0.5), JUMPER.long * (j / 8 - 0.5));
      high = Math.max(high, ground(x, z));
    }
  return { at: [at.x, high, at.z], yaw: PARKING.yaw };
}

/** Where one starts beside it, on the chart: some 3 m behind its ramp's end, down the middle (its ramp 2.31 m long, ramp.ts `RAMP`), looking at it. */
export function startBy(parked: Parked): { x: number; z: number; facing: number } {
  const [x, , z] = outOfShip(parked, [0, 0, -JUMPER.long / 2 - 2.31 - 3]);
  return { x, z, facing: parked.yaw };
}

/** How it is shown, parked: its lamps lit, its ramp and its door shut, its pods and weapon bays in, its headlight off. */
export const PARKED_LOOK: ShipLook = { lift: STANDS, power: { cockpit: 1, aft: 1 }, drive: 0, turn: 0, pods: 0, door: 0, head: 0, weapons: 0 };

const made: Partial<Record<Level, Jumper>> = {};
/** The ship at a level of detail (detail.ts), made the first time it is asked for. */
export const jumperAt = (level: Level): Jumper => (made[level] ??= makeJumper(undefined, level));
