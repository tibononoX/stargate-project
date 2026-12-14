// The puddle jumper's drive as it is heard (the owner, 2026-12-14: "Use those and Carter Addon Pack sounds to reproduce its flight sound", with clips of
// the show). Made again here of tones and bands of noise, not taken from any recording (the pack's licence is unstated, the show's is the show's), fitted
// to the pack's two loops by rendering them as the game plays them (craftVoice.ts) and measuring them as the recordings, each third of an octave and
// each tone (docs/jumper-plan/11-flown/02-then.md):
// - its hover, a hum (its jumperhoverloop.wav): 155, 387 and 501 Hz over noise from 160 to 500 Hz, falling steeply over it, high whines from 4.5 to
//   5.1 kHz;
// - its drive, the pods' (its jumperengineloop.wav; the show's own as a jumper flies by, 2026-12-14_20-42-14 at 3.6 s, has the same tones, 0.6 % higher
//   as it comes): a body from 100 Hz to 2 kHz, 372, 662 and 853 Hz the most, and over it close pairs that beat (1547 and 1562, 1837 and 1855, 1951 and
//   1969, 2186 and 2206 Hz).
// How it follows the craft, after the show: its power coming up raises it from under (`SPOOL`); its hum stays as its pods come out, its drive
// coming in with them; its drive's pitch with how far out they are, 12 % lower in (the show, 2026-12-14_20-54-29, 8.3 to 9.5 s: its whines slide from
// 2666 to 2355 Hz as they go in, its low tones stay), and a little higher as its throttle opens. The same wherever the ear is, whatever the air (the
// owner: "The jumper's sound can ignore atmosphere density and spread, make it a static sound it plays all the time"): engine.ts craft. Pure.

/** A layer of it: its tones (Hz, level) and its noise in thirds of an octave (middle Hz, level), as craftVoice.ts plays them. */
export type DriveLayer = { tones: readonly (readonly [number, number])[]; noise: readonly (readonly [number, number])[] };
/** What a voice is asked: each layer's level and pitch (1 as recorded), its level as a whole. */
export type DriveMix = { levels: number[]; pitches: number[]; level: number };
/** The craft as its drive hears it: powered, its power come up so far (0 to 1), its pods out so far (0 to 1), its throttle (0 to 1). */
export type CraftState = { on: boolean; drive: number; pods: number; throttle: number };

/**
 * How it follows the craft. `spool`: its pitch at the start of its power coming up, of what it is once up; `podsIn`: its drive's pitch with its pods
 * in, of theirs out; `throttle`: what its throttle adds to its drive's pitch, all open; `drive`: its drive's level with its pods out, idle and all
 * open; `hum`: its hum's with its pods out, of in.
 */
export const SPOOL = { spool: 0.7, podsIn: 0.88, throttle: 0.06, drive: [0.6, 1] as const, hum: 0.5 } as const;
/** Its level as a whole (dB): its loops fitted as loud as recorded, some -11 dB RMS, brought to some -25, as the show's cockpit is. */
export const DRIVE_TRIM = -14;

/** Fitted (see above): its hover's hum, as loud as recorded at level 1. */
export const HOVER: DriveLayer = {
  tones: [
    [155.3, 0.14], [386.7, 0.106], [498, 0.0721], [4476.6, 0.0129], [4488.3, 0.0152], [4857.4, 0.00414], [4863.3, 0.00118], [4869.1, 0.00543],
    [4877.9, 0.00515], [5044.9, 0.003], [5056.6, 0.00278],
  ],
  noise: [
    [50, 0.0791], [63, 0.126], [80, 0.0118], [100, 0.053], [125, 0.183], [160, 0.263], [200, 0.418], [250, 0.314], [315, 0.298], [400, 0.353],
    [500, 0.00212], [630, 0.000122], [800, 0.0001], [1000, 0.0001], [1250, 0.0001], [1600, 0.0001], [2000, 0.0001], [2500, 0.0001], [3150, 0.0001],
    [4000, 0.034], [5000, 0.0496],
  ],
};
/** Fitted (see above): its pods' drive, as loud as recorded at level 1. */
export const DRIVE: DriveLayer = {
  tones: [
    [331.1, 0.0483], [372.1, 0.0597], [442.4, 0.0435], [503.9, 0.0163], [612.3, 0.0259], [627, 0.053], [662.1, 0.0954], [758.8, 0.0247],
    [829.1, 0.0323], [852.5, 0.096], [981.4, 0.0105], [1186.5, 0.0135], [1315.4, 0.00886], [1327.1, 0.00897], [1546.9, 0.0176], [1561.5, 0.0218],
    [1614.3, 0.0074], [1766.6, 0.00882], [1836.9, 0.0214], [1851.6, 0.0209], [1948.2, 0.0202], [1965.8, 0.0201], [2185.5, 0.0179], [2206.1, 0.018],
    [2472.7, 0.00168], [2774.4, 0.00239], [3087.9, 0.00304], [3093.8, 0.00304], [3123, 0.00354], [3465.8, 0.0026], [3498, 0.00249], [3899.4, 0.00311],
    [4212.9, 0.0014], [4365.2, 0.00261], [4374, 0.00295], [4409.2, 0.00279], [4415, 0.00279], [4608.4, 0.00162], [4649.4, 0.00181],
  ],
  noise: [
    [50, 0.0101], [63, 0.0837], [80, 0.00872], [100, 0.23], [125, 0.316], [160, 0.262], [200, 0.0716], [250, 0.00589], [315, 0.0109], [400, 0.0263],
    [500, 0.00689], [630, 0.116], [800, 0.0608], [1000, 0.000268], [1250, 0.0693], [1600, 0.08], [2000, 0.0768], [2500, 0.0001], [3150, 0.000812],
    [4000, 0.0344], [5000, 0.000877], [6300, 0.0226], [8000, 0.0184], [10000, 0.0001],
  ],
};
export const LAYERS: readonly DriveLayer[] = [HOVER, DRIVE];

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

/** What its voice is asked for the craft as it is: none of it unpowered. */
export function driveMix(s: CraftState): DriveMix {
  const power = s.on ? clamp01(s.drive) : 0;
  const [pods, open] = [clamp01(s.pods), clamp01(s.throttle)];
  const spool = SPOOL.spool + (1 - SPOOL.spool) * power;
  const hum = power * (1 - (1 - SPOOL.hum) * pods);
  const drive = power * pods * (SPOOL.drive[0] + (SPOOL.drive[1] - SPOOL.drive[0]) * open);
  const drivePitch = spool * (SPOOL.podsIn + (1 - SPOOL.podsIn) * pods) * (1 + SPOOL.throttle * open);
  return { levels: [hum, drive], pitches: [spool, drivePitch], level: power > 0 ? 10 ** (DRIVE_TRIM / 20) : 0 };
}
