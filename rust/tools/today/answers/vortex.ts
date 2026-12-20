// Today's wormhole as it opens and closes (web/src/lib/vortex.ts) and its surface's pure parts (web/src/lib/eventHorizon.ts), for rust/sim/src/vortex and
// horizon.rs to be held to (rust/sim/tests/vortex.rs). `vortex.jsonl`, a line an answer, `f` what it is of:
//   constants   the numbers the running game uses: the owner's saved ones (web/src/defaults/horizon.ts) over the code's own, and the code's own beside them;
//   inStep, passageOf, clearOf, horizonAlpha, waveUniforms   each at made-up asks;
//   set         a set of the vortex's settings (0: the game's; 1 to 100: each between its slider's ends, by seeded chance), an opening's own look by it, and
//               what hangs on those alone;
//   opening, closing   every rule that takes a moment, at it: the game's settings every 10 ms from 200 ms before to 200 ms past the end, the other sets at
//               60 and 30 moments by seeded chance;
//   placed      its puffs and its column's bubbles, whole, at fewer moments.
import { seededRandom, TIMINGS } from '../../../../packages/shared/src/index.ts';
import * as V from '../../../../web/src/lib/vortex.ts';
import * as H from '../../../../web/src/lib/eventHorizon.ts';
import type { Out } from './out.ts';

type P = V.VortexParams;
const KEYS = Object.keys(V.VORTEX_DEFAULTS) as (keyof P)[];
const SLIDERS = new Map(Object.values(V.VORTEX_SLIDERS).flatMap((g) => [...g.looks, ...g.behaves]).map((s) => [s.key, s]));
const CALM = [0.4, 0.64, 1.1] as [number, number, number];

/** The numbers of a value, in the order it holds them: yes and no as 1 and 0, nothing as none. */
function flat(v: unknown, into: number[] = []): number[] {
  if (typeof v === 'number') into.push(v);
  else if (typeof v === 'boolean') into.push(Number(v));
  else if (ArrayBuffer.isView(v)) for (const x of v as Float32Array) into.push(x);
  else if (Array.isArray(v)) for (const x of v) flat(x, into);
  else if (v && typeof v === 'object') for (const x of Object.values(v)) flat(x, into);
  return into;
}

function opening(n: number, ms: number, p: P, own: V.Own, disc: number, centre: number, spots: number[][]) {
  const s = own.shape;
  const look = V.discAt('opening', ms, p);
  return {
    f: 'opening',
    n,
    ms,
    v: {
      disc: flat(look),
      glow: flat(V.glowOf(look, CALM)),
      flecks: [V.flecksAt(ms, p)],
      swell: V.swellAt(ms, p),
      pull: V.pullAt(ms, s),
      pulled: V.pulledAt(ms, s, p),
      stir: flat(V.stirAt(ms, p)),
      smear: [...V.smearAt(ms, s, p.motion), ...V.smearAt(ms, s, 1)],
      discSmear: [...V.discSmear(ms, s, p.motion), ...V.discSmear(ms, s, 1)],
      haze: [V.hazeAt(ms)],
      melt: [V.meltAt(ms)],
      joined: [V.joinedAt(ms)],
      reach: [V.reachAt(ms, s)],
      width: [V.widthAt(ms, s), V.widthAt(ms, p)],
      flux: [V.fluxAt(ms, s)],
      turbulent: [V.turbulentAt(ms)],
      torn: [V.tornAt(ms, s.spikyWhen), V.tornAt(ms, 0.35)],
      bend: V.bendAt(ms, s, disc, p),
      whirl: V.whirlAt(ms, p),
      clear: [V.clearAt('opening', ms, p), V.clearAt('opening', ms, p, true)],
      behind: flat(V.behindAt(ms, s, disc, p)),
      base: flat(V.baseAt(s, V.widthAt(ms, s), V.reachAt(ms, s), disc)),
      caught: spots.map(([x, y, z]) => Number(V.caught({ x: x!, y: y!, z: z! }, centre, ms, own))),
      lamp: flat(V.plumeLamp({ at: 1765000000000 + 977 * n, clear: true }, ms)),
    },
  };
}
const closing = (n: number, ms: number, p: P) => ({
  f: 'closing',
  n,
  ms,
  v: { disc: flat(V.discAt('closing', ms, p)), whiten: flat(V.whitenAt(ms, p)), clear: [V.clearAt('closing', ms, p)] },
});
function placed(n: number, ms: number, own: V.Own, disc: number) {
  const reach = V.reachAt(ms, own.shape);
  const told = (count: number, into: Float32Array, from = 0) => [count, ...into.subarray(from * V.PUFF_FLOATS, (from + count) * V.PUFF_FLOATS)];
  const [a, b, c] = [new Float32Array(V.PUFFS * V.PUFF_FLOATS), new Float32Array(V.BOILS * V.PUFF_FLOATS), new Float32Array((V.BOILS + 3) * V.PUFF_FLOATS)];
  return { f: 'placed', n, ms, puffs: told(V.placePuffs(V.puffsOf(own), own, ms, reach, a), a), boils: told(V.placeBoils(own, ms, reach, disc, b), b), rounded: told(V.placeBoils(own, ms, reach, disc, c, 3, true), c, 3) };
}

