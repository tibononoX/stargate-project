// The sound of the puddle jumper's ramp going down or up (the owner, 2026-12-14: "Add the ramp's sound", then "You have to do better than this, match
// it much much closer"), after the Carter Addon Pack's jumper sounds (its jumperreardoor.wav; made again here, not taken from it, its licence unstated).
// Fitted to it: rendered in the browser as the game plays it, measured as it is (each third of an octave every 50 ms, its tones at 3 Hz), each band's
// and each tone's level put right, round after round, till the run's bands were within some 1 dB of it and its tones within 0.6, its swell and its grain
// (its level from one 2 ms to the next) as its; its clunk within 3 dB at each 25 ms:
// - the run, held as long as the ramp moves (ramp.ts RAMP, 3 s; the recording's 0.8 s of it drawn out), swelling over its first 0.6 s: noise in every
//   third of an octave, flat from 80 to 630 Hz and falling above, and over it the tones that stand out of it, 108 and 214 Hz, a whine at 563 Hz and its
//   kin (357 to 1210 Hz), and high whines from 1.7 to 6.2 kHz, 5054 Hz the most, the highest sinking 0.3 % as it goes;
// - the clunk as it comes to rest on the ground or shut: a clatter a quarter of a second long, ten knocks in it where the recording's are, then the
//   hydraulics letting go, a rumble under 125 Hz and a hiss over 5 kHz dying over half a second.
// Heard from the ramp's hinge through the place (lib/ambience: a strike), as loud and from where it is (lib/spatial paths.ts direct, as what one does and
// touches is). Pure.
import type { Burst, Partial, Strike } from '../../lib/ambience/ground.ts';
import type { Hit } from '../../lib/ambience/score.ts';
import { RAMP } from '../ships/ramp.ts';

/** Its thirds of an octave (Hz), their noise's width (q 4.32: a third of an octave). */
const THIRDS = [50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000, 2500, 3150, 4000, 5000, 6300, 8000, 10000, 12500];
const THIRD = 4.32;
/** Fitted: each third's noise in the run, each of the run's tones (Hz, level), the clunk's body and its tail in each third, its knocks' bands. */
const FIT = {
  noise: [0.0837, 0.0965, 0.0001, 0.128, 0.0712, 0.12, 0.000889, 0.0548, 0.0384, 0.00396, 0.0452, 0.00796, 0.035, 0.0261, 0.0104, 0.021, 0.00937, 0.0119, 0.000407, 0.00128, 0.0001, 0.0108, 0.00638, 0.0001, 0.0001],
  tones: [
    [108.4, 0.0308], [213.9, 0.0333], [357.4, 0.0103], [474.6, 0.0138], [562.5, 0.0314], [764.6, 0.0145], [1122.1, 0.00927], [1210, 0.00657], [1684.6, 0.00459], [1801.8, 0.00358],
    [1945.3, 0.00478], [2332, 0.00315], [2906.3, 0.00917], [3369.1, 0.00566], [4341.8, 0.00748], [4494.1, 0.0113], [5053.7, 0.0176], [5616.2, 0.0109], [6181.6, 0.00334],
  ],
  body: [0.111, 0.0001, 0.087, 0.147, 0.253, 0.00908, 0.169, 0.0349, 0.000537, 0.13, 0.00136, 0.0155, 0.000517, 0.00036, 0.00152, 0.000958, 0.0021, 0.0109, 0.0216, 0.0122, 0.0114, 0.00649, 0.00407, 0.0041, 0.00017],
  tail: [0.0774, 0.0124, 0.16, 0.14, 0.0883, 0.00683, 0.0582, 0.000238, 0.00843, 0.00647, 0.00334, 0.0137, 0.0122, 0.0108, 0.00376, 0.00661, 0.0204, 0.00385, 0.0198, 0.0227, 0.0273, 0.0194, 0.0224, 0.0227, 0.0129],
  knock: [[80, 0.116], [200, 0.0757], [500, 0.133], [1250, 0.0144], [3150, 0.1], [8000, 0.00436]],
} as const;
/** The clatter's knocks (s after it comes to rest, dB as loud as the recording's). */
const KNOCKS = [[0, -14.1], [0.018, -16.1], [0.046, -15.3], [0.078, -17.3], [0.108, -19], [0.16, -19.1], [0.2, -17.8], [0.218, -21.7], [0.248, -20.7], [0.284, -21.8]] as const;
/** Each one's trim (dB): fitted as loud as the recording is (its run some -26 dB RMS, its clatter -18 to -24), as heard from what one does and touches. */
export const RAMP_TRIMS = { run: 0, clunk: 0 } as const;
/** How long it runs (s): the ramp's own time; its swell, as the recording's. */
const RUN = RAMP.seconds;
const SWELL = 0.6;

