// How the wormhole opens and closes (the owner's request, 2026-12-07; docs/REBUILD_PLAN.md "The wormhole opening and
// closing"), after the owner's clips of the show, in time with the live app's own sounds (gateOpen, gateClose): they are the
// show's, found in those clips to the sample, so `WHEN` is when each thing happens there.
// Opening: clusters of small flecks just inside the ring, with the sound's first boom; one side flares white, then the other,
// and they close in on the middle, torn at their edges; the whole disc white; it fades from the rim to the middle, and with the second boom what is left
// of the white there bursts out, the unstable vortex, a round tufted burst of bubbles coming over one another, white above and pale blue below; it passes the ring in
// half a second, stays out a moment, the disc behind it all flakes; it is drawn back in and dissolves into them; the blue comes
// in from the rim, and the last flakes are the calm surface's glints: it is the surface's own shader, deep in froth.
// Closing: its glints gather in the middle, in arcs, the light there bursts and its white runs out to the ring over a crinkling,
// paling blue (`whitenAt`); all white, it tears, one side goes, then the other; its last sparks fade. One moment in, everything else out: the disc's foam (FOAM_SHADER, drawn by lib/glHorizon.ts), the
// vortex (lib/glVortex.ts), the light they give, whom the vortex catches. Pure, tested.
// Safe for photosensitive players: an opening is one rise of light and one fall, a closing too, over some tenths of a second
// each, never a flicker.
// No two are alike (the owner's request, 2026-12-07): each opening and each closing has its own look, `ownOf`, drawn from the
// moment it began, so every player sees the same one. Only its look: when things happen stays the sounds'.
// No splash is thrown off it, and it does not turn (the owner, 2026-12-07). What is left to tune is a few numbers a phase (the owner:
// more were confusing) and when each thing happens, on the event horizon's page (src/tuner/HorizonTuner.tsx, /tools/horizon).
import { TIMINGS, seededRandom, type GateState } from '@stargate/shared';
import kept from '../defaults/horizon.ts';
import type { Rgb01 } from './horizonGlow.ts';
import { saved } from './saved.ts';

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

// ------------------------------------------------------------------------------------------ when, and what is tuned

/**
 * When each thing happens, ms from the gate's opening, and from its closing (the gateClose sound). All set by the owner along
 * the gateOpen sound (`sound`; 2026-12-07, in the tool), which booms 0.55 s in, again at 1.25, and swells from 2.55: the first
 * flecks just before it, the white over them, the vortex out, sucked back in. Nothing shows until the first flecks: the pages
 * have the sound ready meanwhile (TIMINGS.openSound).
 */
const SOUND = TIMINGS.openSound;
/** The gate's sound always comes when the server has it: the rest round it, none of it before the gate opens or after it has closed. */
export const inStep = (opens: Opens, shuts: Shuts): { opens: Opens; shuts: Shuts } => ({
  opens: Object.fromEntries(Object.entries(opens).map(([k, ms]) => [k, Math.max(0, ms - opens.sound + SOUND)])) as Opens,
  shuts: Object.fromEntries(Object.entries(shuts).map(([k, ms]) => [k, Math.min(ms, TIMINGS.close)])) as Shuts,
});
const OPENS = {
  flecks: SOUND - 230,
  sound: SOUND,
  flare: SOUND + 440,
  white: SOUND + 950,
  burst: SOUND + 1230,
  full: SOUND + 1820,
  back: SOUND + 2400,
  flat: SOUND + 3190,
  clear: SOUND + 5530,
  calm: SOUND + 6710,
};
const CLOSES = { pale: 10, white: 2140, tear: 2160, torn: 2610, gone: TIMINGS.close };
export type Opens = typeof OPENS;
export type Shuts = typeof CLOSES;
export const { opens: WHEN_DEFAULTS, shuts: SHUTS_DEFAULTS } = inStep(saved(OPENS, kept.opens), saved(CLOSES, kept.shuts));
export const WHEN: Readonly<Opens> = { ...WHEN_DEFAULTS };
export const SHUTS: Readonly<Shuts> = { ...SHUTS_DEFAULTS };
/** They are moved by hand in the event horizon's tool (src/tuner/HorizonTuner.tsx), never by the game. */
export function moveMoments(opens: Opens, shuts: Shuts) {
  Object.assign(WHEN, opens);
  Object.assign(SHUTS, shuts);
}

