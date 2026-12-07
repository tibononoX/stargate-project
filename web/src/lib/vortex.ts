// How the wormhole opens and closes (the owner's request, 2026-12-07; docs/REBUILD_PLAN.md "The wormhole opening and
// closing"), after the show, in time with the live app's own sounds (gateOpen, gateClose: their booms, where they are cut).
// Opening: clusters of small flecks just inside the ring; one side flares white, then the other, and they close in on the
// middle, torn at their edges; the whole disc white; the unstable vortex bursts out of it, stays out a moment, is drawn back
// in; the blue comes back from the rim as the white shrinks into the middle. Closing: the glow in the middle swells until the
// disc is all white; azure shows at the rim; it tears down the middle, one side goes, then the other; its last sparks, blue,
// fade. One moment in, everything else out: the disc's foam (FOAM_SHADER, drawn by
// lib/glHorizon.ts), the plume (lib/glVortex.ts), the light they give, whom the vortex catches. Pure, tested.
// Safe for photosensitive players: an opening is one rise of light and one fall, over half a second each, never a flicker.
// No two are alike (the owner's request, 2026-12-07): each opening and each closing has its own look, `ownOf`, drawn from the
// moment it began, so every player sees the same one. Only its look: when things happen stays the sounds'.
import { TIMINGS, seededRandom, type GateState } from '@stargate/shared';
import type { Rgb01 } from './horizonGlow.ts';
import type { Footing } from './character/ground.ts';

/** When each thing happens, ms from the gate's opening (the `gateOpen` sound): `burst` and `flat` are the server's. */
export const OPENING = {
  /** The first wisps. */
  wisps: 200,
  /** The sound's first boom: they flare, and close in. */
  flare: 500,
  /** Nothing of what lies behind shows any more. */
  white: 1100,
  /** Its second boom: the vortex. */
  burst: TIMINGS.open,
  /** It is as far out as it goes; it starts back. */
  full: 2000,
  back: 2500,
  /** Back in, as the sound's highs are cut: the wormhole is open. */
  flat: TIMINGS.open + TIMINGS.kawoosh,
  /** The surface as it stays. */
  calm: TIMINGS.open + TIMINGS.kawoosh + 600,
} as const;

/** From the gate's closing (the `gateClose` sound: its rumble at 0.7 s, cut at 2.65 s). */
export const CLOSING = {
  /** The glow in its middle swells, then spreads. */
  swell: 700,
  white: 1650,
  /** It comes away from the rim, then tears. */
  rim: 1900,
  tear: 2150,
  /** Only sparks are left; nothing is. */
  torn: 2650,
  gone: TIMINGS.close,
} as const;

/** What the wormhole is doing, and since when (server time): opening, then open; or closing. */
export type Passage = { kind: 'opening' | 'closing'; at: number };

/** A gate's, or null when it has no wormhole. */
export function passageOf(gate: Pick<GateState, 'phase' | 'since'> | null): Passage | null {
  if (gate?.phase === 'opening') return { kind: 'opening', at: gate.since };
  if (gate?.phase === 'open') return { kind: 'opening', at: gate.since - OPENING.flat };
  if (gate?.phase === 'closing') return { kind: 'closing', at: gate.since };
  return null;
}
/** Nothing of it left to see. */
export const over = (kind: Passage['kind'], ms: number) => kind === 'closing' && ms >= CLOSING.gone;

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const mix = (a: number, b: number, k: number) => a + (b - a) * k;
const smooth = (k: number) => k * k * (3 - 2 * k);
/** How far `ms` is from `from` to `to`, 0 to 1. */
const along = (ms: number, from: number, to: number) => clamp01((ms - from) / (to - from));

// ------------------------------------------------------------------------------------------ the tunable numbers

export type VortexParams = {
  length: number;
  head: number;
  neck: number;
  lean: number;
  lumps: number;
  lumpSize: number;
  churn: number;
  foam: number;
  blue: number;
  spray: number;
  ragged: number;
  patch: number;
  flash: number;
};

