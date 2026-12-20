// The Stargate's own light on its world as today's Play in 3D tells every program of it (web/src/tuner/camera/lamps.ts `gateNumbers`, the block `Gate_`),
// for rust/sim/src/gate_light.rs to be held to (rust/sim/tests/gate_light.rs). `gateLight.jsonl`, a line an answer, `f` what it is of:
//   constants   the numbers it runs by, and the gate's middle on each footing;
//   case        a state of the gate (`in`: the chevrons lit, the wormhole, its kawoosh, the server's time, the footing, the surface's light as said,
//               how open the eye is, what is molten), the block's numbers as written (`block`, 92 of 32 bits), what the eye's meter takes of it at some
//               eyes (`pool`: the eye, then the three), the light at some places facing some ways from that block (`at`: the place, the way, its blue, its
//               orange), and whether the event horizon is drawn (`drawn`);
//   meter, average, color, iris, shown   lib/horizonGlow.ts's pure parts: the flicker as it is measured.
// How: the block is `gateNumbers` itself, the light at a place `gateLightAt` itself, each lamp's part today's own (`gateLights`, `shineOf`, `onWorld`,
// `lightingNow`, `glowColor`, `glowNow` after `publishGlow`, `plumeLamp`). What joins them is gateWorld.ts's `prepare` (from `const color = glowColor()` to
// `this.lit = ...`), `lampsNow` and `poolAt`, methods of a class that cannot be made without a card: their lines are written again here, word for word
// but for `this`; so are `lowFor` and `centreFor` (not exported, or in that file), and `shown`'s one line of horizonGlow.ts with its clock passed.
// The surface's light while it opens or closes is what lib/glHorizon.ts says then (`glowOf(discAt(...))`, shown whole); once calm, a `GlowMeter` fed
// made-up pictures' means (in the game they are read back from the card). The sea is not here: nothing of the light reads it (`plumeLamp` takes the
// opening's own look out of the water).
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { RAISED } from '../../../../web/src/lib/gate3d/layout.ts';
import { CHEVRON_CENTERS, CHEVRON_LIGHT, gateLights } from '../../../../web/src/lib/gateLight.ts';
import { lightingNow, onWorld } from '../../../../web/src/lib/gateLighting.ts';
import { HORIZON_RADIUS, centreOf, shineOf } from '../../../../web/src/lib/gateShine.ts';
import { PLUME_COLOR } from '../../../../web/src/lib/gateSpill.ts';
import * as G from '../../../../web/src/lib/horizonGlow.ts';
import { PLATFORM } from '../../../../web/src/lib/mount.ts';
import { RAMP } from '../../../../web/src/lib/sgcRamp.ts';
import { SHUTS, VORTEX_DEFAULTS, WHEN, discAt, glowOf, plumeLamp, type Passage, type Vortex } from '../../../../web/src/lib/vortex.ts';
import * as L from '../../../../web/src/tuner/camera/lamps.ts';
import type { Out } from './out.ts';

type V3 = [number, number, number];
type Footing = 'ramp' | 'buried' | 'sgc' | 'floor';
type Lava = readonly (readonly [number, number, number, number])[];
type Case = { name: string; lit: number; lock: boolean; passage: Passage | null; vortex: Vortex | null; ms: number; footing?: Footing; glow: G.HorizonGlow | null; open: number; lava: Lava };

/** gateWorld.ts's own. */
const centreFor = (footing: Footing = 'buried') => centreOf(footing, RAISED);
const lowFor = (footing: Footing = 'buried') => (footing === 'ramp' ? PLATFORM.height : footing === 'sgc' ? RAMP.top : 0);

/** The eyes the meter is asked at, and the places and ways the light is. */
const EYES: V3[] = [[0, 1.7, 6], [2.5, 1.7, 3], [-4, 0.4, 14], [1, 2.2, -5], [0, 1.7, 0.4], [30, 6, 55], [-20, 3, 75], [0, 80, 70], [0.3, 3.1, 1.2], [-7, 1.7, -0.2]];
const PLACES: [V3, V3][] = [
  [[0, 0, 5], [0, 1, 0]], [[3, 0, 2], [0, 1, 0]], [[-2, 0.5, 9], [0.6, 0.8, 0]], [[0, 0, -4], [0, 1, 0]], [[1.5, 2, 1], [0, 0, -1]], [[0, 0, 62], [0, 0.6, -0.8]],
  [[-3.6, 4.1, 0.2], [0, 0, 1]], [[0, 7.2, 0.05], [0, -1, 0]], [[60, 0, 80.5], [0, 1, 0]], [[12, 1, -30], [0, 0.8, 0.6]],
];

