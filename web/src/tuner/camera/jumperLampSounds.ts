// The sounds of the puddle jumper's lamps coming on, stage by stage (jumperHere.ts lampsAsked; the owner, 2026-12-14, with a clip of the show: "Based on the
// video, add the sounds of each lights turning on", then "Make the sounds much closer to the original recordings"). Made here, not taken from the clip:
// what its sound has at each was measured (its spectrum every 50 ms, against the ship's hum round it, 56 and 173 Hz), and is made again of tones and
// bands of noise:
// - its lamps overhead (the roof bars, from 7.8 s): a swell of noise, wide, most of it 250 Hz to 2 kHz, brightening as it grows, a hiss over 6 kHz
//   strongest at its end, then stopped short at 0.6 s;
// - its side lamps (from 13.05 s): a cluster of close tones from 0.9 to 1.4 kHz beating together, swelling over half a second, held, fading, a brighter
//   band from 2 kHz coming in after;
// - its dashboard (from 21.85 s): a low thump, and a tight cluster of tones sweeping up from 550 Hz to 3 kHz in 0.6 s.
// Heard through the place as its other events are (lib/ambience: a strike, its air or its water and its echo), quiet, as in the clip. Pure.
import type { Burst, Partial, Strike } from '../../lib/ambience/ground.ts';
import type { Hit } from '../../lib/ambience/score.ts';
import type { Lamps } from './jumperHere.ts';

const tone = (at: number, from: number, to: number, level: number, attack: number, hold: number, decay: number, wobble?: number): Partial => ({ at, from, to, level, attack, hold, decay, ...(wobble ? { wobble } : {}) });
/** A strike of these tones and bands of noise, trimmed so much (dB). */
const made = (partials: Partial[], bursts: Burst[], trim: number): Strike => {
  const end = (p: { at: number; attack: number; hold: number; decay: number }) => p.at + p.attack + p.hold + p.decay;
  return { kind: 'chime', partials, bursts, length: Math.max(0, ...partials.map(end), ...bursts.map(end)) + 0.1, trim };
};
/**
 * Each one's trim (dB): rendered offline in the browser as the game plays them (2026-12-14), their loudest tenth of a second at level 1 some -25 dB RMS
 * the lamps overhead, -27 the side lamps, -28 the dashboard: quiet, under the place's own sounds, in the clip's order.
 */
export const LAMP_TRIMS = { roof: -7.5, sides: -8, dash: -9.5 } as const;

/** A tone at one height (`f`), from `at` (s), so loud, rising over `attack`, held, dying over `decay`; `to` its height at its end if it glides. */
const at = (start: number, f: number, level: number, attack: number, hold: number, decay: number, to = f, wobble?: number) => tone(start, f, to, level, attack, hold, decay, wobble);
/** So many dB under the loudest of a sound, as the amplitude of a tone at level `full`. */
const under = (full: number, db: number) => full * 10 ** (-db / 20);
const S = 0.2;
/**
 * Its lamps overhead coming on, in the same voice as its side lamps and dashboard (the owner: "Make the roof sounds much more inline with the lamp
 * sounds"): the ship's hum rising first, then close tones where the clip's had its strongest, from 270 to 920 Hz, swelling over half a second, a touch of
 * 1.94 kHz near their height, then fading over a third of a second ("let them fade longer, they stop too abrutply"). The cockpit's a step higher, its hum
 * at 66 Hz, its tones spread a little otherwise ("make the cockpit roof sound a little bit different"); the aft cabin's as the clip's.
 */
const roofOf = (pitch: number, hum: number, spread: number): Strike =>
  made(
    [
      at(0, hum, S, 0.3, 0.25, 0.35),
      at(0, hum * 2, under(S, 8), 0.3, 0.2, 0.35, hum * 1.9),
      at(0.05, 188 * pitch, under(S, 14), 0.25, 0.25, 0.3, 199 * pitch),
      ...([
        [270, 10],
        [334, 12],
        [445, 9],
        [533, 11],
        [580, 14],
        [668, 13],
        [768, 15],
        [826, 18],
        [920, 20],
      ] as const).map(([f, db], i) => at(0.08 + 0.02 * i, f * pitch * spread ** i, under(S, db), 0.32 - 0.02 * i, 0.15, 0.35, f * pitch * spread ** i * 1.03, 0.003)),
      at(0.38, 1939 * pitch, under(S, 22), 0.08, 0.1, 0.25),
    ],
    [],
    LAMP_TRIMS.roof,
  );
const ROOF_AFT = roofOf(1, 59, 1);
const ROOF_COCKPIT = roofOf(1.12, 66, 1.012);
/**
 * Its side lamps, after the Carter Addon Pack's jumper sounds (the owner's link, 2026-12-14: its jumperwalkin2.wav, the same as the clip's at 13 s, clean:
 * measured every 50 ms, made again here, not taken): the ship's hum rising first, 53 Hz the loudest, stepping to 76 Hz at its height and back; over it
 * 105, 164, 217 and 311 Hz; then from 0.4 s close tones from 0.8 to 1.4 kHz, 896 Hz nearly as loud as the hum at 0.65 s, their middle moving up to
 * 1.15 kHz and back as they fade; touches of 1.84 and 2.02 kHz; all gone by 1.3 s.
 */
