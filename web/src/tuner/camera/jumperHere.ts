// The puddle jumper in Play in 3D (docs/jumper-plan/09-flight.md, the owner's request, 2026-12-14), parked by every gate to try it (land.ts `SHIP_SPOT`:
// beside it, on its flat ground, clear of it, of the DHD and of where the kawoosh comes out; nothing grows or lies there); `?jumper` starts one by it (the
// owner's test world, `?seed=18`). Where it is parked on the gate's chart, its foot on the highest ground under it; where one starts, by its ramp; how it is shown (its ramp shut till one lowers it, its door open); its levels of detail, each made once;
// what of it one walks on and bumps into (ships/solid.ts, worked out in a worker), turned into the walker's space (lib/character/ground.ts `Solid`). Pure
// but for `solidSoon`, which starts the worker.
import { STEP, TALL, type Solid } from '../../lib/character/ground.ts';
import { LAMP_RISE } from './jumperLampSounds.ts';
import type { Lamp } from './torch.ts';
import { makeJumper, type Jumper } from '../ships/jumper.ts';
import { intoShip, outOfShip, type Parked, type ShipLook } from '../ships/glShip.ts';
import type { Level } from '../ships/detail.ts';
import { JUMPER } from '../ships/shape.ts';
import { clearFor, sweptBy, type Box, type Floor, type ShipSolid, type solidNow } from '../ships/solid.ts';
import { BULKHEAD, FLOOR } from '../ships/cabin.ts';
import { RAMP, rampDown } from '../ships/ramp.ts';
import { SHIP_SPOT } from './land.ts';
import type { FromSolid, ToSolid } from '../ships/solidWorker.ts';
import { PLACES } from './seated.ts';

/** Whether the page asks to start by it (it is parked by every gate: land.ts `SHIP_SPOT`). */
export const JUMPER_ASKED = typeof location !== 'undefined' && new URLSearchParams(location.search).has('jumper');
/** Where it is parked, on the gate's chart (m), and how it is turned: its nose along -z, its ramp towards the gate's front (+z); trees, rocks and grass kept off it there (land.ts `onShip`, turf.ts). */
export const PARKING = SHIP_SPOT;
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

/** Where one starts beside it, on the chart: some 3 m behind its ramp's end, down the middle (its ramp so long, ramp.ts `RAMP`), looking at it. */
export function startBy(parked: Parked): { x: number; z: number; facing: number } {
  const [x, , z] = outOfShip(parked, [0, 0, -JUMPER.long / 2 - RAMP.long - 3]);
  return { x, z, facing: parked.yaw };
}

/** How far its ramp turns down to rest on level ground, parked (ramp.ts). */
export const DOWN = rampDown(STANDS);
/**
 * How it is shown, parked: its lamps out till one comes in (`lampsAsked`), its ramp shut till one lowers it (the owner, 2026-12-14: "Make jumper ramp
 * closed by default") and its door open (phase 3 opens and shuts both), its pods and weapon bays in, its headlight off.
 */
export const PARKED_LOOK: ShipLook = { lift: STANDS, power: { cockpit: 0, aft: 0 }, drive: 0, turn: 0, pods: 0, door: 1, head: 0, weapons: 0 };

/**
 * Its lamps lit as one comes in, stage by stage (the owner, 2026-12-14: "When the player reaches the aft ramp entrace, the aft light turn on, when he
 * reaches the middle door, then the cockpit light up"; "once the two inside lights have been turned on, they only turn off when the player leaves the
 * jumper. Keep their sequence however"; then, with a clip of the show: "going in the aft = roof aft lights turns on / Entering the cockpit = cockpit roof
 * lights turns on / Approching the chairs = side lights turn on / Sitting in pilot/copilot seat = dashboard turns on"): the aft cabin's once his feet are
 * within so much of its way in (m, along it from the ramp's hinge), the cockpit's lamps overhead from the wall that leans, its side lamps (in both rooms:
 * "Side lamps from the aft should be part of the same group as cockpit side lights") from `sides` forward of it, by the seats, its dashboard only while he sits in a pilot's seat (`seated`: "the dashboard light should only be on if someone is in the front seats"), each only with those before it, each then kept; all out once he
 * leaves, his feet so much further back than the ramp's way in (the gap between keeps them from going on and off as he stands there), or out of its
 * cabin's width or more than a step over its floor (not by its side, not on its roof).
 */