function constants() {
  const h = H.HORIZON_DEFAULTS;
  return {
    f: 'constants',
    timings: [TIMINGS.openSound, TIMINGS.open, TIMINGS.kawoosh, TIMINGS.close],
    openAt: V.OPEN_AT,
    when: Object.values(V.WHEN),
    whenKeys: Object.keys(V.WHEN),
    shuts: Object.values(V.SHUTS),
    shutsKeys: Object.keys(V.SHUTS),
    keys: KEYS,
    vortex: KEYS.map((k) => V.VORTEX_DEFAULTS[k]),
    phases: V.PHASES,
    cap: V.CAP,
    narrows: V.NARROWS,
    puffs: V.PUFFS,
    puffFloats: V.PUFF_FLOATS,
    rough: V.ROUGH,
    boils: V.BOILS,
    whiteGlow: V.WHITE_GLOW,
    deep: V.DEEP,
    horizon: [H.HORIZON.cx, H.HORIZON.cy, H.HORIZON.r],
    fades: [H.FADE_IN_MS, H.FADE_OUT_MS],
    maxWaves: H.MAX_WAVES,
    waveSeconds: H.WAVE_SECONDS,
    surfaceKeys: Object.keys(h),
    surface: Object.values(h),
    uniforms: H.HORIZON_UNIFORMS,
  };
}

/** What hangs on a set alone. */
function setOf(n: number, p: P, at: number, disc: number, centre: number, spots: number[][], random: () => number) {
  const own = V.ownOf(at, p);
  const s = own.shape;
  return {
    f: 'set',
    n,
    p: KEYS.map((k) => p[k]),
    at,
    disc,
    centre,
    spots,
    own: flat(own),
    sea: flat(V.inSea(own, true)),
    roomiest: flat(V.roomiest(p)),
    deep: (Object.keys(V.DEEP) as (keyof typeof V.DEEP)[]).map((k) => V.deepAt(k, p)),
    last: [V.lastOf(false), V.lastOf(true)],
    sided: Array.from({ length: 6 }, () => [random(), 0.9 * random()]).map(([long, sides]) => [long, sides, V.sided(long!, sides!)]),
    leant: Array.from({ length: 6 }, () => [10 * random() - 1, 2 + 8 * random()]).map(([z, length]) => [z, length, V.leant(z!, length!)]),
    radius: Array.from({ length: 20 }, () => [9 * random() - 0.5, 0.05 + 1.45 * random()]).map(([back, wide]) => [back, wide, V.radiusAt(back!, s, wide), V.radiusAt(back!, { head: s.head, neck: s.neck }), V.radiusAt(0, s)]),
    puffs: n < 3 ? flat(V.puffsOf(own)) : [],
  };
}

