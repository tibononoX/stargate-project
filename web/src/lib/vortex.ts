// How the wormhole opens and closes (the owner's request, 2026-12-07; docs/REBUILD_PLAN.md "The wormhole opening and
// closing"), after the owner's clips of the show, in time with the live app's own sounds (gateOpen, gateClose), which are the
// show's: found in a clip, they say when each thing happens there, and so here.
// Opening: clusters of small flecks just inside the ring, with the sound's first boom; one side flares white, then the other,
// and they close in on the middle, torn at their edges; the whole disc white, with its second; the unstable vortex bursts out
// of it, stays out a moment, is drawn back in as the sound's highs are cut; the blue comes back from the rim as the white
// shrinks into the middle. Closing: the glow in the middle swells until the disc is all white; azure shows at the rim; it
// tears down the middle, one side goes, then the other; its last sparks, blue, fade. One moment in, everything else out: the
// disc's foam (FOAM_SHADER, drawn by lib/glHorizon.ts), the plume (lib/glVortex.ts), the light they give, whom the vortex
// catches. Pure, tested. Every number of it is tuned on the event horizon's page (src/tuner/HorizonTuner.tsx, /tools/horizon).
// Safe for photosensitive players: an opening is one rise of light and one fall, over half a second or so, never a flicker.
// No two are alike (the owner's request, 2026-12-07): each opening and each closing has its own look, `ownOf`, drawn from the
// moment it began, so every player sees the same one. Only its look: when things happen stays the sounds'.
// No splash is thrown off it, and it does not turn (the owner, 2026-12-07).
import { TIMINGS, seededRandom, type GateState } from '@stargate/shared';
import type { Rgb01 } from './horizonGlow.ts';

/** What the wormhole is doing, and since when (server time): opening, then open; or closing. */
export type Passage = { kind: 'opening' | 'closing'; at: number };

/** People step through from then on, and the vortex is back in: the server's, ms from the opening. */
export const OPEN_AT = TIMINGS.open + TIMINGS.kawoosh;

/** A gate's, or null when it has no wormhole. */
export function passageOf(gate: Pick<GateState, 'phase' | 'since'> | null): Passage | null {
  if (gate?.phase === 'opening') return { kind: 'opening', at: gate.since };
  if (gate?.phase === 'open') return { kind: 'opening', at: gate.since - OPEN_AT };
  if (gate?.phase === 'closing') return { kind: 'closing', at: gate.since };
  return null;
}

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const mix = (a: number, b: number, k: number) => a + (b - a) * k;
const smooth = (k: number) => k * k * (3 - 2 * k);
/** How far `ms` is from `from` to `to`, 0 to 1. */
const along = (ms: number, from: number, to: number) => (to <= from ? Number(ms >= to) : clamp01((ms - from) / (to - from)));

// ------------------------------------------------------------------------------------------ the tunable numbers

export const VORTEX_DEFAULTS = {
  // When, ms from the gate's opening (the gateOpen sound).
  flecksAt: 520,
  flareAt: 780,
  whiteAt: 1200,
  burstAt: 1380,
  fullAt: 2080,
  backAt: 2600,
  flatAt: 3300,
  calmAt: 3650,
  // From its closing (the gateClose sound).
  swellAt: 850,
  paleAt: 1720,
  rimAt: 1950,
  tearAt: 2200,
  tornAt: 2720,
  goneAt: 2900,
  // The disc.
  ragged: 0.42,
  patch: 3.2,
  flecks: 1,
  fringe: 1,
  sides: 0.6,
  lag: 0.17,
  flash: 1,
  // The vortex's shape.
  length: 5.2,
  head: 1.95,
  neck: 1.45,
  lean: 0.5,
  lumps: 0.5,
  lumpSize: 1.5,
  detail: 0.44,
  uneven: 0,
  tongues: 0,
  thin: 0,
  // How it moves.
  churn: 1,
  stream: 0,
  twist: 0,
  unique: 1,
  // Its tones.
  shade: 0.55,
  crest: 0.9,
  speckle: 0.85,
  grain: 2.6,
  streaks: 0,
  rimLight: 0.55,
  torn: 0,
  foam: 0.53,
  blue: 0.18,
  dark: 0.6,
  spray: 0,
};
export type VortexParams = typeof VORTEX_DEFAULTS;