export const LAMPS_AT = { on: 0.5, off: 1.0, half: 1.2, over: 1.0, sides: 0.8 } as const;
/** Its lamps, stage by stage: its aft cabin's overhead, its cockpit's overhead, its side lamps (both rooms'), its dashboard. */
export type Lamps = { aft: boolean; cockpit: boolean; sides: boolean; dash: boolean };
export const LAMPS_OUT: Lamps = { aft: false, cockpit: false, sides: false, dash: false };
export const LAMPS_ALL: Lamps = { aft: true, cockpit: true, sides: true, dash: true };
export function lampsAsked(was: Lamps, parked: Parked, feet: { x: number; y: number; z: number }, seated = false): Lamps {
  const [x, y, z] = intoShip(parked, [feet.x, feet.y - STANDS, feet.z]);
  const within = Math.abs(x) < LAMPS_AT.half && y < FLOOR + LAMPS_AT.over;
  const aft = within && z > RAMP.hinge[1] - (was.aft ? LAMPS_AT.off : LAMPS_AT.on);
  const cockpit = aft && (was.cockpit || z > BULKHEAD - LAMPS_AT.on);
  const sides = cockpit && (was.sides || z > BULKHEAD + LAMPS_AT.sides);
  return { aft, cockpit, sides, dash: sides && seated };
}
/**
 * Its lamps kept lit so long after he has left the ship, s (the owner, 2026-12-14: "When you leave the jumper, the lights should turn off after a few
 * seconds"): as long as he is in, those asked for (`lampsAsked`, asked again from those kept, so the cockpit's stays lit); once out, those that were
 * lit, till `LAMPS_AFTER` seconds have gone by; coming back in before then, they stay as they were.
 */
export const LAMPS_AFTER = 3;
export type LampsKept = { lamps: Lamps; away: number };
export function lampsKept(was: LampsKept, asked: Lamps, dt: number): LampsKept {
  if (asked.aft) return { lamps: asked, away: 0 };
  const away = was.away + dt;
  return { lamps: away < LAMPS_AFTER ? was.lamps : LAMPS_OUT, away };
}
/**
 * How much of what the eye sees is its cabin (1 within it, none outside, half way in its doorways), the light of the lamps of the room it is in there
 * (lux: some 300 on the whole lit, `power` as far as they are), and the share of the day's light on level ground that room's openings let in (the aft
 * cabin through its doorway, the cockpit through its windshield too): what the eye is metered by inside (glSky360.ts `room`), so that it adapts indoors.
 */
/**
 * Its lamps' light in it at full, lux; `glow`, its lit panels' own as the eye takes it at full, as much light on its walls (some 4000 cd/m² of a tenth of
 * what it sees); its openings' share of the day.
 */
export const CABIN = { lux: 300, glow: 5000, day: { aft: 0.05, cockpit: 0.15 }, flown: 0.2 } as const;
/**
 * `panels`: how lit the cockpit's panels and strips are apart from its lamps overhead (ShipLook panels). Where they are lit more than those, flown at night,
 * the eye takes their glow, most of what it sees then (the owner: "Cockpit light should be more like ambient lights at night"): kept for them, the rest of
 * the cockpit dark round them. Its lamps overhead, parked at night, not so: the eye by its walls, lit by them (the owner, 2026-12-14, with a clip: "from
 * outside it looks right but as soon as I step it everything becomes overly dark"; metered by the glow of the lamps themselves, the eye had closed some
 * eight times past what its walls needed, them black). Flown (`flown`), in its cockpit, its wide windshield as much of what the eye takes as the cockpit:
 * `CABIN.flown` of it the cockpit's, the rest the night or the day outside (the owner, flying at night: "looking outside from the cockpit shouldn't be
 * so damn dark"; metered by its panels' glow alone, the sky through it had gone black).
 */
/**
 * Its dimmers (ships/controls.ts DIMMERS; the owner: "they need to be scrollable with the mouse to dim the cockpit lights and control HUD
 * brightness manually"), each set from 0 to 1: its cockpit's lamps overhead, its panels and side lamps, down to so much of what they would be; its HUD
 * (`hudSeen`).
 */