/** The owner's settings (2026-12-07), by the opening's phases, then the closing's (`shut`...): what each is, VORTEX_SLIDERS says. */
export const VORTEX_DEFAULTS = saved({
  flecks: 1.55, fleckSize: 1, gather: 1.26, gatherRush: 1.9, fleckFront: 1.08, fleckSides: 0.58, twinkle: 1.8,
  glow: 0.8, softEdge: 0.01, torn: 0.33, pieces: 0.95, sides: 0.21, lead: 0, rush: 0.9,
  white: 1, whiteLeft: 0.69, whole: 0, breaks: 2.7,
  size: 0.96, billows: 0.12, streaks: 1, blue: 0.44, frayed: 0.02, edge: 0.07, merge: 0.85, patches: 1, detail: 1, sparkle: 1, fineness: 1.3, flow: 1,
  length: 1, widthBurst: 0.36, widthOut: 1, widthBack: 1, widthIn: 0.65, neck: 1, baseWide: 0.6, baseLong: 1.1, baseCurve: 2, baseBlend: 0.5,
  bodyBulge: 0.7, bodyCover: 0.8, bodySize: 1, bodyBase: 0.7, bodySpeed: 1,
  headLong: 1.1, uneven: 0.35, foamDepth: 0.85, foamSize: 1, foamBlue: 1.05, foamLight: 0.75, foamRun: 0.6, foamSteel: 0.8, foamTop: 1, foamSoft: 0.9, foamFront: 0, spray: 0.45, sprayThick: 0.6, sprayFine: 1,
  crests: 0, crestsSize: 1, crestsLean: -0.3, crestsTorn: 0.6, crestsEnd: 1,
  spiky: 0, spikySharp: 0, spikySize: 1, spikyLean: 0.25, spikyDown: 0.4, spikyTorn: 0.6, spikyWhen: 0.35, spikyVaries: 1,
  behindWater: 1, behindMist: 0.6, behindSpread: 0.3, deepShows: 0, deepBare: 0, deepCalms: -0.12, deepCalm: 0.9, bend: 0.6, bendCurve: 2, bendSpring: 1, rippleHigh: 1, spiral: 1, spiralWater: 1, spiralTwist: 1.4, spiralWhip: 0.5, spiralGlints: 1, spiralLasts: 1.2, spiralSpin: 1,
  behind: 0.47, behindFlecks: 1.4, behindDense: 0.76, behindRim: 0.9, behindFleckSize: 0.9, behindBlend: 0.87, fabric: 0.7, stirs: 0.15, behindTwinkle: 2.9,
  agitation: 1.42, toRim: 0.22, fills: 1.3,
  waves: 0.4, waveWidth: 1.9, waveRings: 2.2, waveRough: 1.4, fineWaves: 0.4, waveStart: -380, waveSpeed: 1.1, waveLasts: 5.6, waveBack: 0.1,
  afterglow: 0.76, settle: 0.45,
  flakes: 1.8, flakeEdge: 0.2, milk: 1.06, boil: 2.6,
  motion: 0, haze: 0,
  shutWhite: 1, shutLight: 0.46, shutBloom: 1.1, shutGlints: 0.15, shutCrinkles: 0.05, shutSoft: 0.59, shutUneven: 0.75, shutHolds: 0.62, shutBurst: 0.3, shutSpread: 2.75, shutRipples: 1.2,
  shutTorn: 0.85, shutPieces: 1, shutEdge: 0.04, shutHalo: 1, shutBlue: 0.16, shutSides: 0.18, shutLead: 0.24, shutTear: 0.9, shutChurn: 3.4,
  shutFlecks: 1.05, shutFleckSize: 1.1, shutReach: 0.75, shutTwinkle: 2.5,
}, kept.vortex);
export type VortexParams = typeof VORTEX_DEFAULTS;
/** What the disc's look at each moment is made of (discAt). */
export type Forming = Pick<VortexParams, 'white' | 'whiteLeft' | 'whole' | 'breaks' | 'torn' | 'lead' | 'softEdge' | 'rush' | 'behind' | 'agitation' | 'toRim' | 'fills' | 'afterglow' | 'settle' | 'shutWhite' | 'shutLight' | 'shutHolds' | 'shutTorn' | 'shutEdge' | 'shutLead' | 'shutTear' | 'shutReach'>;
/** How it turns white as it closes (whitenAt). */
type Whitening = Pick<VortexParams, 'shutGlints' | 'shutCrinkles' | 'shutSoft' | 'shutUneven' | 'shutHolds' | 'shutBurst' | 'shutSpread' | 'shutRipples'>;
/** The tool's sliders (src/tuner/HorizonTuner.tsx): a phase's, in order (the owner's request), how it looks and how it behaves. */
export const PHASES = {
  opening: ['Flecks', 'Flare', 'White disc', 'Kawoosh', 'Its length and width', 'Bubbles on its body', 'Foam and spray', 'Spikes on its sides', 'Supergate spikes', 'Behind the kawoosh', 'Bending', 'Sucked back in', 'Wave', 'Settling', 'Flakes on the disc', 'Blur'],
  closing: ['Turns white', 'Tears', 'Last sparks'],
} as const;
export type Phase = (typeof PHASES)[Passage['kind']][number];
export type VortexSlider = { key: keyof VortexParams; label: string; min: number; max: number; step: number; hint: string };
export const VORTEX_SLIDERS: Record<Phase, { looks: VortexSlider[]; behaves: VortexSlider[] }> = {
  Flecks: {
    looks: [
      { key: 'flecks', label: 'How many', min: 0, max: 2, step: 0.05, hint: 'the most there are of the small sparks' },
      { key: 'fleckSize', label: 'Size', min: 0.4, max: 2.5, step: 0.05, hint: 'left: big, right: small' },
    ],
    behaves: [
      { key: 'gather', label: 'To the centre', min: 0.02, max: 1.5, step: 0.01, hint: 'how long they take from the ring to the centre (1: until the flare)' },
      { key: 'gatherRush', label: 'Rush', min: 0.25, max: 4, step: 0.05, hint: 'left: fast at first, 1: evenly, right: fast at the end' },
      { key: 'fleckFront', label: 'Front', min: 0.05, max: 1.5, step: 0.01, hint: 'left: all of them behind a sharp front, right: more and more behind it' },
      { key: 'fleckSides', label: 'From the sides', min: 0, max: 0.9, step: 0.01, hint: 'left: from all round the ring, right: from two sides' },
      { key: 'twinkle', label: 'Twinkle', min: 0, max: 4, step: 0.1, hint: 'how fast they come and go' },
    ],
  },
  Flare: {
    looks: [
      { key: 'glow', label: 'Glow', min: 0, max: 2, step: 0.02, hint: 'the soft light ahead of the white' },
      { key: 'softEdge', label: 'Soft edge', min: 0.01, max: 0.6, step: 0.01, hint: 'left: cut out, right: melting in' },
      { key: 'torn', label: 'Torn', min: 0, max: 0.9, step: 0.01, hint: 'left: a smooth front, right: ragged' },
      { key: 'pieces', label: 'Pieces', min: 0.3, max: 3, step: 0.05, hint: 'left: big, right: fine' },
    ],
    behaves: [
      { key: 'sides', label: 'From the sides', min: 0, max: 0.9, step: 0.01, hint: 'left: from all round the ring, right: from two sides' },
      { key: 'lead', label: 'One side first', min: 0, max: 0.8, step: 0.01, hint: 'how far one side is ahead of the other' },
      { key: 'rush', label: 'Rush', min: 0.3, max: 3, step: 0.05, hint: 'left: fast at first, right: fast at the end' },
    ],
  },
  'White disc': {
    looks: [
      { key: 'white', label: 'Whiteness', min: 0, max: 1, step: 0.01, hint: 'left: pale blue, right: pure white' },
    ],
    behaves: [
      { key: 'breaks', label: 'Breaks up', min: 0.2, max: 3, step: 0.05, hint: 'left: suddenly, right: slowly, then fast' },
    ],
  },
  Kawoosh: {
    looks: [
      { key: 'size', label: 'Size', min: 0.4, max: 1.2, step: 0.01, hint: 'the biggest it gets' },
      { key: 'billows', label: 'Bubbles', min: 0, max: 1, step: 0.01, hint: 'how far they stand out over one another' },
      { key: 'streaks', label: 'Streaks', min: 0, max: 1, step: 0.01, hint: 'on its sides, the way it flows; patches on its front' },
      { key: 'blue', label: 'Colour', min: 0, max: 1, step: 0.01, hint: 'left: whiter, right: bluer' },
      { key: 'frayed', label: 'Edge', min: 0, max: 1, step: 0.01, hint: 'left: clean, right: frayed' },
      { key: 'edge', label: 'Edge blur', min: 0, max: 1, step: 0.01, hint: 'its outline only, its inside stays crisp' },
      { key: 'merge', label: 'Merged', min: 0, max: 1, step: 0.01, hint: 'left: each bubble on its own, right: one mass, only its outline bumpy' },
      { key: 'patches', label: 'Patches', min: 0.3, max: 3, step: 0.05, hint: 'the shades that run over the merged bubbles: left big, right small' },
      { key: 'detail', label: 'Detail', min: 0, max: 2, step: 0.05, hint: 'its fine water: left flat shades, right frothy at every size' },
      { key: 'sparkle', label: 'Glints', min: 0, max: 2.5, step: 0.05, hint: 'the light caught by its small waves, as on the open surface' },
      { key: 'fineness', label: 'Fineness', min: 0.3, max: 3, step: 0.05, hint: 'how small its waves and glints are: left big, right small' },
    ],
    behaves: [{ key: 'flow', label: 'Flow', min: 0, max: 3, step: 0.05, hint: 'how fast those shades run over it' }],
  },
  'Its length and width': {
    looks: [
      { key: 'length', label: 'Length', min: 0.3, max: 2, step: 0.01, hint: 'how far out it comes (1: some 5 m)' },
      { key: 'neck', label: 'Behind its head', min: 0.4, max: 1.5, step: 0.01, hint: 'how wide the column it comes on is: left thin, right as wide as its head' },
      { key: 'headLong', label: 'Head: pointed', min: 0.6, max: 3, step: 0.05, hint: 'left: a round ball, right: tapering to its tip' },
      { key: 'uneven', label: 'Uneven', min: 0, max: 2, step: 0.05, hint: 'left: an even column, right: swollen here, narrower there' },
      { key: 'baseWide', label: 'Base: width', min: 0, max: 1.2, step: 0.01, hint: 'where it leaves the event horizon: 0 as thin as the column, 1 up to the ring, more: spilling over it' },
      { key: 'baseLong', label: 'Base: how far out', min: 0.05, max: 4, step: 0.05, hint: 'how far from the ring it goes on widening into the event horizon (m)' },
      { key: 'baseCurve', label: 'Base: curve', min: 1, max: 5, step: 0.05, hint: 'left: a straight cone, right: flat on the event horizon, then up at once' },
      { key: 'baseBlend', label: 'Base: melts in', min: 0, max: 1, step: 0.01, hint: 'left: a clean edge, right: it breaks up into the event horizon’s own flakes' },
    ],
    behaves: [
      { key: 'widthBurst', label: 'Width: bursting out', min: 0.05, max: 1.5, step: 0.01, hint: 'at the Burst marker (1: its full size)' },
      { key: 'widthOut', label: 'Width: all out', min: 0.3, max: 1.5, step: 0.01, hint: 'at the All out marker' },
      { key: 'widthBack', label: 'Width: drawn back', min: 0.3, max: 1.5, step: 0.01, hint: 'at the Drawn back marker' },
      { key: 'widthIn', label: 'Width: back in', min: 0.05, max: 1.5, step: 0.01, hint: 'as the last of it goes in, at the Back in marker' },
    ],
  },
  'Bubbles on its body': {
    looks: [
      { key: 'bodyBulge', label: 'Intensity', min: 0, max: 2, step: 0.01, hint: 'how far they swell out of the column behind its head (0: none)' },
      { key: 'bodyCover', label: 'How many', min: 0, max: 1, step: 0.01, hint: 'left: one here and there, right: all over it' },
      { key: 'bodySize', label: 'Size', min: 0.4, max: 2, step: 0.01, hint: 'left: small, right: as big as on its head, or bigger' },
      { key: 'bodyBase', label: 'Down to the base', min: 0, max: 1, step: 0.01, hint: 'left: only behind its head, right: as strong down to the event horizon' },
    ],
    behaves: [{ key: 'bodySpeed', label: 'Boil', min: 0.1, max: 4, step: 0.05, hint: 'how fast they come up and sink back' }],
  },
  'Foam and spray': {
    looks: [
      { key: 'foamDepth', label: 'Depth', min: 0, max: 1, step: 0.01, hint: 'in 3D: left white all over, right white billows with the dark between them' },
      { key: 'foamSize', label: 'Billows', min: 0.3, max: 3, step: 0.05, hint: 'left: big, right: small' },
      { key: 'foamBlue', label: 'How dark', min: 0, max: 2, step: 0.01, hint: 'how much of it is the dark between the white' },
      { key: 'foamSteel', label: 'Colour', min: 0, max: 1, step: 0.01, hint: 'left: bright blue, right: steel grey, as in the show' },
      { key: 'foamTop', label: 'Pale on top', min: 0, max: 2, step: 0.01, hint: 'left: the same all round, right: pale on top and at its front, dark below' },
      { key: 'foamSoft', label: 'Soft', min: 0, max: 1, step: 0.01, hint: 'left: crisp, strong shades, right: soft as a cloud' },
      { key: 'foamFront', label: 'In the 2D game too', min: 0, max: 1, step: 0.01, hint: 'left: only in 3D, right: the 2D game’s kawoosh has this look as well' },
      { key: 'foamLight', label: 'Relief', min: 0, max: 1.5, step: 0.01, hint: 'how much the top of each billow is paler than its underside' },
      { key: 'spray', label: 'Spray', min: 0, max: 1.2, step: 0.01, hint: 'in 3D: how far its edges fray into wisps (m; 0: clean)' },
      { key: 'sprayThick', label: 'Spray: thick', min: 0, max: 1, step: 0.01, hint: 'left: a few wisps, right: a dense fringe' },
      { key: 'sprayFine', label: 'Spray: fine', min: 0.3, max: 3, step: 0.05, hint: 'left: broad tufts, right: fine ones' },
    ],
    behaves: [{ key: 'foamRun', label: 'Runs', min: 0, max: 2, step: 0.05, hint: 'how fast the billows run along it' }],
  },
  'Spikes on its sides': {
    looks: [
      { key: 'crests', label: 'Spikiness', min: 0, max: 1.5, step: 0.01, hint: 'in 3D: how far crests of foam are thrown up along its body (m; 0: none)' },
      { key: 'crestsSize', label: 'How close', min: 0.4, max: 3, step: 0.05, hint: 'left: a few broad ones, right: many small ones' },
      { key: 'crestsTorn', label: 'Ragged', min: 0, max: 1, step: 0.01, hint: 'how much they fray towards their tips' },
      { key: 'crestsLean', label: 'Lean', min: -2, max: 2, step: 0.05, hint: 'left: swept back towards the gate, 0: straight out, right: facing forward' },
      { key: 'crestsEnd', label: 'How far up', min: 0.2, max: 1, step: 0.01, hint: 'where along the column they end: left close to the gate, right all the way to its head' },
    ],
    behaves: [],
  },
  'Supergate spikes': {
    looks: [
      { key: 'spiky', label: 'Spikiness', min: 0, max: 2, step: 0.01, hint: 'in 3D: 0 as a Stargate’s, more: its front torn and thrown forward, as a Supergate’s' },
      { key: 'spikySharp', label: 'Shape', min: 0, max: 1, step: 0.01, hint: 'left: ragged tongues of water, right: sharp spikes all over' },
      { key: 'spikySize', label: 'How close', min: 0.4, max: 3, step: 0.05, hint: 'left: a few broad ones, right: many small ones' },
      { key: 'spikyTorn', label: 'Ragged', min: 0, max: 1, step: 0.01, hint: 'how much they fray towards their tips' },
      { key: 'spikyLean', label: 'Splayed', min: 0, max: 1.5, step: 0.05, hint: 'left: straight ahead, right: spreading out' },
      { key: 'spikyDown', label: 'How far back', min: 0, max: 5, step: 0.05, hint: 'left: from the very front, right: from further down its body (m)' },
    ],
    behaves: [{ key: 'spikyWhen', label: 'When', min: 0, max: 1, step: 0.01, hint: 'left: torn as it bursts out, right: only as it is drawn back' },
      { key: 'spikyVaries', label: 'Each its own', min: 0, max: 1, step: 0.01, hint: 'right: each kawoosh anywhere from no spikes (sides and front) to all that is set; left: always all of them, to set them by' },
    ],
  },
  'Behind the kawoosh': {
    looks: [
      { key: 'behindWater', label: 'Deep water', min: 0, max: 1, step: 0.01, hint: 'left: the old white flakes, right: deep blue water churning with foam, as in the show' },
      { key: 'behindMist', label: 'Mist', min: 0, max: 1, step: 0.01, hint: 'how pale it is round the base of the kawoosh' },
      { key: 'behindSpread', label: 'Mist: how far', min: 0.02, max: 1.2, step: 0.01, hint: 'left: close round the base, right: out to the ring' },
    ],
    behaves: [
      { key: 'deepShows', label: 'Shows from', min: 0, max: 1.2, step: 0.01, hint: 'the white starts to tear, the deep water under it (s after White)' },
      { key: 'deepBare', label: 'White gone', min: -0.6, max: 1.2, step: 0.01, hint: 'no white left over it (s after All out)' },
      { key: 'deepCalms', label: 'Starts to calm', min: -0.8, max: 2, step: 0.01, hint: 'it starts to turn into the open surface (s after Back in)' },
      { key: 'deepCalm', label: 'Calm', min: -0.7, max: 2.3, step: 0.01, hint: 'it is the open surface (s after Back in)' },
    ],
  },
  Bending: {
    looks: [
      { key: 'bend', label: 'Stretch', min: 0, max: 1.5, step: 0.01, hint: 'in 3D: how far the event horizon is pulled out towards the kawoosh, held by the ring (0: flat)' },
      { key: 'bendCurve', label: 'Curve', min: 1, max: 5, step: 0.05, hint: 'left: all of it, up to the ring, right: only close to the kawoosh' },
      { key: 'rippleHigh', label: 'Ripples', min: 0, max: 3, step: 0.05, hint: 'in 3D: how high its ripples and its wave really stand (0: flat; its calm waves: Waves in 3D)' },
      { key: 'spiral', label: 'Whirlpool', min: 0, max: 2, step: 0.01, hint: 'in 3D, as in the movie: how far it is sucked out through the back of the gate, right after Back in (0: not at all)' },
      { key: 'spiralWater', label: 'Whirlpool: water', min: 0, max: 1, step: 0.01, hint: 'left: the movie’s, torn and full of white flecks; right: the black hole episode’s, a smooth cone, fine wisps, a misty tail' },
      { key: 'spiralTwist', label: 'Whirlpool: twist', min: 0, max: 4, step: 0.05, hint: 'how many turns its water makes from the gate to its tip' },
      { key: 'spiralWhip', label: 'Whirlpool: bends', min: 0, max: 1.5, step: 0.01, hint: 'left: a straight funnel, right: its tail winds like a corkscrew' },
      { key: 'spiralGlints', label: 'Whirlpool: glints', min: 0, max: 2, step: 0.01, hint: 'left: deep blue, right: white all over' },
    ],
    behaves: [
      { key: 'bendSpring', label: 'Springs back', min: 0, max: 2.5, step: 0.05, hint: 'how far it swings in and out once the kawoosh is back in (after its whirlpool)' },
      { key: 'spiralLasts', label: 'Whirlpool: lasts', min: 0.4, max: 2, step: 0.01, hint: 'from Back in until it is drawn in again (s)' },
      { key: 'spiralSpin', label: 'Whirlpool: spin', min: -3, max: 3, step: 0.05, hint: 'how fast it turns, and which way' },
    ],
  },
  'Sucked back in': {
    looks: [
      { key: 'agitation', label: 'How white', min: 0, max: 1.6, step: 0.01, hint: 'how much of the disc is white flakes as the kawoosh sinks in' },
      { key: 'toRim', label: 'To the ring', min: 0, max: 1.2, step: 0.01, hint: 'left: only in the middle, right: up to the ring' },
    ],
    behaves: [{ key: 'fills', label: 'Fills', min: 0.3, max: 4, step: 0.05, hint: 'left: white as soon as it is sucked in, right: only at the end' }],
  },
  Wave: {
    looks: [
      { key: 'waves', label: 'Height', min: 0, max: 4, step: 0.05, hint: 'how strong the broad rings are' },
      { key: 'waveWidth', label: 'Width', min: 0.4, max: 3, step: 0.05, hint: 'left: narrow rings, right: broad ones' },
      { key: 'waveRings', label: 'How many rings', min: 0.3, max: 4, step: 0.05, hint: 'left: one, right: many after the first' },
      { key: 'waveRough', label: 'Uneven', min: 0, max: 3, step: 0.05, hint: 'left: perfect circles, right: wobbly' },
      { key: 'fineWaves', label: 'Fine ripples', min: 0, max: 4, step: 0.05, hint: 'the thin ones from the middle, as when someone steps in' },
    ],
    behaves: [
      { key: 'waveStart', label: 'Starts', min: -600, max: 1000, step: 10, hint: 'earlier or later than the kawoosh is back in (ms)' },
      { key: 'waveSpeed', label: 'Speed', min: 0.2, max: 4, step: 0.05, hint: 'how fast the broad rings run' },
      { key: 'waveLasts', label: 'Lasts', min: 0.4, max: 6, step: 0.1, hint: 'until the last of them is gone (seconds)' },
      { key: 'waveBack', label: 'Comes back', min: 0, max: 1.5, step: 0.05, hint: 'how much of it bounces off the ring' },
    ],
  },
  Settling: {
    looks: [{ key: 'afterglow', label: 'Afterglow', min: 0, max: 1.5, step: 0.01, hint: 'the light left in the middle once the flakes are gone' }],
    behaves: [
      { key: 'settle', label: 'Calms down', min: 0.3, max: 5, step: 0.05, hint: 'left: at once, right: late (the Clear marker says by when)' },
    ],
  },
  'Flakes on the disc': {
    looks: [
      { key: 'flakes', label: 'Size', min: 0.3, max: 3, step: 0.05, hint: 'left: big, right: small (from the white disc to the calm)' },
      { key: 'flakeEdge', label: 'Edges', min: 0.01, max: 0.6, step: 0.01, hint: 'left: cut out, right: soft' },
      { key: 'milk', label: 'Between them', min: 0, max: 1.2, step: 0.01, hint: 'left: the deep blue, right: milky' },
    ],
    behaves: [{ key: 'boil', label: 'Boil', min: 0, max: 8, step: 0.1, hint: 'how fast they change' }],
  },
  Blur: {
    looks: [
      { key: 'motion', label: 'Motion blur', min: 0, max: 2, step: 0.02, hint: 'smeared the way it moves, only while it moves' },
      { key: 'haze', label: 'Softness', min: 0, max: 1, step: 0.01, hint: 'all of the opening out of focus' },
    ],
    behaves: [],
  },
  'Turns white': {
    looks: [
      { key: 'shutWhite', label: 'How white', min: 0, max: 1, step: 0.01, hint: 'left: blue, right: white' },
      { key: 'shutLight', label: 'Glow', min: 0, max: 1.4, step: 0.02, hint: 'the light that gathers in the middle' },
      { key: 'shutBloom', label: 'Bloom', min: 0, max: 2.5, step: 0.05, hint: 'the light of the white spilling over the blue ahead of it' },
      { key: 'shutGlints', label: 'Glints', min: 0, max: 2.5, step: 0.05, hint: 'how many of its glints gather there' },
      { key: 'shutCrinkles', label: 'Crinkles', min: 0, max: 3, step: 0.05, hint: 'the fine ripples on the blue ahead of the white' },
      { key: 'shutSoft', label: 'Soft edge', min: 0.03, max: 0.8, step: 0.01, hint: 'the edge of the white as it spreads' },
      { key: 'shutUneven', label: 'Uneven', min: 0, max: 2.5, step: 0.05, hint: 'left: a perfect circle, right: it runs out further here than there' },
    ],
    behaves: [
      { key: 'shutHolds', label: 'Blue lasts', min: 0.1, max: 0.95, step: 0.01, hint: 'how long the blue stays deep before it pales: right, until White' },
      { key: 'shutBurst', label: 'Bursts', min: 0.1, max: 0.95, step: 0.01, hint: 'when the white bursts out of the middle: left at Pales, right at White' },
      { key: 'shutSpread', label: 'Rush', min: 0.3, max: 3, step: 0.05, hint: 'how it runs to the ring: left fast at first, 1: evenly, right fast at the end' },
      { key: 'shutRipples', label: 'Ripples', min: 0, max: 3, step: 0.05, hint: 'how much its glints follow rings round the middle' },
    ],
  },
  Tears: {
    looks: [
      { key: 'shutTorn', label: 'Torn', min: 0.02, max: 1, step: 0.01, hint: 'left: one round hole, right: torn everywhere' },
      { key: 'shutPieces', label: 'Pieces', min: 0.4, max: 2.5, step: 0.05, hint: 'left: big, right: small' },
      { key: 'shutEdge', label: 'Soft edge', min: 0.01, max: 0.5, step: 0.01, hint: 'left: cut out, right: soft' },
      { key: 'shutHalo', label: 'Light round it', min: 0, max: 3, step: 0.05, hint: 'how far it spreads from the torn edges' },
      { key: 'shutBlue', label: 'How blue', min: 0, max: 1, step: 0.01, hint: 'that light and the sparks: left pale, right deep blue' },
    ],
    behaves: [
      { key: 'shutSides', label: 'To the sides', min: 0, max: 0.9, step: 0.01, hint: 'left: to all of the ring, right: to two sides' },
      { key: 'shutLead', label: 'One side first', min: 0, max: 0.6, step: 0.01, hint: 'left: both sides together, right: one goes before the other' },
      { key: 'shutTear', label: 'Rush', min: 0.3, max: 4, step: 0.05, hint: 'left: fast at first, 1: evenly, right: fast at the end' },
      { key: 'shutChurn', label: 'Motion', min: 0, max: 6, step: 0.1, hint: 'how fast the pieces change as it tears' },
    ],
  },
  'Last sparks': {
    looks: [
      { key: 'shutFlecks', label: 'How many', min: 0, max: 2, step: 0.05, hint: 'the small sparks it leaves' },
      { key: 'shutFleckSize', label: 'Size', min: 0.4, max: 2.5, step: 0.05, hint: 'left: big, right: small' },
    ],
    behaves: [
      { key: 'shutReach', label: 'Left behind', min: 0.2, max: 2, step: 0.05, hint: 'left: only near the white, right: far behind it' },
      { key: 'shutTwinkle', label: 'Twinkle', min: 0, max: 4, step: 0.1, hint: 'how fast they come and go' },
    ],
  },
};
/** How it looks besides, not tuned: its length, its head's radius, its neck's, how far it may lean (m). */
const SHAPE = { length: 5.4, head: 2.25, neck: 1.7, lean: 0.3 } as const;
/** The disc's foam: how ragged, how fine, how far from the sides it closes in, how far ahead one side is. */
const FOAM = { patch: 3.2, sides: 0.6 } as const;