type Key = keyof VortexParams;
export const VORTEX_GROUPS = ['When it opens', 'When it closes', 'Forming and closing', "The vortex's shape", 'How the vortex moves', "The vortex's tones"] as const;
export type VortexSlider = { key: Key; group: (typeof VORTEX_GROUPS)[number]; label: string; min: number; max: number; step: number; hint: string };
const opens = (key: Key, label: string, hint = ''): VortexSlider => ({ key, group: 'When it opens', label: `${label} (ms)`, min: 0, max: 4600, step: 10, hint });
const closes = (key: Key, label: string, hint = ''): VortexSlider => ({ key, group: 'When it closes', label: `${label} (ms)`, min: 0, max: 3400, step: 10, hint });
const of = (group: VortexSlider['group'], rows: [Key, string, number, number, number, string][]): VortexSlider[] => rows.map(([key, label, min, max, step, hint]) => ({ key, group, label, min, max, step, hint }));
export const VORTEX_SLIDERS: VortexSlider[] = [
  opens('flecksAt', 'First flecks', "the sound's first boom is at 540"),
  opens('flareAt', 'The sides flare', 'the white starts to close in'),
  opens('whiteAt', 'All white', "the sound's second boom is at 1250"),
  opens('burstAt', 'The vortex comes out'),
  opens('fullAt', 'Fully out'),
  opens('backAt', 'It starts back'),
  opens('flatAt', 'Back in', `the sound is cut at 3300; in the game people step through from ${OPEN_AT} on, whatever is set here`),
  opens('calmAt', 'The surface is calm'),
  closes('swellAt', 'The glow swells', "the sound's rumble starts at 700"),
  closes('paleAt', 'All white'),
  closes('rimAt', 'Azure at the rim'),
  closes('tearAt', 'It tears'),
  closes('tornAt', 'Only sparks are left', 'the sound is cut at 2650'),
  closes('goneAt', 'Nothing is left', `in the game never after ${TIMINGS.close}: the gate resets then`),
  ...of('Forming and closing', [
    ['ragged', 'Torn edges', 0.05, 0.9, 0.01, 'how ragged the white is as it closes in, and as it tears'],
    ['patch', 'Foam scale', 1, 8, 0.1, 'higher: smaller pieces'],
    ['flecks', 'Flecks', 0, 2, 0.05, 'the small sparks before it, and left behind'],
    ['fringe', 'Light at its edges', 0, 1.2, 0.05, 'the halo round the white, azure as it closes'],
    ['sides', 'From the sides', 0, 1, 0.01, '0: from all round the ring; 1: from its left and right, as in the clips'],
    ['lag', 'One side first', 0, 0.6, 0.01, 'how far ahead of the other'],
    ['flash', 'Light on the land', 0.3, 1, 0.01, 'how bright it shines on what is round it at its whitest'],
  ]),
  ...of("The vortex's shape", [
    ['length', 'Length (m)', 2, 8, 0.1, 'how far out of the gate it comes; it kills as far'],
    ['head', 'Head (m)', 0.8, 2.6, 0.05, "its head's radius (the event horizon's: 2.6)"],
    ['neck', 'Neck (m)', 0.5, 2.5, 0.05, 'its radius where it leaves the gate'],
    ['lean', 'Lean (m)', 0, 1.2, 0.05, 'how far aside its head may go'],
    ['lumps', 'Billows', 0, 1.4, 0.01, 'how deep they are'],
    ['lumpSize', 'Billow size (m)', 0.6, 4, 0.05, 'the biggest of them'],
    ['detail', 'Small billows', 0, 0.7, 0.01, 'how much of the small ones lies on the big ones'],
    ['uneven', 'Uneven', 0, 2, 0.05, 'it swells out more on some sides'],
    ['tongues', 'Tongues', 0, 1.5, 0.01, 'thrown out round its head'],
    ['thin', 'Thin tongues', 0, 1, 0.01, '0: broad, 1: sharp'],
  ]),
  ...of('How the vortex moves', [
    ['churn', 'Churning', 0, 3, 0.05, 'how fast its billows change'],
    ['stream', 'Streaming', 0, 1.5, 0.05, 'its billows grow outwards from its middle as it comes, and back in as it goes'],
    ['twist', 'Turning', 0, 1, 0.01, '0: it does not turn'],
    ['unique', 'Each one different', 0, 1.5, 0.05, 'how much one opening differs from the next in shape; their foam always does'],
  ]),
  ...of("The vortex's tones", [
    ['shade', 'Light and shade', 0, 1.5, 0.01, 'by how each part faces the light: its volume'],
    ['crest', 'White on the billows', 0, 1.5, 0.01, 'the creases between them blue'],
    ['speckle', 'Speckle', 0, 1.5, 0.01, 'small pieces of foam over it'],
    ['grain', 'Speckle scale', 0.8, 8, 0.1, 'higher: smaller'],
    ['streaks', 'Streaks', 0, 1, 0.01, 'the speckle drawn out from its middle'],
    ['rimLight', 'Bright edges', 0, 1.2, 0.01, 'the white disc behind it, through its thin edges'],
    ['torn', 'Frayed edges', 0, 1, 0.01, 'its outline torn'],
    ['foam', 'White', 0, 1.2, 0.01, 'how much of it is white'],
    ['blue', 'Deep blue', 0, 1, 0.01, 'how much of it is in the deepest blue'],
    ['dark', 'How deep', 0, 1, 0.01, 'how dark that blue is'],
    ['spray', 'Splashes', 0, 1, 0.02, '0: none thrown off it (the bubbles under the sea are always there)'],
  ]),
];