export const DIMMED = { lamps: 0, panels: 0.05 } as const;
/** How much of its holographic panels shows (its HUD, its nav and its card), their dimmer set so (none set, all): faded, gone at none, never darker (the
 * owner: "the hud should become more transparent until disappearing at 0% brightness, not become darker", "the kb should control all holographic panels"). */
export const hudSeen = (set: number | undefined) => Math.min(1, Math.max(0, set ?? 1));
/** Their names, as the mouse over them says. */
export const DIMMER_NAMES = ['Cockpit lamps', 'Desk lights', 'Holo displays'] as const;
/** How much of their light a dimmer set so lets (none set, all): its square, as an eye sees light, never under `least`. */
export const dimmerShare = (set: number | undefined, least: number) => least + (1 - least) * Math.min(1, Math.max(0, set ?? 1)) ** 2;
/** A dimmer turned by so many notches of the wheel (up, less than none, brighter): a tenth each. */
export const dimmerTurned = (set: number, notches: number) => Math.round(Math.min(1, Math.max(0, set - notches * 0.1)) * 100) / 100;
export function cabinFor(parked: Parked, power: ShipLook['power'], eye: { x: number; y: number; z: number }, panels = power.cockpit, flown = 0): { share: number; lux: number; day: number } {
  const [x, y, z] = intoShip(parked, [eye.x, eye.y - STANDS, eye.z]);
  const s = (a: number, b: number, v: number) => Math.min(1, Math.max(0, (v - a) / (b - a)));
  const share = s(1.15, 0.95, Math.abs(x)) * s(FLOOR + 2.3, FLOOR + 2.0, y) * s(FLOOR - 0.3, FLOOR + 0.2, y) * s(RAMP.hinge[1] - 0.5, RAMP.hinge[1] + 0.1, z) * s(4.2, 3.8, z);
  const fore = z > BULKHEAD;
  const seen = fore ? 1 + (CABIN.flown - 1) * flown : 1;
  const glow = fore ? panels - power.cockpit : 0;
  return { share: share * seen, lux: CABIN.lux * (fore ? power.cockpit : power.aft) + CABIN.glow * Math.max(0, glow), day: fore ? CABIN.day.cockpit : CABIN.day.aft };
}
/**
 * How long its lamps take to come up, each group, and to die down, s: down near at once (the owner: "near instant", then "bring down the light turn on
 * animation easeinout to 100ms"); up as its sound swells ("make the lamps follow the hum when they turn on, progressively": jumperLampSounds.ts).
 */
export const LAMPS_TIME = { up: LAMP_RISE, down: 0.1 } as const;
/** How far each of its lamps is on its way, 0 out, 1 lit. */
export type LampsWay = { aft: number; cockpit: number; sides: number; dash: number };
export const LAMPS_DARK: LampsWay = { aft: 0, cockpit: 0, sides: 0, dash: 0 };
/** How far its lamps are on their way to what is asked (0 out, 1 lit, evenly in time), `dt` seconds on. */
export function lampsOn(way: LampsWay, asked: Lamps, dt: number): LampsWay {
  const go = (k: keyof Lamps) => (asked[k] ? Math.min(1, way[k] + dt / LAMPS_TIME.up[k]) : Math.max(0, way[k] - dt / LAMPS_TIME.down));
  return { aft: go('aft'), cockpit: go('cockpit'), sides: go('sides'), dash: go('dash') };
}
/** Its lamps as they are asked to be, at the end of their way. */
export const lampsSoon = (asked: Lamps): LampsWay => ({ aft: asked.aft ? 1 : 0, cockpit: asked.cockpit ? 1 : 0, sides: asked.sides ? 1 : 0, dash: asked.dash ? 1 : 0 });
/** Its look's lamps (glShip.ts ShipLook): those overhead as its power, the cockpit's side lamps and dashboard as its panels. */
export const lampsLook = (way: LampsWay): Pick<ShipLook, 'power' | 'panels'> => ({ power: { cockpit: way.cockpit, aft: way.aft }, panels: { sides: way.sides, dash: way.dash } });
/**
 * How far they are dimmed by the light outside, as a car's or a cockpit's are (the owner, 2026-12-14: "the lamps will need to adapt to ambient light, so
 * they don't burn our eyes ... (think photosentitiveness etc)", "Dim at night", then "You need to rework how dim the lights are at night tho, right now
 * it's still too bright"): full by day, from `full` lux on level ground outside (an overcast day's, dusk's beginning), down as its `power` (a twentieth of
 * it at 10 lux, deep dusk; 0.3 % under a full moon), at night no more than `least` of their light (9 lux in the cabin, its walls some 0.7 cd/m²): the
 * cabin dim round its lamps, as the show's at night, a dark-adapted eye stepping in not dazzled; yet over what the eye sees in colour (its rods take over
 * under some 0.3 cd/m², globeGlsl.ts asSeen: at a thousandth its walls were a blue-grey, the owner: "They should light up with their color's warmth tho,
 * not just grey"). The eye takes its walls as they are (cabinFor), so that a tenth of their light more is warmth, hardly brightness.
 */