// ------------------------------------------------------------------------------------------ the disc

/**
 * The disc's foam at a moment, as FOAM_SHADER takes it. `mask`: where there is any, at `r` from its middle and `side` of it:
 * where x + y·r + z·side + noise·w is over 0; `white`: which of it is white,
 * the same way (x + y·r + noise·z), its edge `soft`; `base`, what is not is a pale blue, 0 (none: the surface shows) to 1;
 * `azure`, the blue of the light round it. `surface`: whether the event horizon itself shows under it, its own glow swollen
 * by `swell`; `froth`, how deep it is in its own (FRAGMENT_SHADER), in the middle and at the rim, and how far out the middle's reaches; `loose`, 0 to 1, how far it is from the all white it starts as. `light`: what the disc gives off, against the calm surface's 1; `pale`: how white that light is.
 */
export type DiscLook = { mask: [number, number, number, number]; white: [number, number]; azure: number; surface: boolean; swell: number; froth: readonly [middle: number, rim: number, reach: number]; loose: number; foam: boolean; light: number; pale: number };

const WHOLE = 4;
const CALM: DiscLook = { mask: [WHOLE, 0, 0, 0], white: [-WHOLE, 0], azure: 0, surface: true, swell: 0, froth: [0, 0, 0], loose: 0, foam: false, light: 1, pale: 0 };
/** The light at its whitest, against the calm surface's (lib/horizonGlow.ts FLICKER_MAX). */
const BRIGHTEST = 1.45;
/** The light's colour changes in a few steps (each draws the scene's page again). */
const stepped = (k: number) => Math.round(4 * k) / 4;