const SIDES = made(
  [
    at(0.03, 53, S, 0.25, 0.35, 0.06),
    at(0.6, 76, under(S, 4), 0.05, 0.3, 0.1),
    at(0.95, 53, under(S, 9), 0.05, 0.12, 0.22),
    at(0.03, 105, under(S, 6), 0.3, 0.05, 0.1, 100),
    at(0.95, 135, under(S, 20), 0.05, 0.1, 0.1),
    at(0.2, 158, under(S, 12), 0.15, 0.25, 0.15, 170),
    at(0.1, 211, under(S, 14), 0.3, 0.35, 0.35, 223),
    at(0.05, 305, under(S, 12), 0.45, 0.25, 0.5, 322),
    at(0.25, 422, under(S, 19), 0.2, 0.15, 0.2),
    at(0.2, 527, under(S, 20), 0.25, 0.2, 0.25, 533),
    at(0.38, 1096, under(S, 21), 0.08, 0.1, 0.2, 1102, 0.003),
    at(0.4, 1160, under(S, 16), 0.08, 0.1, 0.15, 1150, 0.003),
    at(0.45, 1230, under(S, 23), 0.1, 0.3, 0.4, 1248, 0.003),
    at(0.5, 814, under(S, 14), 0.15, 0.05, 0.2, 814, 0.003),
    at(0.5, 896, under(S, 4), 0.15, 0.05, 0.25, 902, 0.003),
    at(0.55, 955, under(S, 12), 0.12, 0.05, 0.3, 949, 0.003),
    at(0.6, 1025, under(S, 14), 0.15, 0.05, 0.35, 1031, 0.003),
    at(0.7, 1137, under(S, 13), 0.1, 0.1, 0.3, 1154, 0.003),
    at(0.85, 1072, under(S, 16), 0.1, 0.05, 0.3, 1061, 0.003),
    at(0.9, 990, under(S, 16), 0.08, 0.05, 0.3, 1000, 0.003),
    at(0.9, 1389, under(S, 20), 0.1, 0.1, 0.2, 1377, 0.003),
    at(0.62, 1840, under(S, 19), 0.03, 0.05, 0.1, 1834),
    at(0.78, 2004, under(S, 24), 0.03, 0.02, 0.08),
    at(1.1, 2021, under(S, 30), 0.05, 0.1, 0.1, 2027),
  ],
  [],
  LAMP_TRIMS.sides,
);
/**
 * Its dashboard, after the same (its puddlestartup2.wav, the clip's at 21.85 s): from 0.1 s the hum at 47 Hz the loudest, stepping to 64, 88 and 70 Hz;
 * a low tone rising from 117 to 199 Hz, then 141, 182 and 281 Hz; tones from 320 to 720 Hz under it; a cluster of tones sweeping up from 510 Hz to 3.2
 * kHz from 0.15 to 0.72 s, fast to 2.8 kHz by 0.6 s, some 7 dB under the hum; all fading over a third of a second from 0.85 s (its own stopped short:
 * "let them fade longer").
 */
const DASH = made(
  [
    at(0.1, 47, S, 0.25, 0.15, 0.3),
    at(0.48, 64, under(S, 8), 0.02, 0.05, 0.05),
    at(0.62, 88, under(S, 8), 0.03, 0.1, 0.05, 82),
    at(0.77, 70, under(S, 12), 0.02, 0.03, 0.35, 64),
    at(0.1, 117, under(S, 7), 0.1, 0.25, 0.05, 199),
    at(0.36, 129, under(S, 5), 0.04, 0.27, 0.05, 141),
    at(0.48, 182, under(S, 9), 0.03, 0.1, 0.05),
    at(0.55, 275, under(S, 8), 0.05, 0.2, 0.35, 287),
    at(0.25, 240, under(S, 17), 0.05, 0.4, 0.1, 223),
    at(0.15, 393, under(S, 20), 0.05, 0.45, 0.1),
    at(0.15, 533, under(S, 20), 0.05, 0.5, 0.15),
    at(0.45, 697, under(S, 14), 0.05, 0.25, 0.3, 715),
    at(0.48, 422, under(S, 15), 0.05, 0.22, 0.3),
    // (Fast to 2.8 kHz by 0.6 s, then slower to 3.2.)
    ...([
      [0.93, 10],
      [1, 7],
      [1.07, 9],
    ] as const).flatMap(([k, db]) => [at(0.15, 510 * k, under(S, db), 0.08, 0.35, 0.03, 2800 * k), at(0.58, 2750 * k, under(S, db + 2), 0.02, 0.1, 0.3, 3200 * k)]),
  ],
  [],
  LAMP_TRIMS.dash,
);
/**
 * How long each group's light takes to come up, s: as its sound swells (the owner: "make the lamps follow the hum when they turn on, progressively"), the
 * lamps overhead till their noise stops short, the side lamps over their tones' swell, the dashboard over its sweep.
 */
export const LAMP_RISE: Record<keyof Lamps, number> = { aft: 0.6, cockpit: 0.6, sides: 0.65, dash: 0.6 };
/** Each group's sound (its lamps overhead a step higher in the cockpit). */
export const LAMP_SOUNDS: Record<keyof Lamps, Strike> = { aft: ROOF_AFT, cockpit: ROOF_COCKPIT, sides: SIDES, dash: DASH };
/** How loud they are where they are heard (the strike's own level), and how much of the place's echo they take: inside, near, little. */
export const LAMP_HEARD = { level: 1, echo: 0.05, cutoff: 16000 } as const;

/** The groups that have just come on, from `was` to `now`, in their order. */
export const lampsLit = (was: Lamps, now: Lamps): (keyof Lamps)[] => (['aft', 'cockpit', 'sides', 'dash'] as const).filter((k) => now[k] && !was[k]);

/** A group's sound as the place plays it, now (`n` makes it its own). */
export const lampHit = (group: keyof Lamps, n: number): Hit => ({
  id: `jumper-lamps:${group}:${n}`,
  at: 0,
  voice: 'strike',
  pan: 0,
  level: LAMP_HEARD.level,
  strike: LAMP_SOUNDS[group],
  cutoff: LAMP_HEARD.cutoff,
  echo: LAMP_HEARD.echo,
});