/** The look as first made (2026-12-07): tuned on the event horizon's page (src/tuner/HorizonTuner.tsx, /tools/horizon). */
export const VORTEX_DEFAULTS: VortexParams = {
  length: 5.2,
  head: 1.95,
  neck: 1.45,
  lean: 0.5,
  lumps: 0.8,
  lumpSize: 1.9,
  churn: 1.3,
  foam: 0.6,
  blue: 0.4,
  spray: 1,
  ragged: 0.42,
  patch: 3.2,
  flash: 1,
};

export const VORTEX_GROUPS = ['Forming and closing', 'The vortex'] as const;
export const VORTEX_SLIDERS: { key: keyof VortexParams; group: (typeof VORTEX_GROUPS)[number]; label: string; min: number; max: number; step: number; hint: string }[] = [
  { key: 'ragged', group: 'Forming and closing', label: 'Torn edges', min: 0.05, max: 0.9, step: 0.01, hint: 'how ragged the foam is as it closes in, and as it tears' },
  { key: 'patch', group: 'Forming and closing', label: 'Foam scale', min: 1, max: 8, step: 0.1, hint: 'higher: smaller patches of foam' },
  { key: 'flash', group: 'Forming and closing', label: 'Light', min: 0.3, max: 1, step: 0.01, hint: 'how bright it shines on what is round it at its whitest' },
  { key: 'length', group: 'The vortex', label: 'Length (m)', min: 2, max: 8, step: 0.1, hint: 'how far out of the gate it comes; it kills as far' },
  { key: 'head', group: 'The vortex', label: 'Head (m)', min: 0.8, max: 2.6, step: 0.05, hint: "its head's radius (the event horizon's: 2.6)" },
  { key: 'neck', group: 'The vortex', label: 'Neck (m)', min: 0.5, max: 2.4, step: 0.05, hint: 'its radius where it leaves the gate' },
  { key: 'lean', group: 'The vortex', label: 'Lean (m)', min: 0, max: 1.2, step: 0.05, hint: 'how far aside its head may go: another way each time' },
  { key: 'lumps', group: 'The vortex', label: 'Billows', min: 0, max: 1.2, step: 0.01, hint: 'how deep its billows are' },
  { key: 'lumpSize', group: 'The vortex', label: 'Billow size (m)', min: 0.6, max: 4, step: 0.05, hint: 'the biggest of them' },
  { key: 'churn', group: 'The vortex', label: 'Churning', min: 0, max: 3, step: 0.05, hint: 'how fast they change' },
  { key: 'foam', group: 'The vortex', label: 'Foam', min: 0, max: 1, step: 0.01, hint: 'how much of it is white' },
  { key: 'blue', group: 'The vortex', label: 'Deep water', min: 0, max: 1, step: 0.01, hint: 'how much of it is in the deepest blue' },
  { key: 'spray', group: 'The vortex', label: 'Spray', min: 0, max: 2, step: 0.05, hint: 'the drops thrown off it' },
];

// ------------------------------------------------------------------------------------------ the disc

/**
 * The disc's foam at a moment, as FOAM_SHADER takes it. `mask`: where there is any, at `r` from its middle and `side` of it:
 * where x + y·r + z·side + noise·w is over 0; `rim`, how far it has drawn back from the ring; `white`: which of it is white,
 * the same way (x + y·r + noise·z), its edge `soft`; `base`, what is not is a pale blue, 0 (none: the surface shows) to 1;
 * `azure`, the blue of the light round it. `surface`: whether the event horizon itself shows under it, its own glow swollen
 * by `swell`. `light`: what the disc gives off, against the calm surface's 1; `pale`: how white that light is.
 */