/** How far from the disc's middle the hole may be that fills last, or tears first, in its radius. */
const OFF = 0.18;
/** The mask's first number from nothing (0) to the whole disc (1), the rim first; under 0, its flecks go too. */
const filled = (k: number, { ragged: rag, lag }: { ragged: number; lag: number }) => -(1 + OFF + lag + 0.7 * rag) + k * (1 + OFF + lag + 1.7 * rag + lag * OFF + 0.05);
const FLECKS = 0.75;

/** How far its flecks have come as it forms, from the ring (0) to the middle (1), as the white does after them (the owner's rule). */
export const flecksAt = (ms: number, { gather, gatherRush }: Pick<VortexParams, 'gather' | 'gatherRush'>): number => along(ms, WHEN.flecks, mix(WHEN.flecks, WHEN.flare, gather)) ** gatherRush;

export function discAt(kind: Passage['kind'], ms: number, form: Forming = VORTEX_DEFAULTS): DiscLook {
  if (kind === 'closing') {
    const w = SHUTS;
    if (ms >= w.gone) return { ...CALM, mask: [-WHOLE, 0, 0, 0], surface: false, light: 0 };
    const spread = along(ms, w.pale, w.white);
    const torn = along(ms, w.tear, w.torn) ** form.shutTear;
    const foam = { ragged: form.shutTorn, lag: form.shutLead };
    const white = spread >= 1;
    const lit = 0.4 * smooth(clamp01(spread / form.shutHolds)) + 0.6 * smooth(clamp01((spread - 0.8 * form.shutHolds) / (1 - 0.8 * form.shutHolds)));
    return {
      ...CALM,
      // (An edge softer than it was made for starts as whole.)
      mask: torn > 0 ? [filled(1 - torn, foam) + (form.shutEdge - VORTEX_DEFAULTS.shutEdge) * (1 - torn) - FLECKS * form.shutReach * along(ms, w.torn, w.gone), 1, foam.lag, foam.ragged] : [WHOLE, 0, 0, 0],
      white: [WHOLE, 0],
      azure: 1,
      surface: !white,
      // (The light gathers in its middle, then bursts out: `whitenAt`.)
      swell: form.shutLight * Math.min(1, lit),
      foam: white,
      light: torn > 0 ? BRIGHTEST * (1 - smooth(torn)) : mix(1, BRIGHTEST, lit),
      pale: mix(0.4, 1, form.shutWhite) * (torn > 0 ? 1 : stepped(lit)),
    };
  }
  const w = WHEN;
  const { burst, full, back, flat, clear, calm: end } = w;
  if (ms >= end) return CALM;
  // (A bluer white lights the land bluer.)
  const whitish = mix(0.4, 1, form.white);
  if (ms < w.white) {
    // Its flecks close in first (flecksAt); then the sides flare.
    const k = 0.3 + 0.7 * along(ms, w.flare, w.white) ** form.rush;
    return {
      ...CALM,
      // (Torn at first, smoother as it closes on the middle.)
      mask: ms <= w.flecks ? [-WHOLE, 0, 0, 0] : [filled(k, { ragged: form.torn, lag: form.lead }) - FLECKS * (1 - k) + form.softEdge * k, 1, form.lead, form.torn * (1 - 0.6 * k)],
      white: [WHOLE, 0],
      surface: false,
      foam: true,
      light: BRIGHTEST * smooth(along(ms, w.flare - 150, w.white)),
      pale: whitish,
    };
  }
  // From then on it is the surface itself, deep in its own froth. All white, it fades from the rim to the middle, through flakes
  // to its blue, and the white left there is what comes out (the owner's rule: the vortex is the event horizon stretching out,
  // not something that appears on it). As the vortex sinks back into it, whiter again in the middle; then the flakes thin out
  // into the middle and are its glints; its own glow settles last.
  const fades = along(ms, mix(w.white - 20, burst + 220, form.whole), burst + 220);
  const out = along(ms, burst + 60, full + 50);
  const sinks = smooth(along(ms, back, flat) ** form.fills);
  const settles = along(ms, flat - 80, clear);
  const gone = along(ms, flat, clear);
  // (All white at first, whatever is set.)
  const loose = smooth(out);
  const white = mix(1, form.agitation, sinks);
  return {
    ...CALM,
    loose,
    froth: [white * mix(1.3, 1.02, sinks) * (1 - settles ** form.settle), white * mix(mix(mix(1.04, form.whiteLeft, fades ** form.breaks), form.behind, loose), form.toRim, sinks) * (1 - smooth(clamp01(1.5 * settles ** (form.settle / 1.5)))), mix(0.75, 0.2, smooth(fades)) * (1 - out)],
    swell: form.afterglow * (1 - smooth(along(ms, flat + 250, end))),
    light: mix(mix(BRIGHTEST, 0.9 * BRIGHTEST, along(ms, full, flat)), 1, smooth(gone)),
    pale: whitish * (1 - stepped(gone)),
  };
}

