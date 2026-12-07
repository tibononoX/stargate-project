// The violent worlds' storms (the owner, 2026-12-07: "the soundscape doesn't reflect super heavy mean storms, it's too gentle
// and not scary enough, doesn't sound super dangerous; in normal storms etc tho it's really good"). Shared `stormPower` goes up
// to 5: winds of 50 m/s with gusts over 100, 270 mm of rain an hour. Everything else in the soundscape is measured against an
// ordinary gale (22 m/s) and stays at its ceiling there; this is what comes on top, only past what an ordinary world's worst
// storm can do, so those stay as they are (score.ts `furyOf`: how far past it a storm is). Nothing recorded. Pure: the loops and
// the events, made in the worker (render.ts); played by tempestVoices.ts.
//
// What people who have been through one tell of: a roar like a freight train that never stops, felt as much as heard; a howl
// that climbs with each gust, then goes on climbing; the gusts landing like blows; the rain flung in sheets; things breaking.
import { seededRandom } from '@stargate/shared/random';
import { GALE } from './plants.ts';
import { Field, between, even, place, scaled } from './waterDrops.ts';

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const clamp01 = (v: number) => clamp(v, 0, 1);

/** How much louder than an ordinary gale this wind is (dB): 8 at 50 m/s, 12 at 80, no more; a lull's, less. */
export const overGale = (speed: number) => clamp(22 * Math.log10(Math.max(1, speed) / GALE), -4, 12);
/**
 * How loud a violent storm's wind is (dB, 0 at 50 m/s): far more between a lull and a squall than an ordinary gale's (the owner, 2026-12-07: "the gusts
 * need to be more obvious"): a lull at 25 m/s is 10 dB down, a squall at 85 is 8 up, a great one 9.5, as much as there is room for.
 */
export const blowing = (speed: number) => clamp(34 * Math.log10(Math.max(1, speed) / 50), -15, 9.5);
/** The tempest's level (a bed's) in the wind of the moment. */
export const tempestLevel = (fury: number, speed: number) => 0.48 * Math.sqrt(clamp01(fury)) * 10 ** (blowing(speed) / 20);
/** What a gale already shakes (trees, sand, the sea), shaken harder: a factor on its level. */
export const shaken = (fury: number, speed: number) => 10 ** ((clamp01(fury) * (2 + 0.6 * overGale(speed))) / 20);

// ------------------------------------------------------------------------------------------ loops

/** The roar, the driven rain, the sky's growl, big hailstones shattering: their loops (s) and rates (Hz; 0: the context's own). */
export const TEMPEST_LOOPS = { roar: { seconds: 14, rate: 16000 }, lash: { seconds: 9, rate: 0 }, growl: { seconds: 37, rate: 8000 }, shatter: { seconds: 8, rate: 0 } } as const;
export type TempestLoop = keyof typeof TEMPEST_LOOPS;
export const isTempestLoop = (name: string): name is TempestLoop => name in TEMPEST_LOOPS;

/** Bumps over a loop, wrapping round its end: `perSecond` of them, each `length` s long, few of them big. */
function bumps(n: number, rate: number, random: () => number, perSecond: number, length: readonly [number, number]): Float32Array {
  const out = new Float32Array(n);
  for (let k = Math.round((perSecond * n) / rate); k > 0; k--) {
    const start = Math.floor(random() * n);
    const size = Math.round(scaled(random, ...length) * rate);
    const a = Math.min(1.6, 0.18 * random() ** -0.6);
    for (let i = 0; i < size; i++) out[(start + i) % n]! += a * Math.sin(Math.PI * (i / size) ** 0.6) ** 2;
  }
  return out;
}