export type DiscLook = { mask: [number, number, number, number]; rim: number; white: [number, number, number]; soft: number; base: number; azure: number; surface: boolean; swell: number; foam: boolean; light: number; pale: number };

/** One side of the ring flares first, and tears first. */
const SIDE = 0.17;
const WHOLE = 4;
const CALM: DiscLook = { mask: [WHOLE, 0, 0, 0], rim: 0, white: [-WHOLE, 0, 0], soft: 0.03, base: 0, azure: 0, surface: true, swell: 0, foam: false, light: 1, pale: 0 };
/** The light at its whitest, against the calm surface's (lib/horizonGlow.ts FLICKER_MAX). */
const BRIGHTEST = 1.45;
/** The light's colour changes in a few steps (each draws the scene's page again). */
const stepped = (k: number) => Math.round(4 * k) / 4;

/** How far from the disc's middle the hole may be that fills last, or tears first, in its radius. */
const OFF = 0.18;
/** The mask's first number from nothing (0) to the whole disc (1), the rim first; under 0, its flecks go too. */
const filled = (k: number, rag: number) => -(1 + OFF + SIDE + 0.7 * rag) + k * (1 + OFF + SIDE + 0.7 * rag + rag + SIDE * OFF + 0.05);
const FLECKS = 0.75;

export function discAt(kind: Passage['kind'], ms: number, p: VortexParams = VORTEX_DEFAULTS): DiscLook {
  const rag = p.ragged;
  const top = BRIGHTEST * p.flash;
  if (kind === 'closing') {
    if (ms >= CLOSING.gone) return { ...CALM, mask: [-WHOLE, 0, 0, 0], surface: false, light: 0 };
    const spread = along(ms, CLOSING.swell, CLOSING.white);
    const torn = along(ms, CLOSING.tear, CLOSING.torn);
    const white = spread >= 1;
    return {
      ...CALM,
      mask: torn > 0 ? [filled(1 - torn, rag) - FLECKS * along(ms, CLOSING.torn, CLOSING.gone), 1, SIDE, rag] : [WHOLE, 0, 0, 0],
      rim: 0.09 * smooth(along(ms, CLOSING.rim, CLOSING.tear)),
      // (A glow, so its edge is soft, as ragged as the ripples it spreads over.)
      white: white ? [WHOLE, 0, 0] : [mix(-0.45, 1.5, spread ** 1.5), -1, 0.16],
      soft: 0.3,
      azure: 1,
      surface: !white,
      swell: smooth(along(ms, 0, CLOSING.white)),
      foam: spread > 0,
      light: torn > 0 ? top * (1 - smooth(torn)) : mix(1, top, smooth(spread)),
      pale: torn > 0 ? 1 : stepped(spread),
    };
  }
  if (ms >= OPENING.calm) return CALM;
  if (ms < OPENING.burst) {
    // The flecks take their time, then the sound's boom.
    const k = 0.3 * along(ms, OPENING.wisps, OPENING.flare) + 0.7 * along(ms, OPENING.flare, OPENING.white) ** 0.9;
    return {
      ...CALM,
      mask: ms <= OPENING.wisps ? [-WHOLE, 0, 0, 0] : ms >= OPENING.white ? [WHOLE, 0, 0, 0] : [filled(k, rag) - FLECKS * (1 - k), 1, SIDE, rag],
      white: [WHOLE, 0, 0],
      base: 1,
      surface: false,
      foam: true,
      light: top * smooth(along(ms, OPENING.wisps, OPENING.white)),
      pale: 1,
    };
  }
  // White, then foam with its pale hollows; white again as the vortex comes back into it, then the blue from the rim, the
  // white shrinking into the middle.
  const calm = along(ms, OPENING.flat, OPENING.calm);
  const back = smooth(along(ms, OPENING.flat - 350, OPENING.flat));
  const broken = smooth(along(ms, OPENING.burst, OPENING.full)) * (1 - back);
  return {
    ...CALM,
    white: [mix(mix(mix(1.2, 0.22, broken), 1.9, back), -0.3, calm ** 0.8), -1.15 * back, 0.75 - 0.4 * back],
    soft: calm > 0 ? 0.16 : 0.03,
    base: calm > 0 ? 0 : 1,
    surface: calm > 0,
    swell: 0.6 * (1 - calm),
    foam: true,
    light: mix(mix(top, 0.9 * top, along(ms, OPENING.full, OPENING.flat)), Math.min(1, 0.9 * top), smooth(calm)),
    pale: 1 - stepped(calm),
  };
}