/** The wave the vortex sends over the surface as it sinks back in (the owner's request): how far its front has run, in the disc's radius (past the rim, what comes back from it), and how high it is, 0 to 1. */
export function swellAt(ms: number, p: Pick<VortexParams, 'waveStart' | 'waveSpeed' | 'waveLasts'> = VORTEX_DEFAULTS): [number, number] {
  const t = (ms - (WHEN.flat - 260 + p.waveStart)) / 1000;
  const k = t / p.waveLasts;
  // (At speed 1, to the ring and back in 3 s or so.)
  return !(k > 0 && k < 1) ? [0, 0] : [2.4 * p.waveSpeed * (t / 3.8) ** 0.9, smooth(clamp01(t / 0.23)) * (1 - k) ** 1.2];
}

/**
 * How the disc's fabric is drawn to its middle (the owner's request: the vortex is stretched out of it, a cloth held by the ring):
 * how far, in the disc's radius, at the middle; and how fast that falls towards the ring, a power (FRAGMENT_SHADER; the two
 * together never fold it over itself). With the vortex's way out, on as it stands there, let go as it is sucked back in, and a
 * little past where it was.
 */
export function pullAt(ms: number, p: Pick<Shape, 'length' | 'fabric'>): [far: number, falls: number] {
  const falls = mix(2.5, 1, p.fabric);
  if (ms >= WHEN.clear) return [0, falls];
  const most = (0.94 / falls) * smooth(clamp01(p.fabric / 0.35));
  const back = along(ms, WHEN.back, WHEN.flat);
  const after = along(ms, WHEN.flat, WHEN.clear);
  if (after > 0) return [-0.16 * most * Math.sin(Math.PI * after) * (1 - after), falls];
  return [most * (back > 0 ? 1 - smooth(back) : (0.74 * reachAt(ms, p)) / p.length + 0.26 * along(ms, WHEN.burst, WHEN.back)), falls];
}

/** The same where the disc behind it is deep water: none (the owner's request, 2026-12-09: the fabric looked bad). */
export const pulledAt = (ms: number, p: Pick<Shape, 'length' | 'fabric'>, { behindWater }: Pick<VortexParams, 'behindWater'>): [far: number, falls: number] => {
  const [far, falls] = pullAt(ms, p);
  return [far * (1 - behindWater), falls];
};

/** How fast the flakes churn, at Motion 1: new ones so many times a second. */
const CHURN = 5;
/**
 * What stirs the disc behind the vortex (the owner's request: it looked still there), from the burst until the vortex is back in:
 * how far its flakes have churned; how far its fabric trembles, held by the ring; the trembling's clock, s. And `flecked`: how far the
 * flecks of its beginning are back over it, from the ring (0) to the middle (1) (the owner's idea): all there from the moment it is
 * all white, seen as the white breaks.
 */
export function stirAt(ms: number, { stirs }: Pick<VortexParams, 'stirs'>): { stir: [churned: number, trembles: number, clock: number]; flecked: number } {
  // (Slower and slower, then it stays where it got to: unseen once the froth is gone.)
  const on = along(ms, WHEN.burst, WHEN.flat);
  const churned = (stirs * CHURN * (WHEN.flat - WHEN.burst) * (on - on ** 3 / 3)) / 1000;
  const level = smooth(along(ms, WHEN.burst, WHEN.burst + 180)) * mix(1, 0.7, along(ms, WHEN.full, WHEN.back)) * (1 - smooth(along(ms, WHEN.back, WHEN.flat)));
  const flecked = ms < WHEN.white ? 0 : 1 - smooth(along(ms, WHEN.back, WHEN.flat));
  return { stir: [churned, stirs * level, flecked > 0 ? (ms - WHEN.white) / 1000 : 0], flecked };
}
/**
 * How the surface turns white as it closes, after the owner's clip of the show. `gather`: how far its glints have gathered in the middle, how
 * much they follow rings round it; `edge`: how far the white has run out from there, of the disc's radius, how soft it is; `pale`: how
 * pale the blue is meanwhile; `crinkled`: its fine ripples ahead of the white; `uneven`: how far from a circle its edge is; `clock`, s.
 */
export function whitenAt(ms: number, p: Whitening): { gather: [glints: number, rings: number]; edge: [far: number, soft: number]; pale: number; crinkled: number; uneven: number; clock: number } {
  const on = along(ms, SHUTS.pale, SHUTS.white);
  if (on <= 0 || on >= 1) return { gather: [0, 0], edge: [-WHOLE, 1], pale: 0, crinkled: 0, uneven: 0, clock: 0 };
  const run = along(on, p.shutBurst, 1);
  return {
    gather: [p.shutGlints * smooth(clamp01(on / p.shutBurst)), p.shutRipples],
    edge: [run > 0 ? mix(-p.shutSoft, 1.06 + p.shutSoft + 0.06 * p.shutUneven, run ** p.shutSpread) : -WHOLE, p.shutSoft],
    pale: 0.45 * smooth(clamp01(on / p.shutHolds)) ** 1.5 + 0.55 * smooth(along(on, 0.9 * p.shutHolds, mix(p.shutHolds, 1, 0.5))),
    crinkled: p.shutCrinkles * smooth(along(on, 0.85 * p.shutBurst, mix(p.shutBurst, 1, 0.45))),
    // (As it fills, the last of it catches up.)
    uneven: p.shutUneven * (1 - run ** 3),
    clock: (ms - SHUTS.pale) / 1000,
  };
}

/** How long the blur's shutter is open, ms, at `motion` 1; the most anything is smeared, of its size. */
const SHUTTER = 50;
const SMEARED = 0.35;
/** The eye from the gate, m, or about (lib/character/ground.ts). */
const AWAY = 12;
const within = (v: number) => Math.min(SMEARED, Math.max(-SMEARED, v));
/** How much bigger the vortex gets on the screen while the shutter is open, as it comes nearer and as it widens, of its size (under 0: smaller). */
export function smearAt(ms: number, p: Pick<Shape, 'length'> & Widths, motion: number): [nearer: number, wider: number] {
  const over = (of: (t: number) => number) => within((motion * SHUTTER * Math.log(of(ms + 8) / of(ms - 8))) / 16);
  return [over((t) => AWAY / (AWAY - reachAt(t, p))), over((t) => widthAt(t, p))];
}
/** How far the disc is drawn inward meanwhile, of its radius: all over as the white closes in, in its middle with its fabric (and how fast that falls towards the ring). */
export function discSmear(ms: number, p: Pick<Shape, 'length' | 'fabric'>, motion: number): [inward: number, middle: number, falls: number] {
  const closing = along(ms, WHEN.flare, WHEN.white);
  const [[before], [after, falls]] = [pullAt(ms - 8, p), pullAt(ms + 8, p)];
  return [closing > 0 && closing < 1 ? within((0.5 * motion * SHUTTER * Math.sin(Math.PI * closing)) / (WHEN.white - WHEN.flare)) : 0, within((motion * SHUTTER * (after - before)) / 16), falls];
}
/** How much of the plain softness there is: none once the surface is clear, as at rest. */
export const hazeAt = (ms: number): number => (ms < WHEN.flecks ? 0 : 1 - smooth(along(ms, WHEN.flat, WHEN.clear)));

/** How much of the vortex has dissolved, 0 to 1: it goes back into the disc's flakes. */
export const meltAt = (ms: number): number => along(ms, WHEN.flat - 230, WHEN.flat) ** 1.2;
/** How much the vortex is still the disc it comes out of, or goes back into, 1 to 0: as white, its edges lost in it. */
export const joinedAt = (ms: number): number => Math.max(1 - along(ms, WHEN.burst, WHEN.full + 30), 0.8 * along(ms, WHEN.back + 100, WHEN.flat) ** 1.5);