/** The freight train: deep noise beaten by the eddies, five or six a second, so hard that it growls. */
function roar(rate: number, seconds: number, random: () => number): [Float32Array, Float32Array] {
  const n = Math.round(rate * seconds);
  const fade = rate >> 1;
  const deep = (low: number, high: number) => {
    const x = new Float32Array(n + fade);
    const [k, c] = [1 - Math.exp((-2 * Math.PI * high) / rate), 1 - Math.exp((-2 * Math.PI * low) / rate)];
    let [a, b, s] = [0, 0, 0];
    for (let i = -2000; i < x.length; i++) {
      a += k * (random() * 2 - 1 - a);
      b += k * (a - b);
      s += c * (b - s);
      if (i >= 0) x[i] = b - s;
    }
    let e = 0;
    for (const v of x) e += v * v;
    const g = 1 / Math.sqrt(e / x.length);
    for (let i = 0; i < fade; i++) x[i] = x[i]! * Math.sqrt(i / fade) + x[n + i]! * Math.sqrt(1 - i / fade);
    return x.subarray(0, n).map((v) => v * g);
  };
  const [both, beaten] = [deep(38, 130), bumps(n, rate, random, 5.5, [0.07, 0.6])];
  const side = () => {
    const [own, body, swell] = [deep(45, 210), deep(120, 620), bumps(n, rate, random, 3.5, [0.12, 0.9])];
    return both.map((v, i) => {
      const a = 0.3 + 0.75 * beaten[i]! + 0.6 * swell[i]!;
      return Math.tanh(1.1 * a * (0.8 * v + 0.75 * own[i]!)) + 0.3 * a * body[i]!;
    });
  };
  return even({ left: side(), right: side() }, 13);
}

/** Rain flung flat by the gusts: sheets of it whipping past and breaking on everything, its drops stinging. */
function lash(field: Field, seconds: number) {
  const { random } = field;
  for (let k = Math.round(4.2 * seconds); k > 0; k--) {
    const at = random() * seconds;
    const pan = between(random, -0.9, 0.9);
    const a = between(random, 0.25, 1, 1.4);
    const length = scaled(random, 0.14, 0.8);
    const high = scaled(random, 4500, 10000);
    field.rub(at, length, 1.6 * a, pan, scaled(random, 700, 1900), high, (u) => Math.min(1, 6 * u) ** 2 * (1 - u) ** 1.6, 0.5, scaled(random, 60, 260));
    for (let d = Math.round(26 * a); d > 0; d--) field.burst(at + length * (0.1 + 0.7 * random()), a * between(random, 0.2, 1.1, 2), clamp(pan + between(random, -0.35, 0.35), -1, 1), scaled(random, 0.0003, 0.0016), 1300, high);
  }
  for (let k = Math.round(110 * seconds); k > 0; k--) field.burst(random() * seconds, between(random, 0.08, 0.5, 2), between(random, -1, 1), scaled(random, 0.0003, 0.0012), 1800, 9000);
}

/** The whole sky flashing within itself, near and far: one rumble running into the next, never quite still. */
function growl(field: Field, seconds: number) {
  const { random } = field;
  for (let k = Math.round(seconds / 2.1); k > 0; k--) {
    const from = random() * seconds;
    const pan = between(random, -0.9, 0.9);
    const a = between(random, 0.25, 1, 1.3);
    const high = scaled(random, 70, 240);
    const peals = 5 + Math.floor(12 * random());
    for (let p = 0, t = from; p < peals; p++, t += scaled(random, 0.12, 1.1)) {
      field.burst(t, a * between(random, 0.25, 1) * (1 - (0.75 * p) / peals), clamp(pan + between(random, -0.3, 0.3), -1, 1), scaled(random, 0.25, 1.1), 24, high * between(random, 0.7, 1.2), scaled(random, 0.04, 0.35));
    }
  }
}

/**
 * Hailstones of 3 to 6 cm landing close by on the ice lying there: each a crack as sharp as a shot, the stone bursting into
 * crumbs that skitter off, a bounce or two; high and quick, hardly a thud (the owner: a heavy hailstorm "sounds much higher pitched and fast paced").
 */