function told(c: Case) {
  const now = { footing: c.footing, lit: c.lit, lockLit: c.lock, passage: c.passage, vortex: c.vortex, ms: c.ms };
  // (lib/horizonGlow.ts: what the surface said last, here by hand.)
  G.publishGlow(c.glow);
  // gateWorld.ts `prepare`.
  const { passage, vortex, ms } = now;
  const color = G.glowColor().map((v) => v * G.FLICKER_MAX) as G.Rgb01;
  const lights = gateLights(now.lit, now.lockLit, !!passage, vortex);
  const footing = now.footing ?? 'buried';
  const world = shineOf(lights, footing, 1, color, RAISED, onWorld(lightingNow()));
  const lit = world ? { world, vortex, level: Math.min(1, G.glowNow() / G.FLICKER_MAX), ms } : null;
  // gateWorld.ts `lampsNow`.
  const lampsNow = (): L.GateLampsNow | null => {
    if (!lit) return null;
    const { world } = lit;
    return {
      centre: world.centre,
      low: lowFor(now.footing),
      horizon: world.horizon ? { level: lit.level, color: G.glowColor() } : null,
      plume: world.horizon ? plumeLamp(lit.vortex, lit.ms - (lit.vortex?.at ?? 0)) : null,
      chevrons: world.chevrons as unknown as V3[],
      waves: world.waves,
    };
  };
  // gateWorld.ts `poolAt`.
  const poolAt = (eye: V3): V3 => {
    const numbers = L.gateNumbers(lampsNow(), Math.PI);
    const to = [-eye[0], centreFor(now.footing) - eye[1], -eye[2]];
    const l = Math.hypot(...to) || 1;
    const { blue, orange } = L.gateLightAt(numbers, eye, [to[0]! / l, to[1]! / l, to[2]! / l]);
    return blue.map((v, i) => (v + orange[i]!) * 0.5) as unknown as V3;
  };
  // glTrial.ts: `this.gateLamps.set(gateHere() ? this.gate.lampsNow() : null, this.eyeOpen, this.lavaNow)`.
  const block = L.gateNumbers(lampsNow(), c.open, c.lava);
  return {
    f: 'case',
    name: c.name,
    in: { lit: c.lit, lock: c.lock, passage: c.passage, vortex: c.vortex, ms: c.ms, footing: c.footing ?? null, glow: c.glow, open: c.open, lava: c.lava },
    block,
    pool: EYES.map((eye) => [...eye, ...poolAt(eye)]),
    at: PLACES.map(([at, n]) => {
      const { blue, orange } = L.gateLightAt(block, at, n);
      return [...at, ...n, ...blue, ...orange];
    }),
    // gateWorld.ts `prepare`: whether its renderer is there.
    drawn: !!(passage && (passage.kind === 'opening' || ms - passage.at < SHUTS.gone)),
  };
}

/** The surface's light as lib/glHorizon.ts says it while it opens or closes, shown whole. */
const foam = (kind: Passage['kind'], since: number): G.HorizonGlow => {
  const g = glowOf(discAt(kind, since, VORTEX_DEFAULTS), G.DEFAULT_GLOW_COLOR);
  return { color: g.color as G.Rgb01, level: g.level };
};