const end = (p: { at: number; attack: number; hold: number; decay: number }) => p.at + p.attack + p.hold + p.decay;
const strike = (partials: Partial[], bursts: Burst[], trim: number): Strike => ({ kind: 'chime', partials, bursts, length: Math.max(0, ...partials.map(end), ...bursts.map(end)) + 0.1, trim });
const band = (at: number, centre: number, level: number, attack: number, hold: number, decay: number, q = THIRD): Burst => ({ at, band: centre, to: centre, q, level, attack, hold, decay });
/** The run: noise in every third, its tones over it, held till the ramp is at rest, gone under the clunk. */
const RAMP_RUN = strike(
  FIT.tones.map(([f, level]) => ({ at: 0, from: f, to: f > 4000 ? f * 0.997 : f, level, attack: SWELL, hold: RUN - SWELL, decay: 0.1, wobble: 0.002 })),
  THIRDS.map((c, i) => band(0, c, FIT.noise[i]!, SWELL, RUN - SWELL, 0.1)),
  RAMP_TRIMS.run,
);
/** The clunk: its clatter's body in every third, its knocks, its tail. */
const RAMP_CLUNK = strike(
  [],
  [
    ...THIRDS.map((c, i) => band(0, c, FIT.body[i]!, 0.004, 0.24, 0.12)),
    ...THIRDS.map((c, i) => band(0.2, c, FIT.tail[i]!, 0.1, 0.08, 0.42)),
    ...KNOCKS.flatMap(([t, db]) => FIT.knock.map(([c, level]) => band(t, c, level * 10 ** ((db - KNOCKS[0][1]) / 20), 0.002, 0.004, 0.05, 1.2))),
  ],
  RAMP_TRIMS.clunk,
);
export const RAMP_SOUNDS = { run: RAMP_RUN, clunk: RAMP_CLUNK } as const;
/** How bright the place keeps it (Hz, its highs as heard there, before the way's own), and its share of the place's echo. */
export const RAMP_HEARD = { cutoff: 16000, echo: 0.15 } as const;

/** What the ramp does this beat, from how it was to how it is: under way from rest, the run; come to rest where it was going, the clunk. */
export function rampSounds(was: { at: number; speed: number }, now: { at: number; speed: number }, to: number): ('run' | 'clunk')[] {
  const out: ('run' | 'clunk')[] = [];
  if (was.speed === 0 && now.speed !== 0) out.push('run');
  if ((was.speed !== 0 || was.at !== to) && now.speed === 0 && now.at === to) out.push('clunk');
  return out;
}

/** Its sound as the place plays it, as loud as it is heard where the ear is (`gain`, `pan` -1 left to 1 right, the highs its way keeps), `n` its own. */
export const rampHit = (part: 'run' | 'clunk', n: number, heard: { gain: number; pan: number; cutoff: number } = { gain: 1, pan: 0, cutoff: RAMP_HEARD.cutoff }): Hit => ({
  id: `jumper-ramp:${part}:${n}`,
  at: 0,
  voice: 'strike',
  pan: Math.max(-1, Math.min(1, heard.pan)),
  level: heard.gain,
  strike: RAMP_SOUNDS[part],
  cutoff: Math.min(RAMP_HEARD.cutoff, heard.cutoff),
  echo: RAMP_HEARD.echo,
});
