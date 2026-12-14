// The puddle jumper's drive as it is heard (the owner, 2026-12-14: "Use those and Carter Addon Pack sounds to reproduce its flight sound", with clips of
// the show, then "Rework the sounds to match Carter Addon Pack much more"). Made again of tones and noise, not taken from any recording (the pack's
// licence is unstated, the show's is the show's): the pack's two loops measured finely (madeSound.ts, craftMade.ts: their noise every sixth of an
// octave every 25 ms, their tones followed) and fitted, cell by cell, by making them as the game does (docs/jumper-plan/11-flown/02-then.md):
// - its hover, a hum (its jumperhoverloop.wav): 155, 387 and 501 Hz over noise from 160 to 500 Hz, falling steeply over it, high whines from 4.5 to
//   5.1 kHz;
// - its drive, the pods' (its jumperengineloop.wav; the show's own as a jumper flies by, 2026-12-14_20-42-14 at 3.6 s, has the same tones, 0.6 % higher
//   as it comes): a body from 100 Hz to 2 kHz, 372, 662 and 853 Hz the most, and over it close pairs that beat (1547 and 1562, 1837 and 1855, 1951 and
//   1969, 2186 and 2206 Hz).
// How it follows the craft, after the show: its power coming up raises it from under (`SPOOL`); its hum stays as its pods come out, its drive
// coming in with them; its drive's pitch with how far out they are, 12 % lower in (the show, 2026-12-14_20-54-29, 8.3 to 9.5 s: its whines slide from
// 2666 to 2355 Hz as they go in, its low tones stay), and a little higher as its throttle opens. The same wherever the ear is, whatever the air (the
// owner: "The jumper's sound can ignore atmosphere density and spread, make it a static sound it plays all the time"): engine.ts craft. Pure.
import type { Made } from './madeSound.ts';
import { FLIGHT, HOVER } from './craftMade.ts';

/** A layer of it: a loop, its key among the soundscape's buffers. */
export type DriveLayer = { key: string; made: Made };
/** What a voice is asked: each layer's level and pitch (1 as recorded), its level as a whole. */
export type DriveMix = { levels: number[]; pitches: number[]; level: number };
/**
 * The craft as its drive hears it: powered, its power come up so far (0 to 1), its pods out so far (0 to 1), its throttle (0 to 1); heard from inside it;
 * off the ground; how fast it goes (m/s).
 */
export type CraftState = { on: boolean; drive: number; pods: number; throttle: number; inside: boolean; aloft?: boolean; speed?: number };

/**
 * How it follows the craft. `spool`: its pitch at the start of its power coming up, of what it is once up; `podsIn`: its drive's pitch with its pods
 * in, of theirs out; `throttle`: what its throttle adds to its drive's pitch, all open; `drive`: its drive's level with its pods out, idle and all
 * open; `hum`: its hum's with its pods out, of in.
 */
export const SPOOL = { spool: 0.7, podsIn: 0.88, throttle: 0.02, drive: [0.45, 1] as const, hum: 0.5 } as const;
/**
 * Its hum in hover (the owner, 2026-12-14: "The initial hum playing in the background when you start the jumper, when staying in hover mode should also
 * pitch a bit higher and react when you move in hover mode"): `aloft` higher off the ground; as it moves, up to `move` higher still and `louder` (of its
 * level) the louder, against `most` m/s, its most in hover along the ground (jumperFly.ts FLIGHT.closed.forward).
 */
export const HOVERING = { aloft: 0.04, move: 0.06, louder: 0.4, most: 12 } as const;
/**
 * Mostly by its speed (the owner, 2026-12-14: "The sounds should scale with the speed mostly"): its pace, 0 at rest to 1 at `most` m/s, as the
 * logarithm of its speed over `from` m/s (as much heard from 10 to 100 m/s as from 100 to 1000); its drive `drive` higher and up to as loud as it goes
 * (SPOOL.drive) by it, its hum `hum` higher; its throttle little more (SPOOL.throttle).
 */
const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
export const PACE = { from: 10, most: 1000, drive: 0.25, hum: 0.08 } as const;
export const paceOf = (speed: number) => clamp01(Math.log(1 + Math.max(0, speed) / PACE.from) / Math.log(1 + PACE.most / PACE.from));
/** Its level as a whole (dB): its loops fitted as loud as recorded, some -11 dB RMS, brought to some -25, as the show's cockpit is. */
export const DRIVE_TRIM = -14;
/**
 * Heard from inside it (the owner, 2026-12-14: "make a "muffled" effect letting mostly the lows in when in cockpit view, full sounds for when you're
 * outside"): its highs cut from `cutoff` Hz by two filters in a row (24 dB an octave over it), `open` from outside; gliding from one to the other over
 * some `glide` seconds (a time constant) as one goes in or out. All of it: its drive, its moments, its ramp.
 */
export const MUFFLE = { cutoff: 600, open: 20000, q: 0.7, glide: 0.12 } as const;

/** Its layers, each a loop made once (madeSound.ts, render.ts 'made') and played round: its hover's hum, its pods' drive. */
export const LAYERS: readonly DriveLayer[] = [
  { key: 'craft:hover', made: HOVER },
  { key: 'craft:drive', made: FLIGHT },
];

/** What its voice is asked for the craft as it is: none of it unpowered. */
export function driveMix(s: CraftState): DriveMix {
  const power = s.on ? clamp01(s.drive) : 0;
  const [pods, open] = [clamp01(s.pods), clamp01(s.throttle)];
  const spool = SPOOL.spool + (1 - SPOOL.spool) * power;
  const speed = Math.max(0, s.speed ?? 0);
  const moving = clamp01(speed / HOVERING.most);
  const pace = paceOf(speed);
  const hovering = (1 + (s.aloft ? HOVERING.aloft : 0)) * (1 + HOVERING.move * moving) * (1 + PACE.hum * pace);
  const hum = power * (1 - (1 - SPOOL.hum) * pods) * (1 + HOVERING.louder * moving);
  const drive = power * pods * (SPOOL.drive[0] + (SPOOL.drive[1] - SPOOL.drive[0]) * pace);
  const drivePitch = spool * (SPOOL.podsIn + (1 - SPOOL.podsIn) * pods) * (1 + PACE.drive * pace) * (1 + SPOOL.throttle * open);
  return { levels: [hum, drive], pitches: [spool * hovering, drivePitch], level: power > 0 ? 10 ** (DRIVE_TRIM / 20) : 0 };
}