/** The light of the white disc: nearly white, against the calm surface's blue (lib/horizonGlow.ts). */
export const WHITE_GLOW: Rgb01 = [0.88, 1, 1.1];
/** The disc's light at a moment, from the calm surface's own colour. */
export const glowOf = (look: DiscLook, calm: Rgb01): { color: Rgb01; level: number } => ({ color: calm.map((c, i) => mix(c, WHITE_GLOW[i]!, look.pale)) as Rgb01, level: look.light });

// ------------------------------------------------------------------------------------------ the plume

/** How far out the vortex is, m (0: in). */
export function reachAt(ms: number, p: VortexParams = VORTEX_DEFAULTS): number {
  if (ms <= OPENING.burst || ms >= OPENING.flat) return 0;
  if (ms < OPENING.full) return 0.96 * p.length * (1 - (1 - along(ms, OPENING.burst, OPENING.full)) ** 2.6);
  return p.length * mix(0.96, 1, along(ms, OPENING.full, OPENING.back)) * (1 - along(ms, OPENING.back, OPENING.flat) ** 1.6);
}

/**
 * How much smaller its billows are than they get: they grow and stream outwards from its tip as it comes at whoever looks,
 * and back in as it is drawn away.
 */
export const billowsAt = (ms: number) => 1 + 1.1 * (1 - along(ms, OPENING.burst, OPENING.back)) ** 1.6 + 0.7 * along(ms, OPENING.back, OPENING.flat) ** 1.4;

/** Its head's length, m: a round cap; then it narrows to the neck over NARROWS. */
export const CAP = 1.8;
export const NARROWS = 2.8;
/** Its radius `back` m behind its tip. */
export function radiusAt(back: number, p: VortexParams = VORTEX_DEFAULTS): number {
  if (back <= 0) return 0;
  if (back < CAP) return p.head * Math.sqrt(1 - (1 - back / CAP) ** 2);
  return mix(p.head, p.neck, smooth(clamp01((back - CAP) / NARROWS)));
}

/**
 * One opening's or closing's own look: its numbers, each a share of the tuned ones; the way its tip leans (m, right and up)
 * and how far round it twists (turns a metre); which side of the ring goes first (radians); the disc's middle for it (where
 * the last hole fills, or the first tears, in its radius) and how `long` that hole is (1 round, less longer); `seed`, its own
 * foam and billows, 0 to 1.
 */