function shatter(field: Field, seconds: number) {
  const { random } = field;
  for (let k = Math.round(120 * seconds); k > 0; k--) {
    const at = random() * seconds;
    const { pan, gain } = place(random, 2.2, 9);
    const a = gain * between(random, 0.4, 1);
    const f = scaled(random, 1500, 3600);
    const crack = (t: number, loud: number) => {
      field.burst(t, 3.2 * loud, pan, scaled(random, 0.0007, 0.002), 900, 13000, 0.00006);
      field.knock(t, 1.1 * loud, pan, [[f * between(random, 0.94, 1.06), 2.6, 1], [f * between(random, 1.5, 1.9), 3, 0.7], [0.36 * f, 1.4, 0.5]]);
    };
    crack(at, a);
    for (let c = 4 + Math.floor(12 * random()); c > 0; c--) field.burst(at + 0.05 * random() ** 1.6, a * between(random, 0.08, 0.6, 2), clamp(pan + between(random, -0.3, 0.3), -1, 1), scaled(random, 0.0002, 0.0008), 3200, 13000);
    if (random() < 0.45) crack(at + between(random, 0.035, 0.11), a * between(random, 0.1, 0.3));
  }
}

/** One of the loops, at its own rate or the context's (`rate`). */
export function tempestLoop(name: TempestLoop, rate: number, random: () => number): { channels: [Float32Array, Float32Array]; rate: number } {
  const { seconds, rate: own } = TEMPEST_LOOPS[name];
  const at = own || rate;
  if (name === 'roar') return { channels: roar(at, seconds, random), rate: at };
  const field = new Field(at, seconds, random);
  ({ lash, growl, shatter })[name](field, seconds);
  // (The hail's cracks well rounded off: as hard to the ear, and room left for its sheets under the limiter.)
  return { channels: even(field, { lash: 14, growl: 13, shatter: 10 }[name]), rate: at };
}

// ------------------------------------------------------------------------------------------ events

/**
 * What a tempest does, one by one: a squall heard coming from upwind, then landing (`slam`), a great one (`onslaught`), a tree breaking and coming down (`crash`),
 * something torn loose tumbling past (`debris`: `on` stone or wood, `way` the wind's), something striking the gate (`pelt`), the gate
 * itself straining under a squall (`strain`).
 */
export type TempestEvent = { of: 'crash' | 'pelt' | 'strain'; seed: number } | { of: 'slam' | 'onslaught'; seed: number; way: -1 | 1 } | { of: 'debris'; seed: number; on: 'stone' | 'wood'; way: -1 | 1 };
export const TEMPEST_SECONDS: Record<TempestEvent['of'], number> = { slam: 6.4, onslaught: 14, crash: 5.6, debris: 3.2, pelt: 2.6, strain: 4.6 };
/** How long a squall is heard coming before it lands (s). */
export const SLAM_LANDS = 2.3;
export const ONSLAUGHT_LANDS = 4.6;
export const isTempestEvent = (event: { of: string }): event is TempestEvent => event.of in TEMPEST_SECONDS;
/** How many takes of each. */
export const TEMPEST_TAKES = 7;

/** Wood breaking: a sharp crack, and the length of it answering. */
function snap(field: Field, at: number, a: number, pan: number, f: number) {
  const { random } = field;
  field.burst(at, 3.4 * a, pan, scaled(random, 0.0015, 0.005), 350, 9000, 0.0001);
  field.burst(at, 1.5 * a, pan, scaled(random, 0.012, 0.035), 180, 2600, 0.0004);
  field.knock(at, 1.7 * a, pan, [[f, 2.2, 1], [f * between(random, 1.9, 2.5), 2.4, 0.6], [f * between(random, 3.8, 4.9), 2.6, 0.3]]);
}