export const LAMPS_DIM = { full: 1000, power: 0.65, least: 0.03, flying: 0, panels: 0.001 } as const;
/**
 * Flown (`flying`), its cockpit's lamps overhead lower still (the owner, 2026-12-14: "Dashboard lights are too bright during nighttime, dim them even more
 * when in flight at night", "You really need to make the cockpit light much much more dimmer at night tho", "Cockpit light should be more like ambient
 * lights at night than this kind of "dome light"", with a picture of an airliner's cockpit at night): as the light outside under `full`, not its square
 * root, out on a moonless night (0.1 lux of them under a full moon); its panels and its strips then lighting it alone (panelsDim), the eye kept for their
glow (cabinFor).
 */
export const lampsDim = (outside: number, flying = false): number =>
  flying ? Math.min(1, Math.max(LAMPS_DIM.flying, Math.max(0, outside) / LAMPS_DIM.full)) : Math.min(1, Math.max(LAMPS_DIM.least, (Math.max(0, outside) / LAMPS_DIM.full) ** LAMPS_DIM.power));
/**
 * How far its cockpit is as flown (its lamps down, the eye for the outside), 0 to 1: from when one sits down in a pilot's seat, or its power comes on, over so long, s, and back the same. Before,
 * all of it at once as its power came on, the night outside black till then: the owner's video, 2026-12-16 ("turning on the power changes the eye adaptation to see outside").
 */
export const FLOWN_TIME = 1.5;
export const flownOn = (way: number, asked: boolean, dt: number) => (asked ? Math.min(1, way + dt / FLOWN_TIME) : Math.max(0, way - dt / FLOWN_TIME));
/** What its light goes from, parked, to, flown, so far on its way: down ahead of the eye, which opens more slowly. */
export const dimFlown = (parked: number, flown: number, way: number) => flown + (parked - flown) * (1 - way) ** 2;
/**
 * Flown, its cockpit's lit panels and the strips along its walls (ShipLook panels): as its lamps are parked, by that power of the light outside, but at
 * night as low as `LAMPS_DIM.panels` (some 4 cd/m² of a panel, a lux or so of their light on what is next to them): the eye kept for their glow, the
 * rest of the cockpit dark round them, the night outside seen.
 */
export const panelsDim = (outside: number): number => Math.min(1, Math.max(LAMPS_DIM.panels, (Math.max(0, outside) / LAMPS_DIM.full) ** LAMPS_DIM.power));
/**
 * Its headlight's beam (the owner, 2026-12-14: "add a keybind for headlights in flight, Make it T by default"), lighting the world as his flashlight does
 * (torch.ts, from its lens on its nose, ships/jumper.ts HEADLIGHT): an aircraft's landing light, some 150,000 cd in its middle, 3 to 8 degrees, its spill to
 * 30, as far as 600 m; its colour a warm white. Its pool as the eye's meter takes it: torch.ts beamPool.
 */
export const HEADLAMP: Lamp = { candela: 150_000, color: [1, 0.95, 0.86], hot: [8, 3], spill: [30, 12], spillShare: 0.25, reach: 600, soft: 2 };
/** How lit they are, so far on their way: eased in and out. */
export const lampsShown = (way: LampsWay): LampsWay => {
  const ease = (t: number) => t * t * (3 - 2 * t);
  return { aft: ease(way.aft), cockpit: ease(way.cockpit), sides: ease(way.sides), dash: ease(way.dash) };
};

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