/** The vortex's looks so far (2026-12-07), to start from in the tool: what differs from the first one, which is the default. */
export const VORTEX_TRIES: { name: string; look: Partial<VortexParams> }[] = [
  { name: 'First', look: {} },
  { name: 'Second', look: { tongues: 0.7, shade: 0.42, crest: 0.85, speckle: 0.8, streaks: 1, rimLight: 0.4, torn: 0.3, foam: 0.44, blue: 0.25 } },
  { name: 'Third', look: { lumps: 0.85, tongues: 0.35, thin: 0.6, shade: 0.85, crest: 0.75, speckle: 0.55, streaks: 1, rimLight: 0.4, torn: 0.3, foam: 0.5, blue: 0.5 } },
  { name: 'Fourth', look: { lumps: 0.8, lumpSize: 1.9, churn: 1.3, uneven: 1, shade: 0.85, crest: 0.75, speckle: 0.55, streaks: 1, rimLight: 0.4, torn: 0.3, foam: 0.6, blue: 0.4, dark: 0.35 } },
  { name: 'Last', look: { lumps: 0.8, lumpSize: 1.9, detail: 0.38, churn: 1.3, uneven: 1, stream: 1, shade: 0.85, crest: 0.75, speckle: 0.55, grain: 2.1, rimLight: 0.5, torn: 0.8, foam: 0.52, blue: 0.47, dark: 0.55 } },
];
const SIZES: Key[] = ['length', 'head', 'neck', 'lean', 'unique'];
/** What a look sets: the vortex's own numbers, but for its size (the disc and the timings stay as tuned). */
export const TRY_KEYS: Key[] = VORTEX_SLIDERS.filter((s) => VORTEX_GROUPS.indexOf(s.group) >= 3 && !SIZES.includes(s.key)).map((s) => s.key);
export const tried = (now: VortexParams, look: Partial<VortexParams>): VortexParams => ({ ...now, ...(Object.fromEntries(TRY_KEYS.map((k) => [k, look[k] ?? VORTEX_DEFAULTS[k]])) as Partial<VortexParams>) });

