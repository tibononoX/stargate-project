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
const noise = (at: number, band: number, to: number, q: number, level: number, attack: number, hold: number, decay: number): Burst => ({ at, band, to, q, level, attack, hold, decay });
/** A strike of these tones and bands of noise, trimmed so much (dB). */
const made = (partials: Partial[], bursts: Burst[], trim: number): Strike => {
  const end = (p: { at: number; attack: number; hold: number; decay: number }) => p.at + p.attack + p.hold + p.decay;
  return { kind: 'chime', partials, bursts, length: Math.max(0, ...partials.map(end), ...bursts.map(end)) + 0.1, trim };
};
/**
 * Each one's trim (dB): rendered offline in the browser as the game plays them (2026-12-14), their loudest tenth of a second at level 1 some -24 dB RMS
 * the lamps overhead, -27 the side lamps, -28 the dashboard: quiet, under the place's own sounds, in the clip's order.
 */
export const LAMP_TRIMS = { roof: -15, sides: 0, dash: -2 } as const;

/**
 * Its lamps overhead coming on, in either room: bands of noise swelling, most of it 150 to 600 Hz, each higher one fainter and later (as the clip's, a
 * quarter as strong an octave up), a hiss over 6 kHz only in its last tenth of a second, all stopped short at 0.6 s.
 */
const ROOF = made(
  [],
  [
    noise(0, 350, 400, 1.4, 0.25, 0.15, 0.42, 0.03),
    noise(0.1, 350, 400, 1.4, 1, 0.2, 0.27, 0.03),
    noise(0.1, 850, 900, 1.6, 0.35, 0.2, 0.27, 0.03),
    noise(0.2, 1600, 1700, 2, 0.06, 0.2, 0.17, 0.03),
    noise(0.3, 3000, 3200, 1.5, 0.035, 0.15, 0.12, 0.03),
    noise(0.35, 5000, 5000, 2.5, 0.01, 0.15, 0.07, 0.03),
    noise(0.47, 8500, 9000, 1.2, 0.3, 0.08, 0.02, 0.03),
  ],
  LAMP_TRIMS.roof,
);
/**
 * Its side lamps: the ship's hum coming up first (176, 223 and 311 Hz, as the clip's over its own hum), then close tones from 0.9 to 1.4 kHz, each
 * wavering a little, so beating, the lowest the strongest, from 0.2 s, at their fullest from half a second; a faint band from 2 to 4 kHz after them.
 */
const SIDES = made(
  [
    tone(0, 176, 176, 0.016, 0.25, 0.8, 0.3),
    tone(0.1, 223, 223, 0.01, 0.25, 0.7, 0.3),
    tone(0, 311, 311, 0.018, 0.2, 0.9, 0.25),
    ...([
      [896, 1],
      [955, 0.45],
      [1025, 0.7],
      [1066, 0.5],
      [1150, 0.55],
      [1250, 0.35],
      [1380, 0.3],
    ] as const).map(([f, share]) => tone(0.2, f, f * 1.01, 0.05 * share, 0.35, 0.55, 0.4, 0.003)),
    tone(1, 2024, 2024, 0.012, 0.05, 0.12, 0.1),
  ],
  [noise(0.35, 3000, 3100, 5, 0.02, 0.4, 0.4, 0.3)],
  LAMP_TRIMS.sides,
);
/**
 * Its dashboard: the ship's hum at 176 Hz coming up under it, as loud, a faint thump, and a tight cluster of tones sweeping up together from 600 Hz to
 * 4.5 kHz in 0.65 s, faster as it goes (as the clip's, evenly in pitch).
 */
const DASH = made(
  [
    tone(0, 176, 176, 0.07, 0.04, 0.7, 0.4),
    tone(0.05, 117, 105, 0.1, 0.005, 0.03, 0.1),
    ...([
      [0.9, 0.5],
      [1, 1],
      [1.08, 0.7],
      [1.16, 0.45],
    ] as const).map(([k, share]) => tone(0.05, 600 * k, 4500 * k, 0.05 * share, 0.1, 0.45, 0.1)),
  ],
  [],
  LAMP_TRIMS.dash,
);
/**
 * How long each group's light takes to come up, s: as its sound swells (the owner: "make the lamps follow the hum when they turn on, progressively"), the
 * lamps overhead till their noise stops short, the side lamps over their tones' swell, the dashboard over its sweep.
 */
export const LAMP_RISE: Record<keyof Lamps, number> = { aft: 0.6, cockpit: 0.6, sides: 0.5, dash: 0.52 };
/** Each group's sound (its lamps overhead the same in both rooms). */
export const LAMP_SOUNDS: Record<keyof Lamps, Strike> = { aft: ROOF, cockpit: ROOF, sides: SIDES, dash: DASH };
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