function cases(): Case[] {
  const rand = seededRandom(20261220, 7);
  const day = Math.PI * L.SUN_LUX;
  const out: Case[] = [];
  const dark = { passage: null, vortex: null, glow: null, lava: [] as Lava };
  const T = 1765000000000;
  out.push({ name: 'idle', lit: 0, lock: false, ms: T, open: day, ...dark });
  out.push({ name: 'idle, the eye half shut', lit: 0, lock: false, ms: T, open: 0.37, ...dark });
  out.push({ name: 'idle, a light said', lit: 0, lock: false, ms: T, open: day, ...dark, glow: { color: [0.4, 0.64, 1.1], level: 1 } });
  // Its chevrons lighting one by one, then the top one; on each footing.
  const FEET: (Footing | undefined)[] = [undefined, 'buried', 'ramp', 'sgc', 'floor'];
  for (let n = 1; n <= 8; n++) out.push({ name: `${n} chevrons`, lit: n, lock: false, ms: T + 900 * n, open: [day, 1000, 0.37, 250_000][n % 4]!, footing: FEET[n % 5], ...dark });
  for (const footing of FEET) out.push({ name: `locked, ${footing}`, lit: 6, lock: true, ms: T, open: day, footing, ...dark });
  for (const footing of FEET) out.push({ name: `all nine, ${footing}`, lit: 8, lock: true, ms: T, open: 5000, footing, ...dark });
  out.push({ name: 'the top one alone', lit: 0, lock: true, ms: T, open: day, ...dark });
  out.push({ name: 'more than eight, fewer than none', lit: 12, lock: false, ms: T, open: day, ...dark }, { name: 'fewer than none', lit: -3, lock: true, ms: T, open: day, ...dark });
  // Opening, at each stage of the kawoosh: three openings (each its own vortex), one with an iris in the way.
  const SINCE = [0, 150, 380, 820, 1330, 1700, 1760, 1761, 1800, 1900, 2100, 2300, 2520, 2600, 2730, 3000, 3300, 3569, 3570, 4000, 5910, 7089];
  const AT = [T, T + 123_457, 12_345, T + 86_400_000 * 3 + 0.5];
  SINCE.forEach((since, k) => {
    const at = AT[k % 3]!;
    out.push({ name: `opening, ${since} ms`, lit: 7, lock: true, passage: { kind: 'opening', at }, vortex: { at, clear: true }, ms: at + since, footing: FEET[k % 5], glow: foam('opening', since), open: day, lava: [] });
  });
  for (const since of [1900, 2520, 3000]) {
    out.push({ name: `opening behind an iris, ${since} ms`, lit: 7, lock: true, passage: { kind: 'opening', at: T }, vortex: { at: T, clear: false }, ms: T + since, glow: foam('opening', since), open: day, lava: [] });
    out.push({ name: `opening, no vortex kept, ${since} ms`, lit: 7, lock: true, passage: { kind: 'opening', at: T }, vortex: null, ms: T + since, glow: foam('opening', since), open: 2000, lava: [] });
    out.push({ name: `opening, nothing said of its light, ${since} ms`, lit: 7, lock: true, passage: { kind: 'opening', at: AT[3]! }, vortex: { at: AT[3]!, clear: true }, ms: AT[3]! + since, glow: null, open: day, lava: [] });
    out.push({ name: `opening, the top chevron dark, ${since} ms`, lit: 0, lock: false, passage: { kind: 'opening', at: AT[3]! }, vortex: { at: AT[3]!, clear: true }, ms: AT[3]! + since, footing: 'floor', glow: foam('opening', since), open: 40_000, lava: [] });
  }
  // Open and calm: its light measured, picture after picture; several clocks, eyes and footings; molten rock round the eye.
  const meter = new G.GlowMeter();
  const lavas: Lava[] = [[], [[12, -1.5, 30, 256]], Array.from({ length: 11 }, (_, i) => [16 * i - 80, -2 + 0.3 * i, 48 - 7 * i, 256 * (1 + (i % 3))] as const)];
  for (let k = 0; k < 16; k++) {
    const glow = meter.add([0.2 + 0.1 * rand(), 0.33 + 0.16 * rand(), 0.55 + 0.3 * rand()], k ? 0.05 + 0.4 * rand() : 0);
    const at = AT[k % 4]!;
    const since = WHEN.calm + Math.floor(rand() * 2_000_000_000) / 1000;
    out.push({ name: `open, ${since} ms`, lit: 7, lock: true, passage: { kind: 'opening', at }, vortex: { at, clear: k % 5 !== 4 }, ms: at + since, footing: FEET[k % 5], glow, open: [day, 1000, 0.37, 250_000, 31.4][k % 5]!, lava: lavas[k % 3]! });
  }
  out.push({ name: 'open, the iris shut', lit: 7, lock: true, passage: { kind: 'opening', at: T }, vortex: { at: T, clear: true }, ms: T + 60_000, glow: { color: [0.41, 0.66, 1.1], level: 0 }, open: day, lava: [] });
  out.push({ name: 'open, at its brightest', lit: 7, lock: true, passage: { kind: 'opening', at: T }, vortex: { at: T, clear: true }, ms: T + 60_000, glow: { color: [0.41, 0.66, 1.1], level: G.FLICKER_MAX }, open: day, lava: [] });
  out.push({ name: 'open, brighter than may be', lit: 7, lock: true, passage: { kind: 'opening', at: T }, vortex: { at: T, clear: true }, ms: T + 60_000, glow: { color: [0, 0, 0], level: 3 }, open: day, lava: [] });
  // Closing: its chevrons still lit, then gone.
  for (const since of [0, 10, 1000, 2140, 2160, 2400, 2610, SHUTS.gone - 1, SHUTS.gone, SHUTS.gone + 500])
    out.push({ name: `closing, ${since} ms`, lit: since < 2400 ? 7 : 0, lock: since < 2400, passage: { kind: 'closing', at: T }, vortex: null, ms: T + since, footing: FEET[since % 5], glow: foam('closing', since), open: day, lava: [] });
  return out;
}