/** Whether it stands square to the chart, level, its nose along +z or -z: its boxes are the walker's boxes; else outlines (it landed so, jumperFly.ts). */
export const isSquare = (p: Parked) => Math.abs(Math.abs(Math.cos(p.yaw)) - 1) < 1e-6 && (!p.m || Math.abs(p.m[4]! - 1) < 1e-6);
/** Its own frame's along-and-across as the chart's: parked square to it, nose along +z (1) or -z (-1). */
const squareOf = (parked: Parked): 1 | -1 => {
  const c = Math.cos(parked.yaw);
  if (Math.abs(Math.abs(c) - 1) > 1e-6) throw new Error('The jumper is parked square to the chart only (its yaw 0 or π)');
  return c > 0 ? 1 : -1;
};
/** How high a height of its own frame is on the chart. */
const heightOf = (parked: Parked, y: number) => parked.at[1] + STANDS + y;
/**
 * Aboard (the owner, 2026-12-14: "when entering a ship, it should become the new reference for the player, making the world around him move instead of him
 * moving in the world"): over its floors (its ramp's too), his feet near them, in its frame `frame` (as it is, to come aboard; as it would stand level, to
 * stay: CameraTrial.tsx walks him aboard in that one, jumperFly.ts tiltOf turning what is drawn of him).
 */
export function aboardAt(floors: readonly Floor[], frame: Parked, at: { x: number; y: number; z: number }): boolean {
  const [u, v, w] = intoShip(frame, [at.x, at.y - STANDS, at.z]);
  for (const f of floors) {
    if (u < f.x0 - 0.05 || u > f.x1 + 0.05 || w < f.z0 - 0.05 || w > f.z1 + 0.05) continue;
    const top = f.top0 + ((f.top1 - f.top0) * (Math.min(f.z1, Math.max(f.z0, w)) - f.z0)) / (f.z1 - f.z0 || 1);
    if (v > top - 0.6 && v < top + 1.2) return true;
  }
  return false;
}
/** A place on the chart where its moving has taken it, from its frame then to its frame now: what is aboard goes with it. */
export const carriedAboard = (q: readonly [number, number, number], from: Parked, to: Parked): [number, number, number] => {
  const [x, y, z] = outOfShip(to, intoShip(from, q));
  return [x, y, z];
};
/** A way (a speed, where one faces) turned as its moving has turned it. */
export const turnedAboard = (v: readonly [number, number, number], from: Parked, to: Parked): [number, number, number] => {
  const [x, y, z] = outOfShip({ ...to, at: [0, 0, 0] }, intoShip({ ...from, at: [0, 0, 0] }, v));
  return [x, y, z];
};
/**
 * Inside it, what hangs between a step over its floor and a man's height (the wall between its rooms, its head leaning over the aft cabin's floor; the
 * shells and lamps under its vaults by its walls; its dash's tops) taken as a wall to the floor, not as something to duck under, so that one is stopped
 * where one's head would meet it, never made to crouch (the owner, 2026-12-14: "inside wall makes the player crouch when too close"). Nothing one walks
 * under in it is so low (its way in, its aft cabin, its doorway: 1.87 m and over); within its walls (`half` out from its middle), from `behind` its ramp's hinge to
 * `ahead` forward of the wall between its rooms; outside it, as it is.
 */
export const INSIDE = { half: 1.1, behind: 0.5, ahead: 3.6 } as const;
export const lowOf = (b: Box): number =>
  b.low > FLOOR + STEP && b.low < FLOOR + TALL && b.z0 >= RAMP.hinge[1] - INSIDE.behind && b.z1 <= BULKHEAD + INSIDE.ahead && b.x0 >= -INSIDE.half && b.x1 <= INSIDE.half ? FLOOR : b.low;