export function vortex(out: Out): void {
  const put = out.lines('vortex');
  put(constants());
  const random = seededRandom(2026, 41);
  const moments = () => [0, ...Array.from({ length: 9 }, () => Math.round(8000 * random()))];
  for (let k = 0; k < 20; k++) {
    const [opens, shuts] = [k ? moments() : Object.values(V.WHEN), k ? moments().slice(0, 5) : Object.values(V.SHUTS)];
    const named = <T extends object>(like: T, of: number[]) => Object.fromEntries(Object.keys(like).map((key, i) => [key, of[i]])) as T;
    const stepped = V.inStep(named(V.WHEN, opens), named(V.SHUTS, shuts));
    put({ f: 'inStep', opens, shuts, v: [...Object.values(stepped.opens), ...Object.values(stepped.shuts)] });
  }
  const PHASES = ['idle', 'dialing', 'encoding', 'locked', 'opening', 'open', 'closing', 'failing', 'resetting'] as const;
  type Gate = NonNullable<Parameters<typeof V.clearOf>[1]>;
  for (const phase of PHASES) {
    const since = Math.round(1765000000000 + 1e6 * random());
    put({ f: 'passageOf', phase, since, v: flat(Object.values(V.passageOf({ phase, since } as Gate) ?? {}).map((x) => (x === 'opening' ? 0 : x === 'closing' ? 1 : x))) });
  }
  put({ f: 'passageOf', phase: null, since: 0, v: [] });
  for (let k = 0; k < 200; k++) {
    const since = 1765000000000 + Math.floor(3 * random()) * 5000;
    const phase = k % 9 === 8 ? null : PHASES[Math.floor(random() * PHASES.length)]!;
    const iris = random() < 0.3 ? null : { closed: random() < 0.4, movingUntil: random() < 0.4 ? since + 900 : null };
    const gate = phase ? ({ phase, since, iris } as Gate) : null;
    const was = random() < 0.25 ? null : { at: 1765000000000 + Math.floor(3 * random()) * 5000 - (random() < 0.5 ? V.OPEN_AT : 0), clear: random() < 0.6 };
    put({ f: 'clearOf', was: was && [was.at, was.clear], phase, since, iris: iris && [iris.closed, iris.movingUntil], v: flat(V.clearOf(was, gate)) });
  }
  for (let k = 0; k < 200; k++) {
    const [since, until] = [900 * random() - 200, random() < 0.3 ? null : 1100 * random() - 200];
    put({ f: 'horizonAlpha', since, until, v: [H.horizonAlpha(since, until)] });
  }
  for (let k = 0; k < 60; k++) {
    const now = 20000 + 9000 * random();
    const waves = Array.from({ length: Math.floor(8 * random()) }, () => ({ x: 2 * random() - 1, y: 2 * random() - 1, at: now - 4000 * random() + 300, ...(random() < 0.5 ? { strong: 0.2 + 2 * random() } : {}) }));
    put({ f: 'waveUniforms', now, waves: waves.map((w) => [w.x, w.y, w.at, w.strong ?? null]), v: flat(H.waveUniforms(waves, now)) });
  }

  const [ends, shut] = [V.WHEN.calm + 200, V.SHUTS.gone + 200];
  for (let n = 0; n <= 100; n++) {
    const p = { ...V.VORTEX_DEFAULTS };
    if (n) for (const k of KEYS) {
      const s = SLIDERS.get(k);
      if (s) p[k] = s.min + (s.max - s.min) * random();
    }
    const at = 1765000000000 + Math.floor(1e9 * random());
    const [disc, centre] = [n ? 2.4 + 0.6 * random() : 2.64, 2.9];
    const spots = Array.from({ length: 4 }, () => [5 * random() - 2.5, 2.5 * random(), 9 * random() - 1]);
    const own = V.ownOf(at, p);
    put(setOf(n, p, at, disc, centre, spots, random));
    const open = n ? Array.from({ length: 60 }, () => -200 + (ends + 200) * random()) : Array.from({ length: (ends + 200) / 10 + 1 }, (_, i) => -200 + 10 * i);
    for (const ms of open) put(opening(n, ms, p, own, disc, centre, spots));
    const close = n ? Array.from({ length: 30 }, () => -200 + (shut + 200) * random()) : Array.from({ length: (shut + 200) / 10 + 1 }, (_, i) => -200 + 10 * i);
    for (const ms of close) put(closing(n, ms, p));
    const out = (share: number) => V.WHEN.burst + (V.WHEN.flat - V.WHEN.burst) * share;
    const some = n ? (n <= 30 ? [out(random())] : []) : Array.from({ length: 20 }, (_, i) => out(-0.02 + (1.04 * i) / 19));
    for (const ms of some) put(placed(n, ms, own, disc));
  }
}