export function gateLight(out: Out): void {
  const put = out.lines('gateLight');
  put({
    f: 'constants',
    v: {
      glows: L.GLOWS, horizonCd: L.HORIZON_CD, kawooshCd: L.KAWOOSH_CD, chevronCd: L.CHEVRON_CD, points: L.GATE_POINTS, sunLux: L.SUN_LUX, mostLava: L.MOST_LAVA,
      radius: HORIZON_RADIUS, raised: RAISED, centers: CHEVRON_CENTERS, chevronLight: CHEVRON_LIGHT.split(',').map(Number), plumeColor: PLUME_COLOR,
      waves: onWorld(lightingNow()).waves, peak: G.GLOW_PEAK, gain: G.FLICKER_GAIN, min: G.FLICKER_MIN, max: G.FLICKER_MAX, calm: G.DEFAULT_GLOW_COLOR,
      centres: (['ramp', 'buried', 'sgc', 'floor'] as const).map((f) => centreFor(f)),
    },
  });
  for (const c of cases()) put(told(c));
  G.publishGlow(null);
  // lib/horizonGlow.ts's pure parts.
  const rand = seededRandom(20261220, 8);
  for (let n = 0; n < 4; n++) {
    const meter = new G.GlowMeter();
    const first = meter.glow();
    const adds = Array.from({ length: 40 }, (_, k) => {
      const dim = n === 3 && k > 20 ? 0 : 1;
      const avg: G.Rgb01 = [dim * (0.1 + 0.3 * rand()), dim * (0.2 + 0.4 * rand()), dim * (0.3 + 0.7 * rand())];
      const dt = k % 9 === 8 ? -0.2 : rand() * [0.1, 1, 6, 0.02][n]!;
      const g = meter.add(avg, dt);
      return [...avg, dt, ...g.color, g.level];
    });
    put({ f: 'meter', first: [...first.color, first.level], adds });
  }
  for (const size of [2, 5, 16]) {
    const pixels = Uint8Array.from({ length: size * size * 4 }, () => Math.floor(256 * rand()));
    put({ f: 'average', size, pixels, v: G.discAverage(pixels, size) });
  }
  for (const c of [[0, 0, 0], [0.2, 0.33, 0.61], [1.3, 0.2, 0.1], [0, 0, 1e-9], [-1, -2, -3], [0.07, 0.9, 0.9]] as G.Rgb01[]) put({ f: 'color', c, v: G.lightColor(c) });
  for (const since of [-50, 0, 1, 750, 1500, 2999, 3000, 9000, Infinity]) put({ f: 'iris', since, v: [G.pastIris(true, since), G.pastIris(false, since)] });
  // (`shown`, its one line with the clock passed: `iris` and `current` are the module's own, kept from sight.)
  const IRIS_MS = 3000;
  const shown = (current: G.HorizonGlow | null, iris: { closed: boolean; at: number }, clock: number): G.HorizonGlow | null => (current && iris.at + IRIS_MS > clock ? { ...current, level: current.level * G.pastIris(iris.closed, clock - iris.at) } : current && iris.closed ? { ...current, level: 0 } : current);
  for (const closed of [true, false])
    for (const since of [0, 400, 2999, 3000, 3001, Infinity])
      for (const current of [null, { color: [0.4, 0.64, 1.1], level: 1.2 }] as (G.HorizonGlow | null)[]) put({ f: 'shown', closed, since, current, v: shown(current, { closed, at: since === Infinity ? -Infinity : 1000 - since }, 1000) });
}