/** A box of its own frame where one walks (the chart moved by `shift` for him: CameraTrial.tsx), its underside and its top on the chart's heights. */
export function blockOf(b: Box, parked: Parked, shift: { x: number; z: number }): Solid {
  if (!isSquare(parked)) {
    // (Turned otherwise: its outline on the chart, its top and its underside as high as they are there.)
    const poly = [[b.x0, b.z0], [b.x1, b.z0], [b.x1, b.z1], [b.x0, b.z1]].flatMap(([x, z]) => {
      const [cx, , cz] = outOfShip(parked, [x!, 0, z!]);
      return [cx + shift.x, cz + shift.z];
    });
    const [xs, zs] = [poly.filter((_, i) => i % 2 === 0), poly.filter((_, i) => i % 2 === 1)];
    const top = heightOf(parked, b.top);
    return { x0: Math.min(...xs), x1: Math.max(...xs), z0: Math.min(...zs), z1: Math.max(...zs), top0: top, top1: top, low: heightOf(parked, lowOf(b)), poly };
  }
  const k = squareOf(parked);
  const [xa, xb] = [parked.at[0] + k * b.x0, parked.at[0] + k * b.x1];
  const [za, zb] = [parked.at[2] + k * b.z0, parked.at[2] + k * b.z1];
  const top = heightOf(parked, b.top);
  return { x0: Math.min(xa, xb) + shift.x, x1: Math.max(xa, xb) + shift.x, z0: Math.min(za, zb) + shift.z, z1: Math.max(za, zb) + shift.z, top0: top, top1: top, low: heightOf(parked, lowOf(b)) };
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
/** What of it is stood on that reaches within so far (m) of a place on the chart, as the walker's (none turned otherwise: `floorAt` then). */
export function floorsNear(floors: readonly Floor[], parked: Parked, shift: { x: number; z: number }, at: { x: number; z: number }, reach: number): Solid[] {
  if (!isSquare(parked)) return [];
  const [x, , z] = intoShip(parked, [at.x, 0, at.z]);
  const out: Solid[] = [];
  for (const f of floors) if (f.x1 > x - reach && f.x0 < x + reach && f.z1 > z - reach && f.z0 < z + reach) out.push(floorOf(f, parked, shift));
  return out;
}
/**
 * Turned otherwise than square to the chart: how high what of it is stood on is at a place on the chart (its floors, its ramp down), as the ground the walker
 * stands on there (CameraTrial.tsx `earth`); none (-Infinity) where none of it is.
 */
export function floorAt(floors: readonly Floor[], parked: Parked, x: number, z: number): number {
  if (isSquare(parked)) return -Infinity;
  const [u, , w] = intoShip(parked, [x, 0, z]);
  let top = -Infinity;
  for (const f of floors) if (u >= f.x0 && u <= f.x1 && w >= f.z0 && w <= f.z1) top = Math.max(top, heightOf(parked, f.top0 + ((f.top1 - f.top0) * (w - f.z0)) / (f.z1 - f.z0 || 1)));
  return top;
}
/**
 * How far a camera can go back from a place on the chart along a way (a unit long) before it meets the ship (its moving parts as they are: `moving`), at
 * most `far`: none of it if that way passes nowhere near the ship.
 */
export function shipRoom(solid: ShipSolid, moving: readonly Box[], parked: Parked, from: { x: number; y: number; z: number }, way: readonly [number, number, number], far: number): number {
  const at = intoShip(parked, [from.x, from.y - STANDS, from.z]);
  const to = intoShip(parked, way as [number, number, number], true);
  const c = solid.cells;
  const [x1, z1] = [c.x0 + c.nx * 0.04, c.z0 + c.nz * 0.04];
  const end = [at[0] + to[0] * far, at[2] + to[2] * far];
  if (Math.max(at[0], end[0]!) < c.x0 || Math.min(at[0], end[0]!) > x1 || Math.max(at[2], end[1]!) < c.z0 || Math.min(at[2], end[1]!) > z1) return far;
  return clearFor(solid, moving, at, to, far);
}

/** What of it is used with the use key, looked at (docs/jumper-plan/09-flight.md, phases 3 and 4): its ramp, its door between its rooms, a place to sit (its number in seated.ts `PLACES`). */
export type ShipPart = 'ramp' | 'door' | number;
/** How far from his eyes what he uses may be, m. */
export const REACH = 2;
/**
 * Where each is looked at, in its own frame: the ramp all it sweeps and its doorway over it, from outside or in (open, one looks at the doorway); the door
 * its doorway in the wall that leans, from either room; each place to sit, its own (seated.ts). Boxes: across, up, along.
 */
export function usedBy(solid: ShipSolid): { part: ShipPart; box: { lo: V3; hi: V3 } }[] {
  const swept = sweptBy(solid);
  return [
    { part: 'ramp', box: { lo: [swept.x0, swept.low, swept.z0], hi: [swept.x1, swept.top, RAMP.hinge[1] + 0.15] } },
    { part: 'door', box: { lo: [-0.42, FLOOR, BULKHEAD - 0.42], hi: [0.42, FLOOR + 1.95, BULKHEAD + 0.42] } },
    ...PLACES.map((p, k) => ({ part: k, box: p.box })),
  ];
}
type V3 = readonly [number, number, number];
/** Where a ray (a unit way) goes into a box and out of it, along it; none if it misses it. */
export function through(from: V3, way: V3, box: { lo: V3; hi: V3 }): [number, number] | null {
  let [near, far] = [0, Infinity];
  for (let k = 0; k < 3; k++) {
    if (Math.abs(way[k]!) < 1e-12) {
      if (from[k]! < box.lo[k]! || from[k]! > box.hi[k]!) return null;
      continue;
    }
    const [a, b] = [(box.lo[k]! - from[k]!) / way[k]!, (box.hi[k]! - from[k]!) / way[k]!];
    [near, far] = [Math.max(near, Math.min(a, b)), Math.min(far, Math.max(a, b))];
  }
  return near <= far ? [near, far] : null;
}
/**
 * What of it is in the middle of the view: an eye on the chart looking along a way (a unit long), his eyes (`head`, on the chart) within `REACH` of where
 * it is met, nothing of the ship met before it but itself (its moving parts as they are now: `now`, each part's own left out of its way). None: nothing
 * of it.
 */
export function lookedAt(solid: ShipSolid, now: ReturnType<typeof solidNow>, parked: Parked, eye: { x: number; y: number; z: number }, way: V3, head: { x: number; y: number; z: number }): ShipPart | null {
  const from = intoShip(parked, [eye.x, eye.y - STANDS, eye.z]);
  const to = intoShip(parked, way as [number, number, number], true);
  const own = intoShip(parked, [head.x, head.y - STANDS, head.z]);
  let best: { part: ShipPart; at: number } | null = null;
  for (const { part, box } of usedBy(solid)) {
    const hit = through(from, to, box);
    // (Not from within its box: in the doorway, on the ramp, what is looked at is elsewhere, and neither closes on him there.)
    if (!hit || hit[0] <= 0) continue;
    const at = hit[0];
    const p = [0, 1, 2].map((k) => from[k]! + to[k]! * at) as unknown as V3;
    if (Math.hypot(p[0] - own[0], p[1] - own[1], p[2] - own[2]) > REACH) continue;
    const others = part === 'door' ? now.parts.ramp : part === 'ramp' ? now.parts.door : now.moving;
    if (clearFor(solid, others, from, to, at + 0.05, 0) < at - 0.05) continue;
    if (!best || at < best.at) best = { part, at };
  }
  return best?.part ?? null;
}
/** What its key does to it now, as said beside the hand: its ramp down or going down raised, else lowered; its door the same. */
export const doesTo = (part: ShipPart, to: { ramp: number; door: number }): string =>
  typeof part === 'number' ? PLACES[part]!.name : part === 'ramp' ? (to.ramp > 0 ? 'Raise the ramp' : 'Lower the ramp') : to.door > 0 ? 'Shut the door' : 'Open the door';
/** Whether he stands where it would close on him: on the ramp or under its way; in the doorway between its rooms. */
export function inItsWay(part: ShipPart, solid: ShipSolid, parked: Parked, him: { x: number; z: number }): boolean {
  if (typeof part === 'number') return false;
  const [x, , z] = intoShip(parked, [him.x, 0, him.z]);
  const r = 0.3;
  if (part === 'ramp') {
    const s = sweptBy(solid);
    return x > s.x0 - r && x < s.x1 + r && z > s.z0 - r && z < RAMP.hinge[1] + r;
  }
  return Math.abs(x) < 0.42 + r && Math.abs(z - BULKHEAD) < 0.42 + r;
}