/** The light of the white disc: nearly white, against the calm surface's blue (lib/horizonGlow.ts). */
export const WHITE_GLOW: Rgb01 = [0.88, 1, 1.1];
/** The disc's light at a moment, from the calm surface's own colour. */
export const glowOf = (look: DiscLook, calm: Rgb01): { color: Rgb01; level: number } => ({ color: calm.map((c, i) => mix(c, WHITE_GLOW[i]!, look.pale)) as Rgb01, level: look.light });

// ------------------------------------------------------------------------------------------ the plume

/** One opening's vortex as it is made: its length, its head's radius, its neck's (m), its billows' depth (m) and size, its tones and edge. */
export type Shape = { length: number; head: number; neck: number; lumps: number; lumpSize: number; streaks: number; blue: number; frayed: number; fabric: number; merge: number; patches: number; detail: number; sparkle: number; fineness: number; flow: number } & Widths & Base & Boils & Foam;
/** Its foam and spray, how pointed its head is, how uneven it is all along. */
export type Foam = Pick<VortexParams, 'headLong' | 'uneven' | 'foamDepth' | 'foamSize' | 'foamBlue' | 'foamLight' | 'foamRun' | 'foamSteel' | 'foamTop' | 'foamSoft' | 'foamFront' | 'spray' | 'sprayThick' | 'sprayFine' | 'crests' | 'crestsSize' | 'crestsLean' | 'crestsTorn' | 'crestsEnd' | 'spiky' | 'spikySharp' | 'spikySize' | 'spikyLean' | 'spikyDown' | 'spikyTorn' | 'spikyWhen'>;
/** The bubbles on its column. */
export type Boils = Pick<VortexParams, 'bodyBulge' | 'bodyCover' | 'bodySize' | 'bodyBase' | 'bodySpeed'>;
/** How wide it is at each of its moments, of its full width. */
export type Widths = Pick<VortexParams, 'widthBurst' | 'widthOut' | 'widthBack' | 'widthIn'>;
/** Its base, where it leaves the event horizon: how wide, how far out it goes on widening (m), how it curves, how much it breaks up into it. */
export type Base = Pick<VortexParams, 'baseWide' | 'baseLong' | 'baseCurve' | 'baseBlend'>;

/** How far along its way back in it is, 0 to 1: from a stop, gently, then faster and faster. */
const drawnBack = (ms: number): number => {
  const k = along(ms, WHEN.back, WHEN.flat);
  return k * k * (1.6 - 0.6 * k);
};
/** How much of its length is left to come once it is "all out". */
const LAST = 0.05;
/**
 * How far out it is, m (0: in). One movement, however close its moments are set (the owner's request, 2026-12-09: it nearly stopped, crept on, then turned back at once):
 * slower and slower, over "all out" without a jolt, to a stop as it starts to be drawn back.
 */
export function reachAt(t: number, { length }: Pick<Shape, 'length'>): number {
  const { burst, full, back, flat } = WHEN;
  if (t <= burst || t >= flat) return 0;
  if (t >= back) return length * (1 - drawnBack(t));
  if (t >= full) return length * (1 - LAST * (1 - along(t, full, back)) ** 2);
  const k = along(t, burst, full);
  // (Its pace at "all out": what is left to come goes on from it.)
  const pace = Math.min(1.5, (2 * LAST * (full - burst)) / (1 - LAST) / Math.max(1, back - full));
  return (1 - LAST) * length * (1 - (1 - k) ** 2 + pace * k * k * (k - 1));
}

/** How wide it is, of its full width: it starts as a small ball and widens as it comes (measured in the clip), and narrows as it goes. */
export function widthAt(ms: number, p: Widths = VORTEX_DEFAULTS): number {
  const held = mix(p.widthOut, p.widthBack, smooth(along(ms, WHEN.full, WHEN.back)));
  const out = mix(p.widthBurst, held, 1 - (1 - along(ms, WHEN.burst, WHEN.full + 350)) ** 1.6);
  return mix(out, p.widthIn, smooth(along(ms, WHEN.back, WHEN.flat)));
}

/** Its head's length at its widest, m: a round cap; then it narrows to the neck over NARROWS. */
export const CAP = 2;
export const NARROWS = 2.8;
/** Its radius `back` m behind its tip, `wide` of its full width. */
export function radiusAt(back: number, p: Pick<Shape, 'head' | 'neck'> & { headLong?: number }, wide = 1): number {
  const cap = CAP * (p.headLong ?? 1) * wide;
  if (back <= 0) return 0;
  if (back < cap) return wide * p.head * Math.sqrt(1 - (1 - back / cap) ** 2);
  return wide * mix(p.head, p.neck, smooth(clamp01((back - cap) / NARROWS)));
}

/**
 * What it is made of (the owner's request, 2026-12-07: it goes forward as a flux, bubbles getting over one another, not as
 * one shape pushed along): puffs, each coming up between the others somewhere on its front, swelling over them, then passed
 * by the next ones and carried out to its side. `after`, how far into the flux it comes; `pace`, some go faster than others;
 * `from`, where on the head, 0 its tip to 1 its side, and the way round (radians); its size, and its own number.
 */
export type Puff = { after: number; pace: number; from: number; turn: number; size: number; seed: number };
/** How many come as the flux goes by 1, and how much of it has come as it bursts out. */
const THICK = 46;
const AHEAD = 1.1;
export const PUFFS = 256;
/** The farthest from its tip they come up, of a quarter turn. */
const FRONT = 0.66;
export function puffsOf({ seed }: Pick<Own, 'seed'>): Puff[] {
  const random = seededRandom(1 + Math.floor(seed * 2147483000), 977);
  const first = random();
  // (Evenly all over its front, two in a row never side by side.)
  return Array.from({ length: PUFFS }, (_, i) => ({
    after: (i + random()) / THICK - AHEAD,
    pace: 0.94 + 0.16 * random(),
    from: FRONT * ((((i * 7) % 12) + random()) / 12) ** 1.05,
    turn: 2 * Math.PI * ((first + i * 0.6180339887 + 0.08 * random()) % 1),
    size: 0.65 + 0.6 * random(),
    seed: random(),
  }));
}

/**
 * How far its flux has come: with the way it goes, and on as it stands out there, slower and slower; then it is sucked back in,
 * faster and faster (the owner's request, 2026-12-07: it looks reversed). Each puff goes back its own way (placePuffs): never the
 * way out played backwards.
 */
const WAY = 1.5;
const ROLLS = 1.6;
const SUCKED = 2.1;
/** The last of its way out, over which it slows to a stop. */
const SLOWS = 0.25;
const rolled = (k: number) => k - (0.5 * Math.max(0, k - 1 + SLOWS) ** 2) / SLOWS;
export const fluxAt = (ms: number, p: Pick<Shape, 'length'>): number =>
  ms < WHEN.back ? (WAY * reachAt(ms, p)) / p.length + ROLLS * rolled(along(ms, WHEN.burst, WHEN.back)) : WAY + ROLLS * rolled(1) - SUCKED * drawnBack(ms);
/** How turbulent it is, 0 to 1: dragged back in, it churns, but keeps its form (the owner: never spiky). */
export const turbulentAt = (ms: number): number => smooth(along(ms, WHEN.back - 150, WHEN.back + 400));

/** A puff takes PUFF_FLOATS: its middle (from the gate's, m), its radius; the way round, how far round the head (radians), its number, how fresh it is (1: just out). */
export const PUFF_FLOATS = 8;
/** A puff's life, in flux: it is out, it begins to sink among the others, it is under them; how far round the head it is carried by then, in quarter turns. */
const LIFE = { out: 0.3, sinks: 0.5, under: 1.5 } as const;
const CARRIED = 0.95;
/** How much further its puffs stand out as it is dragged back in, m. */
export const ROUGH = 0.05;
/** The puffs to draw at a moment, written into `into`: how many. `reach`: how far out it is. */
export function placePuffs(puffs: readonly Puff[], { shape: p, lean }: Pick<Own, 'shape' | 'lean'>, ms: number, reach: number, into: Float32Array): number {
  // (Sucked back: how much of its flux it has given back, and how far along that is.)
  const most = ms > WHEN.back ? fluxAt(WHEN.back, p) : fluxAt(ms, p);
  const given = most - fluxAt(ms, p);
  const gone = smooth(along(ms, WHEN.back, WHEN.flat));
  const wide = widthAt(ms, p);
  const cap = CAP * p.headLong * wide;
  const rough = turbulentAt(ms);
  const lumps = p.lumps + ROUGH * rough;
  let n = 0;
  for (const puff of puffs) {
    // (Each swings about its own way.)
    const swings = (i: number) => rough * Math.sin((ms / 1000) * (6 + 5 * ((puff.seed * 7 + i * 0.37) % 1)) + puff.seed * 50 + i * 2.1);
    // (On its way back each goes at its own pace, to its own place nearer the middle.)
    const [own, other] = [(puff.seed * 17.3) % 1, (puff.seed * 31.7) % 1];
    const age = most * puff.pace - puff.after - given * (0.4 + 1.4 * own);
    if (reach <= 0 || age <= 0 || age >= LIFE.under) continue;
    const s = puff.from * mix(1, 0.2 + 0.7 * other, gone) + (CARRIED * age) / LIFE.under;
    const phi = Math.min(1, s) * (Math.PI / 2);
    const back = cap * (1 - Math.cos(phi)) + Math.max(0, s - 1) * 3;
    const out = smooth(clamp01(age / LIFE.out));
    const radius = (1 + 0.1 * swings(0)) * 0.49 * p.lumpSize * puff.size * wide * mix(0.45, 1, smooth(clamp01(age / 0.6))) * (1 + 0.2 * age);
    // It comes up through the others, stands over them, and is under them as they pass it.
    const lift = mix(-0.4 * radius, lumps * wide * (0.6 + 0.6 * puff.size + 0.5 * swings(1)), out) - 0.6 * radius * along(age, LIFE.sinks, LIFE.under);
    const z = reach - back + (lift - radius) * Math.cos(phi) + 0.06 * wide * swings(2);
    const turn = puff.turn + 2 * (other - 0.5) * gone + 0.1 * swings(3);
    if (z + radius < 0.05) continue;
    const r = radiusAt(back, p, wide) + (lift - radius) * Math.sin(phi);
    const k = leant(z, p.length);
    into.set([r * Math.cos(turn) + k * lean.x, r * Math.sin(turn) + k * lean.y, z, radius, turn, phi, puff.seed, (1 - age / LIFE.under) * (1 - 0.8 * gone)], n++ * PUFF_FLOATS);
  }
  return n;
}