export function tempestEvent(event: TempestEvent, rate: number): [Float32Array, Float32Array] {
  const random = seededRandom(event.seed, 151);
  const field = new Field(rate, TEMPEST_SECONDS[event.of], random);
  const aside = (wide: number) => between(random, -wide, wide);
  if (event.of === 'slam' || event.of === 'onslaught') {
    // It comes: a roar far upwind, deep, then nearer and nearer, its highs opening up.
    const great = event.of === 'onslaught';
    const hit = great ? ONSLAUGHT_LANDS : SLAM_LANDS;
    const upwind = -event.way;
    for (const [share, high, late, gain] of [[0, 280, great ? 1.7 : 1.3, 14], [0.17, 700, great ? 2.4 : 2, 9], [0.48, 2000, 3.2, 3]] as const) {
      const from = share * hit;
      for (const side of [-0.25, 0.25]) field.rub(from, hit + 0.45 - from, gain, clamp(0.65 * upwind + side, -1, 1), high / 6, high, (u) => clamp01((u * (hit + 0.45 - from)) / (hit - from)) ** late * clamp01((1 - u) * 5), 0.55, 18);
    }
    // It lands: a blow in the chest (the low notes' octaves too: most speakers have nothing under 80 Hz), then a second, a third, uneven.
    const blow = (t: number, a: number) => {
      const low = scaled(random, 42, 56);
      field.knock(t, 4 * a, 0, [[low, 2, 0.7], [1.9 * low, 2, 1], [3.1 * low, 1.8, 0.9], [5.3 * low, 1.6, 0.6]]);
      for (const pan of [-0.5, 0.5]) {
        field.burst(t, 15 * a, pan, between(random, 0.25, 0.5), 60, scaled(random, 260, 480), 0.01);
        field.burst(t, 2.6 * a, pan, between(random, 0.1, 0.22), 200, scaled(random, 1200, 2600), 0.006);
      }
    };
    blow(hit, 1);
    for (let t = hit, a = between(random, 0.45, 0.75), k = 0; k < 3; k++, a *= 0.75) blow((t += between(random, 0.22, 0.75)), a * between(random, 0.6, 1));
    if (great) {
      // And does not stop: blow upon blow for five seconds, no two as far apart, the ground shaking under them; everything that can come loose does; then it lets go.
      for (let t = hit + 0.5; t < hit + 5.2; t += scaled(random, 0.13, 0.55)) blow(t, between(random, 0.35, 0.95));
      for (const pan of [-0.7, 0, 0.7]) field.rub(hit, between(random, 5.6, 6.8), 11, pan, 55, scaled(random, 300, 620), (u) => Math.min(1, 20 * u) * clamp01((1 - u) * 4), 0.9, scaled(random, 5, 11));
      for (let k = 26; k > 0; k--) snap(field, hit + 0.3 + 5.2 * random(), between(random, 0.25, 1.1, 1.6), aside(0.9), scaled(random, 130, 700));
    }
    // Torn air over it all, beaten, streaming off downwind.
    for (const pan of [-0.6, 0.1, 0.7]) field.rub(hit - 0.02, between(random, 2, 3.4), 6, pan, 110, scaled(random, 700, 1500), (u) => Math.min(1, 30 * u) * (1 - u) ** 1.6, 0.85, scaled(random, 9, 22));
    // Everything round the gate rattles.
    const f = scaled(random, 240, 620);
    for (let t = hit + 0.02, k = 0; k < (great ? 60 : 34); k++, t += between(random, 0.02, 0.11)) field.knock(t, 1.2 * Math.exp(-(t - hit) / 1.1) * between(random, 0.2, 1), aside(0.8), [[f * between(random, 0.8, 1.4), 1.8, 1], [f * between(random, 2.2, 3.4), 2, 0.5]]);
  } else if (event.of === 'crash') {
    // It gives: fibres going, faster and faster, the trunk; its crown coming down through the rest; the ground; what it broke.
    const f = scaled(random, 95, 190);
    const pan = aside(0.5);
    let t = 0.06;
    for (let gap = between(random, 0.22, 0.4); gap > 0.035; gap *= between(random, 0.6, 0.88)) {
      snap(field, t, between(random, 0.25, 0.6), pan + aside(0.1), f * between(random, 2, 4));
      t += gap * between(random, 0.6, 1.3);
    }
    snap(field, t, 1.5, pan, f);
    snap(field, t + between(random, 0.05, 0.13), 1.1, pan, f * 1.4);
    const down = t + between(random, 0.95, 1.4);
    for (const side of [-0.3, 0.3]) field.rub(t + 0.1, down - t, 2.2, clamp(pan + side, -1, 1), 380, 5500, (u) => u ** 1.6 * clamp01((1 - u) * 12), 0.75, 70);
    for (let k = 34; k > 0; k--) snap(field, t + 0.2 + (down - t - 0.2) * Math.sqrt(random()), between(random, 0.04, 0.3, 2), clamp(pan + aside(0.4), -1, 1), scaled(random, 350, 1400));
    field.knock(down, 4.4, pan, [[scaled(random, 34, 44), 2.4, 1], [scaled(random, 58, 80), 2, 0.8]]);
    field.burst(down, 6, pan, 0.22, 28, 260, 0.006);
    field.burst(down, 2.6, pan, 0.12, 250, 4200, 0.004);
    for (let k = 46; k > 0; k--) snap(field, down + 1.5 * random() ** 1.8, between(random, 0.03, 0.4, 2.2), clamp(pan + aside(0.5), -1, 1), scaled(random, 300, 1500));
  } else if (event.of === 'debris') {
    // Torn loose somewhere upwind, it bounds past and away.
    const stone = event.on === 'stone';
    const f = stone ? scaled(random, 380, 1150) : scaled(random, 170, 480);
    const speed = between(random, 0.55, 1.1);
    for (let t = 0.05, k = 0; t < 2.9 && k < 14; k++, t += between(random, 0.07, 0.42)) {
      const pan = clamp(event.way * (-0.95 + speed * t), -1, 1);
      const a = Math.exp(-(((t - 0.95 / speed) * 1.1) ** 2)) * between(random, 0.45, 1);
      field.knock(t, 1.5 * a, pan, [[f * between(random, 0.85, 1.2), stone ? 2.6 : 2.2, 1], [f * between(random, 1.7, 2.4), 2.4, 0.6], [f * between(random, 3.4, 4.6), 2.6, 0.25]]);
      field.burst(t, 2 * a, pan, stone ? 0.002 : 0.004, stone ? 700 : 250, stone ? 9000 : 4500, 0.0002);
      field.knock(t, 1.6 * a, pan, [[scaled(random, 60, 105), 1.1, 1]]);
      field.burst(t + 0.004, 0.8 * a, pan, scaled(random, 0.02, 0.06), 350, 3800, 0.004);
    }
  } else if (event.of === 'strain') {
    // The ring leans on its clamps and they give, hair by hair: metal sticking and slipping, its own notes wrung out of it; it lets go, rings.
    const tight = between(random, 0.94, 1.07);
    const ends = between(random, 2.5, 3.4);
    const wrung = scaled(random, 330, 520);
    for (let t = 0.08; t < ends; ) {
      const u = t / ends;
      const a = Math.sin(Math.PI * u ** 0.8) ** 0.7 * between(random, 0.5, 1);
      const bent = 1 + 0.09 * Math.sin(Math.PI * u);
      field.knock(t, 0.5 * a, aside(0.25), [[61 * tight * bent, 16, 1.2], [97 * tight * bent, 20, 1.1], [148 * tight * bent, 24, 0.9], [wrung * bent * (1 + 0.25 * u), 26, 0.5], [2.76 * wrung * bent, 30, 0.2]]);
      field.burst(t, 0.8 * a, aside(0.3), scaled(random, 0.0008, 0.004), 500, 5000, 0.0002);
      // (Faster as the load comes on, then slower: never a steady buzz.)
      t += between(random, 0.6, 1.5) * (0.03 + 0.07 * (1 - Math.sin(Math.PI * u)));
    }
    field.knock(ends + 0.05, 2.4, aside(0.2), [[61, 13, 1.3], [97, 18, 1], [148, 20, 0.7], [233, 22, 0.4], [411, 24, 0.2]]);
    field.burst(ends + 0.05, 2, 0, 0.02, 90, 2400, 0.0006);
  } else {
    // Something hits the gate: tonnes of it, a dead blow and its few low notes; then it clatters down the steps.
    const pan = aside(0.35);
    field.burst(0.02, 3.4, pan, 0.0022, 500, 8500, 0.0001);
    field.knock(0.02, 1, pan, [[61, 13, 1.5], [97, 16, 1.2], [148, 17, 0.9], [233, 18, 0.6], [411, 18, 0.45], [733, 22, 0.3], [1210, 26, 0.18], [1960, 30, 0.1]]);
    const f = scaled(random, 600, 1700);
    for (let t = between(random, 0.22, 0.4), gap = between(random, 0.16, 0.26), k = 0; k < 7; k++, t += gap, gap *= 0.78) field.knock(t, 0.6 * 0.78 ** k, clamp(pan + aside(0.2), -1, 1), [[f * between(random, 0.9, 1.15), 2.4, 1], [f * 2.3, 2.6, 0.5]]);
  }
  return [field.left, field.right];
}