// ------------------------------------------------------------------------------------------ the disc

/**
 * The disc's foam at a moment, as FOAM_SHADER takes it. `mask`: where there is any, at `r` from its middle and `side` of it:
 * where x + y·r + z·side + noise·w is over 0; `rim`, how far it has drawn back from the ring; `white`: which of it is white,
 * the same way (x + y·r + noise·z), its edge `soft`; `base`, what is not is a pale blue, 0 (none: the surface shows) to 1;
 * `azure`, the blue of the light round it. `surface`: whether the event horizon itself shows under it, its own glow swollen
 * by `swell`. `light`: what the disc gives off, against the calm surface's 1; `pale`: how white that light is.
 */
export type DiscLook = { mask: [number, number, number, number]; rim: number; white: [number, number, number]; soft: number; base: number; azure: number; surface: boolean; swell: number; foam: boolean; light: number; pale: number };

const WHOLE = 4;
const CALM: DiscLook = { mask: [WHOLE, 0, 0, 0], rim: 0, white: [-WHOLE, 0, 0], soft: 0.03, base: 0, azure: 0, surface: true, swell: 0, foam: false, light: 1, pale: 0 };
/** The light at its whitest, against the calm surface's (lib/horizonGlow.ts FLICKER_MAX). */
const BRIGHTEST = 1.45;
/** The light's colour changes in a few steps (each draws the scene's page again). */
const stepped = (k: number) => Math.round(4 * k) / 4;

/** How far from the disc's middle the hole may be that fills last, or tears first, in its radius. */
const OFF = 0.18;
/** The mask's first number from nothing (0) to the whole disc (1), the rim first; under 0, its flecks go too. */
const filled = (k: number, { ragged: rag, lag }: VortexParams) => -(1 + OFF + lag + 0.7 * rag) + k * (1 + OFF + lag + 1.7 * rag + lag * OFF + 0.05);
const FLECKS = 0.75;