/** Its base at a moment, on a disc so wide: its radius there, how far out it goes on widening into it (m), how much of a base it has (just out, or nearly back in: hardly any). */
export function baseAt(p: Shape, wide: number, reach: number, disc: number): { r: number; long: number; based: number } {
  const neck = p.neck * wide;
  const based = Math.min(1, reach / 2.2) ** 2;
  return { r: neck + Math.max(0, 0.97 * disc - neck) * p.baseWide * based, long: Math.max(0.02, Math.min(p.baseLong, 0.65 * reach)), based };
}

/** The most bubbles on its column at once; how long one lasts, ms; how far it is carried along it meanwhile, m; how far it swells out, m. */
export const BOILS = 190;
const BOIL_LASTS = 620;
const BOIL_GOES = 0.5;
const BOIL_OUT = 0.34;
/**
 * The bubbles on its column (the owner's request, 2026-12-09: it boils behind its head too), written as placePuffs does: each comes up somewhere on it, swells
 * over the others, carried along, and sinks back, then another elsewhere. `disc`: the event horizon's radius, m; `rounded`: its base lies down on it (3D).
 */
export function placeBoils({ shape: p, lean, seed }: Pick<Own, 'shape' | 'lean' | 'seed'>, ms: number, reach: number, disc: number, into: Float32Array, from = 0, rounded = false): number {
  const wide = widthAt(ms, p);
  const end = reach - 0.75 * CAP * p.headLong * wide;
  if (p.bodyBulge <= 0 || end < 0.4) return 0;
  const { r: foot, long } = baseAt(p, wide, reach, disc);
  // (Coming with it as it gets long enough to have a column.)
  const comes = smooth(clamp01((end - 0.4) / 0.8));
  const pace = p.bodySpeed / BOIL_LASTS;
  // The way they are carried: out, then back.
  const carried = (t: number) => Math.min(t, WHEN.back) - 1.6 * Math.max(0, t - WHEN.back);
  let n = 0;
  for (let i = 0; i < BOILS * p.bodyCover; i++) {
    const own = (i * 0.6180339887 + seed) % 1;
    const each = pace * (0.75 + 0.5 * ((i * 0.7548776662) % 1));
    const turns = ms * each + own;
    const which = Math.floor(turns);
    const life = turns - which;
    const chance = (k: number) => {
      const v = Math.sin(i * 12.9898 + which * 78.233 + k * 37.719 + seed * 61.7) * 43758.5453;
      return v - Math.floor(v);
    };
    const z = chance(0) * end + (BOIL_GOES * (carried(ms) - carried((which + 0.5 - own) / each))) / BOIL_LASTS;
    if (z < 0.04 || z > end + 0.3) continue;
    // The column there, and the way it faces.
    const flat = 1 - Math.min(1, z / long);
    const bare = radiusAt(reach - z, p, 0.97 * wide);
    const e = Math.min(0.9999, flat ** p.baseCurve);
    const more = flat > 0 && foot > bare ? (foot - bare) * (rounded ? 1 - Math.sqrt(1 - e) : e) : 0;
    const steep = more > 0 ? ((rounded ? (0.5 * (foot - bare) * e) / Math.sqrt(1 - e) : more) * p.baseCurve) / Math.max(flat, 0.05) / long : 0;
    const r = bare + more;
    const phi = Math.atan2(1, steep);
    const up = Math.sin(Math.PI * life) ** 1.3;
    const much = comes * mix(p.bodyBase, 1, smooth(clamp01(z / Math.max(0.8, 0.6 * end))));
    const size = 0.7 + 0.6 * chance(2);
    // (By the ring, never over it.)
    const room = Math.max(0.1, 0.98 * disc - r) + 1.2 * z;
    const radius = Math.min(room, 0.3 * p.lumpSize * p.bodySize * size * (0.5 + 0.5 * wide) * (1 + 0.35 * Math.max(0, p.bodyBulge - 1)) * mix(0.55, 1, up));
    const lift = mix(-0.35 * radius, Math.min(1.1 * radius, BOIL_OUT * p.bodyBulge * size * much), up);
    const turn = 2 * Math.PI * chance(1) + 0.25 * (chance(4) - 0.5) * (life - 0.5);
    const k = leant(z, p.length);
    const across = r + (lift - radius) * Math.sin(phi);
    into.set([across * Math.cos(turn) + k * lean.x, across * Math.sin(turn) + k * lean.y, z + (lift - radius) * Math.cos(phi), radius, turn, phi, chance(3), up], (from + n++) * PUFF_FLOATS);
  }
  return n;
}

/** How far its front is torn into tongues, 0 to 1: longer and longer from a moment between the burst (`when` 0) and the way back (1). */
export const tornAt = (ms: number, when: number): number => smooth(along(ms, mix(WHEN.burst, WHEN.back, when), mix(WHEN.full, WHEN.back + 350, when)));

/**
 * How far the event horizon is bent out of its plane in 3D (the owner's request, 2026-12-09): m at the rim of the vortex's base (less than 0: inward), drawn out as
 * that comes out, let go as it goes back in, then swinging; the base's radius, of the disc's; how it curves from the ring, which holds it. lib/eventHorizon.ts `BENT`.
 */
export function bendAt(ms: number, shape: Shape, disc: number, p: Pick<VortexParams, 'bend' | 'bendCurve' | 'bendSpring' | 'spiral' | 'spiralLasts'>): [far: number, base: number, curve: number] {
  const base = Math.min(0.85, (p.bend > 0 ? shape.neck : 0) / disc);
  const reach = reachAt(ms, shape);
  // (Out of its whirlpool, it swings outward first.)
  const whirls = p.spiral > 0;
  const after = Math.max(0, (ms - WHEN.flat) / 1000 - (whirls ? p.spiralLasts : 0));
  const swings = ms > WHEN.flat && ms < WHEN.calm ? (whirls ? 0.3 : -0.3) * p.bendSpring * Math.sin(7.4 * after) * Math.exp(-2.1 * after) * (1 - along(ms, WHEN.clear - 400, WHEN.clear)) : 0;
  return [p.bend * (1.1 * (1 - Math.exp(-0.32 * reach)) + swings), base, p.bendCurve];
}

/** How far out its whirlpool goes at 1, m; how long before Back in it starts, ms. */
const WHIRL = 5.2;
const WHIRL_EARLY = 60;
/**
 * The whirlpool, as in the movie (the owner's request, 2026-12-09; 3D only): carried on by what is sucked back in, the event horizon goes out through the back of the
 * gate, a twisted funnel, and is drawn in again. How far out its tip is, m; how much of it there is, 0 to 1; its clock, s.
 */
export function whirlAt(ms: number, p: Pick<VortexParams, 'spiral' | 'spiralLasts'>): [far: number, much: number, clock: number] {
  const from = WHEN.flat - WHIRL_EARLY;
  const k = along(ms, from, WHEN.flat + 1000 * p.spiralLasts);
  if (k <= 0 || k >= 1 || p.spiral <= 0) return [0, 0, 0];
  // (Out fast, then slowly back.)
  const much = Math.sin(Math.PI * k ** 0.62) ** 1.4;
  return [WHIRL * p.spiral * much, much, (ms - from) / 1000];
}

/** The deep water's own moments (the owner's request, 2026-12-09): each so many seconds after one of the opening's, and moved along with it. */
export const DEEP = { deepShows: 'white', deepBare: 'full', deepCalms: 'flat', deepCalm: 'flat' } as const;
export const deepAt = (key: keyof typeof DEEP, p: Pick<VortexParams, keyof typeof DEEP>): number => WHEN[DEEP[key]] + 1000 * p[key];

/**
 * How much of its see-through back it has (3D only; the owner's rule, 2026-12-09: never while it is deep water): none as it opens, coming as that calms down, once the
 * vortex is gone; gone again as it turns white, closing.
 */
