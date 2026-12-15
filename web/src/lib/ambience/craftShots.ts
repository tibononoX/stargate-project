// The puddle jumper's drive's moments (the owner, 2026-12-14: "Add the power-up and pods-moving sounds", then "Rework the sounds to match Carter Addon
// Pack much more, and add power down sound too"): made again of tones and noise after the Carter Addon Pack's own (not taken from them, their licence
// unstated), measured finely and fitted cell by cell by making them as the game does (madeSound.ts, craftMade.ts; docs/jumper-plan/11-flown/02-then.md):
// its power coming up (startup.mp3), going down (jumperpowerdown.wav); its pods going out (drivepods1.mp3) and in (drivepods2.mp3), their steady part
// drawn out to their 2.4 s (pods.ts PODS); its ramp's run as it moves, drawn out to its 3 s (ramp.ts RAMP), and its clunk as it comes to rest
// (jumperreardoor.wav: jumperRampSounds.ts says when: "ramp needs rework too like this"). Each made once off the page's thread and played as its drive is, the same wherever the ear is (engine.ts
// craftPlay), as loud against it as the pack's are. Pure.
import { PODS_IN, PODS_OUT, POWER_DOWN, POWER_UP, RAMP_CLUNK, RAMP_RUN } from './craftMade.ts';
import type { Made } from './madeSound.ts';

export const CRAFT_SHOTS: Readonly<Record<'powerUp' | 'powerDown' | 'podsOut' | 'podsIn' | 'rampRun' | 'rampClunk', Made>> = {
  powerUp: POWER_UP,
  powerDown: POWER_DOWN,
  podsOut: PODS_OUT,
  podsIn: PODS_IN,
  rampRun: RAMP_RUN,
  rampClunk: RAMP_CLUNK,
};
export type CraftShot = keyof typeof CRAFT_SHOTS;
/** Each one's level over its drive's trim (dB): its ramp louder (the owner: "ramp sound is much better but a bit too quiet"). */
export const SHOT_TRIM: Readonly<Record<CraftShot, number>> = { powerUp: 0, powerDown: 0, podsOut: 0, podsIn: 0, rampRun: 6, rampClunk: 6 };

/** Those heard whole from inside it too, not through its walls: its ramp, part of the cabin one stands in (the owner, 2026-12-15: "The ramp sound in the jumper shouldn't be muffled from the inside"). */
export const SHOT_CLEAR: ReadonlySet<CraftShot> = new Set(['rampRun', 'rampClunk']);

/** What of it is heard this beat, from how it was to how it is: powered on or off; its pods setting off out, or in (from rest, or turned back). */
export function craftShots(was: { on: boolean; pods: { speed: number } }, now: { on: boolean; pods: { speed: number } }): CraftShot[] {
  const out: CraftShot[] = [];
  if (now.on && !was.on) out.push('powerUp');
  if (was.on && !now.on) out.push('powerDown');
  const [a, b] = [Math.sign(was.pods.speed), Math.sign(now.pods.speed)];
  if (b !== 0 && b !== a) out.push(b > 0 ? 'podsOut' : 'podsIn');
  return out;
}
