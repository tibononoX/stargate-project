// The puddle jumper in Play in 3D (docs/jumper-plan/09-flight.md, the owner's request, 2026-12-14), asked for by `?jumper` (with `?seed=18`, the test world
// the owner chose: its flattest place for it, clear of the gate, the DHD and where the kawoosh comes out). Where it is parked on the gate's chart, its foot on
// the highest ground under it; where one starts, by its ramp; how it is shown (its ramp down, its door open, phase 2); its levels of detail, each made once;
// what of it one walks on and bumps into (ships/solid.ts, worked out in a worker), turned into the walker's space (lib/character/ground.ts `Solid`). Pure
// but for `solidSoon`, which starts the worker.
import type { Solid } from '../../lib/character/ground.ts';
import { makeJumper, type Jumper } from '../ships/jumper.ts';
import { intoShip, outOfShip, type Parked, type ShipLook } from '../ships/glShip.ts';
import type { Level } from '../ships/detail.ts';
import { rampDown } from '../ships/ramp.ts';
import { JUMPER } from '../ships/shape.ts';
import { clearFor, type Box, type Floor, type ShipSolid } from '../ships/solid.ts';
import type { FromSolid, ToSolid } from '../ships/solidWorker.ts';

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

/** How far its ramp turns down to rest on level ground, parked (ramp.ts). */
export const DOWN = rampDown(STANDS);
/** How it is shown, parked: its lamps lit, its ramp down and its door open (to walk in: phase 3 opens and shuts them), its pods and weapon bays in, its headlight off. */
export const PARKED_LOOK: ShipLook = { lift: STANDS, power: { cockpit: 1, aft: 1 }, drive: 0, turn: DOWN, pods: 0, door: 1, head: 0, weapons: 0 };

const made: Partial<Record<Level, Jumper>> = {};
/** The ship at a level of detail (detail.ts), made the first time it is asked for. */
export const jumperAt = (level: Level): Jumper => (made[level] ??= makeJumper(undefined, level));

/** What of it one walks on and bumps into, worked out apart from the page (ships/solidWorker.ts), once. */
let solidMade: Promise<ShipSolid> | null = null;
export function solidSoon(): Promise<ShipSolid> {
  if (!solidMade)
    solidMade = new Promise((done) => {
      const worker = new Worker(new URL('../ships/solidWorker.ts', import.meta.url), { type: 'module' });
      worker.onmessage = (e: MessageEvent<FromSolid>) => {
        done(e.data.solid);
        worker.terminate();
      };
      worker.postMessage({ stands: STANDS, down: DOWN } satisfies ToSolid);
    });
  return solidMade;
}

/** Its own frame's along-and-across as the chart's: parked square to it, nose along +z (1) or -z (-1). */
const squareOf = (parked: Parked): 1 | -1 => {
  const c = Math.cos(parked.yaw);
  if (Math.abs(Math.abs(c) - 1) > 1e-6) throw new Error('The jumper is parked square to the chart only (its yaw 0 or π)');
  return c > 0 ? 1 : -1;
};
/** How high a height of its own frame is on the chart. */
const heightOf = (parked: Parked, y: number) => parked.at[1] + STANDS + y;
/** A box of its own frame where one walks (the chart moved by `shift` for him: CameraTrial.tsx), its underside and its top on the chart's heights. */
export function blockOf(b: Box, parked: Parked, shift: { x: number; z: number }): Solid {
  const k = squareOf(parked);
  const [xa, xb] = [parked.at[0] + k * b.x0, parked.at[0] + k * b.x1];
  const [za, zb] = [parked.at[2] + k * b.z0, parked.at[2] + k * b.z1];
  const top = heightOf(parked, b.top);
  return { x0: Math.min(xa, xb) + shift.x, x1: Math.max(xa, xb) + shift.x, z0: Math.min(za, zb) + shift.z, z1: Math.max(za, zb) + shift.z, top0: top, top1: top, low: heightOf(parked, b.low) };
}
/** What is stood on, the same: a slope along it still along the chart's z, its ends the other way round if it is turned. */
export function floorOf(f: Floor, parked: Parked, shift: { x: number; z: number }): Solid {
  const k = squareOf(parked);
  const [xa, xb] = [parked.at[0] + k * f.x0, parked.at[0] + k * f.x1];
  const [za, zb] = [parked.at[2] + k * f.z0, parked.at[2] + k * f.z1];
  const [ta, tb] = [heightOf(parked, f.top0), heightOf(parked, f.top1)];
  return { x0: Math.min(xa, xb) + shift.x, x1: Math.max(xa, xb) + shift.x, z0: Math.min(za, zb) + shift.z, z1: Math.max(za, zb) + shift.z, top0: k > 0 ? ta : tb, top1: k > 0 ? tb : ta };
}
/** Its boxes that reach within so far (m) of a place on the chart, as the walker's. */
export function blocksNear(boxes: readonly Box[], parked: Parked, shift: { x: number; z: number }, at: { x: number; z: number }, reach: number): Solid[] {
  const [x, , z] = intoShip(parked, [at.x, 0, at.z]);
  const out: Solid[] = [];
  for (const b of boxes) if (b.x1 > x - reach && b.x0 < x + reach && b.z1 > z - reach && b.z0 < z + reach) out.push(blockOf(b, parked, shift));
  return out;
}
/**
 * How far a camera can go back from a place on the chart along a way (a unit long) before it meets the ship (its moving parts as they are: `moving`), at
 * most `far`: none of it if that way passes nowhere near the ship.
 */
export function shipRoom(solid: ShipSolid, moving: readonly Box[], parked: Parked, from: { x: number; y: number; z: number }, way: readonly [number, number, number], far: number): number {
  const at = intoShip(parked, [from.x, from.y - parked.at[1] - STANDS, from.z]);
  const to = intoShip(parked, way as [number, number, number], true);
  const c = solid.cells;
  const [x1, z1] = [c.x0 + c.nx * 0.04, c.z0 + c.nz * 0.04];
  const end = [at[0] + to[0] * far, at[2] + to[2] * far];
  if (Math.max(at[0], end[0]!) < c.x0 || Math.min(at[0], end[0]!) > x1 || Math.max(at[2], end[1]!) < c.z0 || Math.min(at[2], end[1]!) > z1) return far;
  return clearFor(solid, moving, at, to, far);
}