export function discAt(kind: Passage['kind'], ms: number, p: VortexParams = VORTEX_DEFAULTS): DiscLook {
  const top = BRIGHTEST * p.flash;
  if (kind === 'closing') {
    if (ms >= p.goneAt) return { ...CALM, mask: [-WHOLE, 0, 0, 0], surface: false, light: 0 };
    const spread = along(ms, p.swellAt, p.paleAt);
    const torn = along(ms, p.tearAt, p.tornAt);
    const white = spread >= 1;
    return {
      ...CALM,
      mask: torn > 0 ? [filled(1 - torn, p) - FLECKS * along(ms, p.tornAt, p.goneAt), 1, p.lag, p.ragged] : [WHOLE, 0, 0, 0],
      rim: 0.09 * smooth(along(ms, p.rimAt, p.tearAt)),
      // (A glow, so its edge is soft, as ragged as the ripples it spreads over.)
      white: white ? [WHOLE, 0, 0] : [mix(-0.45, 1.5, spread ** 1.5), -1, 0.16],
      soft: 0.3,
      azure: 1,
      surface: !white,
      swell: smooth(along(ms, 0.5 * p.swellAt, p.paleAt)),
      foam: spread > 0,
      light: torn > 0 ? top * (1 - smooth(torn)) : mix(1, top, smooth(spread)),
      pale: torn > 0 ? 1 : stepped(spread),
    };
  }
  if (ms >= p.calmAt) return CALM;
  if (ms < p.whiteAt) {
    // The flecks take their time, then the sides flare.
    const k = 0.3 * along(ms, p.flecksAt, p.flareAt) + 0.7 * along(ms, p.flareAt, p.whiteAt) ** 0.9;
    return {
      ...CALM,
      mask: ms <= p.flecksAt ? [-WHOLE, 0, 0, 0] : [filled(k, p) - FLECKS * (1 - k), 1, p.lag, p.ragged],
      white: [WHOLE, 0, 0],
      base: 1,
      surface: false,
      foam: true,
      light: top * smooth(along(ms, p.flecksAt, p.whiteAt)),
      pale: 1,
    };
  }
  // White, then foam with its pale hollows; white again as the vortex comes back into it, then the blue from the rim, the
  // white shrinking into the middle.
  const calm = along(ms, p.flatAt, p.calmAt);
  const back = smooth(along(ms, p.flatAt - 350, p.flatAt));
  const broken = smooth(along(ms, p.burstAt, p.fullAt)) * (1 - back);
  return {
    ...CALM,
    white: [mix(mix(mix(1.2, 0.22, broken), 1.9, back), -0.3, calm ** 0.8), -1.15 * back, 0.75 - 0.4 * back],
    soft: calm > 0 ? 0.16 : 0.03,
    base: calm > 0 ? 0 : 1,
    surface: calm > 0,
    swell: 0.6 * (1 - calm),
    foam: true,
    light: mix(mix(top, 0.9 * top, along(ms, p.fullAt, p.flatAt)), Math.min(1, 0.9 * top), smooth(calm)),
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
  if (ms <= p.burstAt || ms >= p.flatAt) return 0;
  if (ms < p.fullAt) return 0.96 * p.length * (1 - (1 - along(ms, p.burstAt, p.fullAt)) ** 2.6);
  return p.length * mix(0.96, 1, along(ms, p.fullAt, p.backAt)) * (1 - along(ms, p.backAt, p.flatAt) ** 1.6);
}

/** How much smaller its billows are than they get, where they stream outwards from its tip as it comes, and back as it goes. */
export const billowsAt = (ms: number, p: VortexParams = VORTEX_DEFAULTS) => 1 + p.stream * (1.1 * (1 - along(ms, p.burstAt, p.backAt)) ** 1.6 + 0.7 * along(ms, p.backAt, p.flatAt) ** 1.4);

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
  const swing = () => p.unique * (2 * random() - 1);
  const share = (by: number) => 1 + by * swing();
  const seed = random();
  // (The left or the right first, more or less level, as in the show.)
  const side = (random() < 0.5 ? 0 : Math.PI) + 0.75 * swing();
  const off = Math.min(1, p.unique) * OFF * Math.sqrt(random());
  const about = 2 * Math.PI * random();
  // (It leans to either side, and up more than down: below is the ground.)
  const lean = { x: p.lean * (random() < 0.5 ? -1 : 1) * (0.15 + 0.85 * random()), y: p.lean * (random() - 0.12) };
  return {
    params: {
      ...p,
      length: p.length * share(0.09),
      head: p.head * share(0.07),
      neck: p.neck * share(0.1),
      lumps: p.lumps * share(0.2),
      lumpSize: p.lumpSize * share(0.22),
      churn: p.churn * share(0.25),
      foam: Math.max(0, p.foam + 0.09 * swing()),
      blue: clamp01(p.blue + 0.1 * swing()),
      ragged: p.ragged * share(0.22),
      patch: p.patch * share(0.25),
    },
    lean,
    twist: p.twist * (2 * random() - 1),
    side,
    middle: [off * Math.cos(about), off * Math.sin(about)],
    long: Math.min(1, Math.max(0.2, 1 - p.sides * (1 + 0.3 * swing()))),
    seed,
  };
}
/** The longest and the widest one may be: what its layer has room for. */
export const ROOMIEST = { length: 1.14, head: 1.11, neck: 1.15, lumps: 1.3 } as const;
/** Its middle `z` m out, from the gate's: how much of the lean. */
export const leant = (z: number, length: number) => (Math.max(0, z) / length) ** 1.4;

/** How much of its width kills (its edges are foam), and how much of his height he is caught by, m over his feet. */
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
/** The last of it, or of its bubbles, ms from the opening. */
export const lastOf = (m: Pick<Medium, 'sea'>, p: VortexParams = VORTEX_DEFAULTS) => p.flatAt + (m.sea ? 2900 : p.spray > 0 ? 900 : 0);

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