export function clearAt(kind: Passage['kind'], ms: number, p: Pick<VortexParams, keyof typeof DEEP>, sea = false): number {
  if (kind === 'closing') return 1 - smooth(along(ms, SHUTS.pale, SHUTS.white));
  const from = Math.max(deepAt('deepCalms', p), lastOf(sea));
  return smooth(along(ms, from, Math.max(from + 400, deepAt('deepCalm', p))));
}

/**
 * The disc behind it, after the show (the owner's request, 2026-12-09): how much it is deep water then, 0 to 1: from the moment the disc is all white, under that
 * white, until it calms down once the vortex is back in; the radius of the vortex's base, of the disc's; the clock, s; `over`: how far the white over it has
 * broken up, from the ring to the middle, and how white its middle is again as the vortex goes back in.
 */
export function behindAt(ms: number, shape: Shape, disc: number, p: Pick<VortexParams, 'behindWater' | 'breaks' | 'agitation' | 'fills' | keyof typeof DEEP>): { water: number; base: number; clock: number; over: [broken: number, again: number] } {
  const { white, back, flat } = WHEN;
  const [shows, bare, calms, calm] = [deepAt('deepShows', p), deepAt('deepBare', p), deepAt('deepCalms', p), deepAt('deepCalm', p)];
  const level = ms < white ? 0 : 1 - smooth(along(ms, calms, Math.max(calms + 50, calm)));
  return {
    water: p.behindWater * level,
    base: level > 0 ? baseAt(shape, widthAt(ms, shape), reachAt(ms, shape), disc).r / disc : 0,
    clock: Math.max(0, ms - white) / 1000,
    over: [along(ms, shows, Math.max(shows + 50, bare)) ** (0.4 * p.breaks), 0.8 * Math.min(1, p.agitation) * smooth(along(ms, back + 100, flat) ** p.fills)],
  };
}

/**
 * One opening's or closing's own look: the vortex's shape, a little another each time; the way its tip leans (m, right and
 * up); the foam's pieces (how ragged, how fine); which side of the ring goes first (radians); the disc's middle for it (where
 * the last hole fills, or the first tears, in its radius) and how `long` that hole is (1 round, less longer); `seed`, its own
 * foam and billows, 0 to 1.
 */
export type Own = { shape: Shape; lean: { x: number; y: number }; patch: number; side: number; middle: [number, number]; long: number; seed: number };
/** How much each may differ from the next (its length and its head: how much less than the most). */
const VARIES = { length: 0.1, head: 0.08, neck: 0.1, lumps: 0.18, lumpSize: 0.16 } as const;
export function ownOf(at: number, p: VortexParams = VORTEX_DEFAULTS): Own {
  const random = seededRandom(Math.abs(Math.floor(Number.isFinite(at) ? at : 0)) % 2147483647, 811);
  const swing = () => 2 * random() - 1;
  const share = (by: number) => 1 + by * swing();
  const seed = random();
  // (The left or the right first, more or less level, as in the show.)
  const side = (random() < 0.5 ? 0 : Math.PI) + 0.75 * swing();
  const off = OFF * Math.sqrt(random());
  const about = 2 * Math.PI * random();
  // How spiky this one is, from none to all that is set (the owner's request, 2026-12-09).
  const spikes = 1 - p.spikyVaries * seededRandom(Math.floor(seed * 2147483646), 977)();
  return {
    shape: {
      length: SHAPE.length * p.length * Math.sqrt(p.size) * (1 - VARIES.length * random()),
      head: SHAPE.head * p.size * (1 - VARIES.head * random()),
      neck: SHAPE.neck * p.neck * Math.min(1.2, p.size) * share(VARIES.neck),
      lumps: 1.2 * p.billows * share(VARIES.lumps),
      lumpSize: 1.7 * share(VARIES.lumpSize),
      streaks: p.streaks,
      blue: clamp01(p.blue + 0.05 * swing()),
      frayed: p.frayed,
      fabric: p.fabric,
      merge: p.merge,
      patches: p.patches,
      detail: p.detail,
      sparkle: p.sparkle,
      fineness: p.fineness,
      flow: p.flow,
      widthBurst: p.widthBurst,
      widthOut: p.widthOut,
      widthBack: p.widthBack,
      widthIn: p.widthIn,
      baseWide: p.baseWide,
      baseLong: p.baseLong,
      baseCurve: p.baseCurve,
      baseBlend: p.baseBlend,
      bodyBulge: p.bodyBulge,
      bodyCover: p.bodyCover,
      bodySize: p.bodySize,
      bodyBase: p.bodyBase,
      bodySpeed: p.bodySpeed,
      headLong: p.headLong,
      uneven: p.uneven,
      foamDepth: p.foamDepth,
      foamSize: p.foamSize,
      foamBlue: p.foamBlue,
      foamLight: p.foamLight,
      foamRun: p.foamRun,
      foamSteel: p.foamSteel,
      foamTop: p.foamTop,
      foamSoft: p.foamSoft,
      foamFront: p.foamFront,
      spray: p.spray,
      sprayThick: p.sprayThick,
      sprayFine: p.sprayFine,
      crests: p.crests * spikes,
      crestsSize: p.crestsSize,
      crestsLean: p.crestsLean,
      crestsTorn: p.crestsTorn,
      crestsEnd: p.crestsEnd,
      spiky: p.spiky * spikes,
      spikySharp: p.spikySharp,
      spikySize: p.spikySize,
      spikyLean: p.spikyLean,
      spikyDown: p.spikyDown,
      spikyTorn: p.spikyTorn,
      spikyWhen: p.spikyWhen,
    },
    // (It leans to either side, and up more than down: below is the ground.)
    lean: { x: SHAPE.lean * swing(), y: SHAPE.lean * (random() - 0.12) },
    patch: FOAM.patch * share(0.25),
    side,
    middle: [off * Math.cos(about), off * Math.sin(about)],
    long: Math.max(0.2, 1 - FOAM.sides * share(0.3)),
    seed,
  };
}
/** How long the hole is that the white closes in on, for an opening's own `long`, coming this much from two sides. */
export const sided = (long: number, sides: number): number => Math.max(0.08, 1 - ((1 - long) * sides) / FOAM.sides);
const widest = (p: Widths) => Math.max(1, p.widthBurst, p.widthOut, p.widthBack, p.widthIn);
/** The biggest one may be, for its layer to have room. */
export const roomiest = (p: VortexParams): Pick<Shape, 'length' | 'head' | 'neck' | 'lumps'> & { lean: number } => ({
  length: SHAPE.length * p.length * Math.sqrt(p.size),
  head: SHAPE.head * p.size * widest(p),
  neck: SHAPE.neck * p.neck * Math.min(1.2, p.size) * (1 + VARIES.neck) * widest(p),
  lumps: 1.2 * p.billows * (1 + VARIES.lumps),
  lean: SHAPE.lean,
});
/** Its middle `z` m out, from the gate's: how much of the lean. */
export const leant = (z: number, length: number) => (Math.max(0, z) / length) ** 1.4;

/** How much of its width kills (its edges are foam), and how much of his height he is caught by, m over his feet. */
const CORE = 0.85;
const BODY = [0.2, 1.65] as const;
/**
 * Whether the vortex has him: his feet at `at` (m: lib/character/ground.ts), the gate's middle `centre` m over the ground,
 * `ms` into its opening. In the ring itself too; not behind it.
 */
export function caught(at: { x: number; y: number; z: number }, centre: number, ms: number, { lean, shape: p }: Pick<Own, 'lean' | 'shape'>): boolean {
  const reach = reachAt(ms, p);
  if (reach <= 0 || at.z < -0.6 || at.z > reach - 0.2) return false;
  const k = leant(at.z, p.length);
  const middle = centre + k * lean.y;
  const near = Math.min(at.y + BODY[1], Math.max(at.y + BODY[0], middle));
  return Math.hypot(at.x - k * lean.x, near - middle) < CORE * Math.max(at.z < 0.5 ? p.neck : 0, radiusAt(reach - Math.max(0, at.z), p, widthAt(ms, p)));
}

/** Under the sea it comes less far (the water holds it), and its bubbles rise for a while after, ms. */
const SEA_LENGTH = 0.6;
const BUBBLES = 2900;
export const inSea = (own: Own, sea: boolean): Own => (sea ? { ...own, shape: { ...own.shape, length: own.shape.length * SEA_LENGTH } } : own);
/** The last of it, or of its bubbles, ms from the opening. */
export const lastOf = (sea: boolean) => WHEN.flat + (sea ? BUBBLES : 0);

/** The opening a scene shows the vortex of: when it began (server time), and whether the gate is clear (no iris in its way). */
export type Vortex = { at: number; clear: boolean };
/** The kawoosh's light, against the event horizon's at its brightest. */
const PLUME_POWER = 0.8;
/** The kawoosh as a lamp `ms` after it began to open: how far out its middle is (m), how big, how bright (0: none), its colour. */
export function plumeLamp(vortex: Vortex | null, ms: number): { z: number; r: number; power: number } | null {
  if (!vortex?.clear) return null;
  const { shape } = ownOf(vortex.at);
  const out = reachAt(ms, shape);
  if (out <= 0.05) return null;
  const grown = Math.min(1, out / shape.length);
  return { z: 0.62 * out, r: shape.head * widthAt(ms, shape), power: PLUME_POWER * grown * (2 - grown) };
}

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