export type Own = { params: VortexParams; lean: { x: number; y: number }; twist: number; side: number; middle: [number, number]; long: number; seed: number };
export function ownOf(at: number, p: VortexParams = VORTEX_DEFAULTS): Own {
  const random = seededRandom(Math.abs(Math.floor(Number.isFinite(at) ? at : 0)) % 2147483647, 811);
  const share = (by: number) => 1 + by * (2 * random() - 1);
  const seed = random();
  // (The left or the right first, more or less level, as in the show.)
  const side = (random() < 0.5 ? 0 : Math.PI) + 1.5 * (random() - 0.5) * (0.4 + 0.6 * random());
  const off = OFF * Math.sqrt(random());
  const about = 2 * Math.PI * random();
  // (It leans to either side, and up more than down: below is the ground.)
  const lean = { x: p.lean * (random() < 0.5 ? -1 : 1) * (0.15 + 0.85 * random()), y: p.lean * (random() - 0.12) };
  return {
    params: {
      ...p,
      length: p.length * share(0.14),
      head: p.head * share(0.1),
      neck: p.neck * share(0.16),
      lumps: p.lumps * share(0.3),
      lumpSize: p.lumpSize * share(0.35),
      churn: p.churn * share(0.4),
      foam: clamp01(p.foam + 0.14 * (2 * random() - 1)),
      blue: clamp01(p.blue + 0.16 * (2 * random() - 1)),
      spray: p.spray * share(0.45),
      ragged: p.ragged * share(0.35),
      patch: p.patch * share(0.4),
    },
    lean,
    twist: 0.16 * (2 * random() - 1),
    side,
    middle: [off * Math.cos(about), off * Math.sin(about)],
    long: 0.3 + 0.45 * random(),
    seed,
  };
}
/** The longest and the widest one may be: what its layer has room for. */
export const ROOMIEST = { length: 1.14, head: 1.1, neck: 1.16, lumps: 1.3 } as const;
/** Its middle `z` m out, from the gate's: how much of the lean. */
export const leant = (z: number, length: number) => (Math.max(0, z) / length) ** 1.4;

/** How much of its width kills (its edges are spray), and how much of his height he is caught by, m over his feet. */
const CORE = 0.85;
const BODY = [0.2, 1.65] as const;
/**
 * Whether the vortex has him: his feet at `at` (m: lib/character/ground.ts), the gate's middle `centre` m over the ground,
 * `ms` into its opening. In the ring itself too; not behind it.
 */
export function caught(at: { x: number; y: number; z: number }, centre: number, ms: number, { lean, params: p }: Pick<Own, 'lean' | 'params'>): boolean {
  const reach = reachAt(ms, p);
  if (reach <= 0 || at.z < -0.6 || at.z > reach - 0.2) return false;
  const k = leant(at.z, p.length);
  const middle = centre + k * lean.y;
  const near = Math.min(at.y + BODY[1], Math.max(at.y + BODY[0], middle));
  return Math.hypot(at.x - k * lean.x, near - middle) < CORE * Math.max(at.z < 0.5 ? p.neck : 0, radiusAt(reach - Math.max(0, at.z), p));
}

/** Where the wormhole opens, as its vortex meets it: the gravity (Earth's: 1), how dense the air is (Earth's: 1; none: 0), the wind across (m/s), under the sea. */
export type Medium = { gravity: number; air: number; wind: number; sea: boolean };
export const ROOM: Medium = { gravity: 1, air: 1, wind: 0, sea: false };
/** Under the sea it comes less far: the water holds it. */
export const SEA_LENGTH = 0.6;
export const inMedium = (p: VortexParams, m: Pick<Medium, 'sea'>): VortexParams => (m.sea ? { ...p, length: p.length * SEA_LENGTH } : p);
/** The last of the spray, or of the bubbles, ms from the opening. */
export const lastOf = (m: Pick<Medium, 'sea'>) => (m.sea ? 6200 : 4200);

/** The opening a scene shows the vortex of: when it began (server time), and whether the gate is clear (no iris in its way). */
export type Vortex = { at: number; clear: boolean };
/**
 * Whether the iris is out of the vortex's way, from what was seen of this opening so far: shut or moving at any moment of
 * it, nothing comes through (nor does it spring out of an iris that opens while it is out on the other side).
 */
export function clearOf(was: Vortex | null, gate: Pick<GateState, 'phase' | 'since' | 'iris'> | null): Vortex | null {
  const passage = passageOf(gate);
  if (!gate || passage?.kind !== 'opening') return null;
  const same = was?.at === passage.at ? was : null;
  const clear = (same?.clear ?? true) && (gate.phase !== 'opening' || !gate.iris || (!gate.iris.closed && gate.iris.movingUntil === null));
  return same && same.clear === clear ? same : { at: passage.at, clear };
}
