// What the wind blows through, plant by plant (the owner, 2026-12-06: "more variety, more details depending on biomes and
// if there's trees etc, trees can make a lot of noise under the wind, sometimes louder than the wind itself"). Nothing
// recorded. Pure: loops and events made from a seed (render.ts, in the worker), played by plantVoices.ts.
//
// A plant sounds in two ways (Fégeant, 1999; Bolin, 2009):
// - its leaves touch: thousands of small knocks and scrapes, in bunches as each branch trembles and each eddy passes it;
//   what they are like is the leaf (soft in spring, crisp in autumn, a palm's stiff leaflets clattering, hollow reeds).
//   Two loops: `stir`, a light air (one branch, then another), and `rush`, a wind (all of them);
// - the air sheds whirls off its needles, twigs and stems: a sough whose pitch is 0.2 times the wind's speed over their
//   thickness (Strouhal), so it climbs with each gust: high in pine needles, a hollow moan in bare branches.
// And wood moves: trunks creak, branches knock and snap, dead fronds slap, dry leaves scuttle over the ground.
import { seededRandom } from '@stargate/shared/random';
import { Field, between, even, place, scaled } from './waterDrops.ts';
import { Voice } from './vocal.ts';

export type PlantKind =
  /** Trees: a summer wood, its spring leaves, its dry autumn ones; hard evergreen leaves (olives, a rainforest's); palms; conifers; larches and feathery cypresses; bare branches. */
  | 'broadleaf' | 'youngLeaves' | 'dryLeaves' | 'hardLeaves' | 'palms' | 'needles' | 'softNeedles' | 'bareBranches'
  /** Low plants: green grass, dry grass, reeds, heather and dwarf shrubs. */
  | 'grass' | 'dryGrass' | 'reeds' | 'heather'
  /** Alien: giant fans sweeping and slapping, leaves thin as film, streamers flapping. */
  | 'fans' | 'films' | 'streamers';

/** A plant round the gate: how much of it there is (0 to 1), its planet's own (`seed`). */
export type Plant = { kind: PlantKind; amount: number; seed: number };

type Range = readonly [number, number];
type Nature = {
  /** Its loudness in a gale (a bed's level, all round the gate), the wind it starts in (m/s), how steeply it grows. */
  loud: number;
  from: number;
  steep: number;
  /** Its leaves' touch: the band (Hz), how long (s), how much of it scrapes (0 to 1), how many a second in a wind, how fast a branch trembles (Hz). */
  touch?: { band: Range; tau: Range; scrape: number; rate: number; tremble: Range };
  /** Its sough: what sheds the whirls (mm thick), how narrow its band, how loud against the leaves. */
  sough?: { mm: Range; q: number; share: number };
  /** A low plant: under the snow it is silent. */
  low?: true;
};

/** Every kind's nature. A dense wood in a gale is as loud as the heaviest rain, well over the wind itself (score.ts windLevel). */
export const PLANTS: Record<PlantKind, Nature> = {
  broadleaf: { loud: 0.17, from: 0.8, steep: 1.3, touch: { band: [1300, 6500], tau: [0.0004, 0.0015], scrape: 0.35, rate: 1300, tremble: [3, 6] }, sough: { mm: [5, 9], q: 0.7, share: 0.45 } },
  youngLeaves: { loud: 0.11, from: 0.8, steep: 1.35, touch: { band: [2000, 8500], tau: [0.0002, 0.0008], scrape: 0.45, rate: 1000, tremble: [4, 7] }, sough: { mm: [4, 8], q: 0.8, share: 0.5 } },
  dryLeaves: { loud: 0.15, from: 0.8, steep: 1.2, touch: { band: [2200, 12000], tau: [0.00015, 0.0006], scrape: 0.25, rate: 900, tremble: [4, 9] }, sough: { mm: [4, 8], q: 0.8, share: 0.4 } },
  hardLeaves: { loud: 0.15, from: 1.5, steep: 1.3, touch: { band: [750, 5500], tau: [0.0005, 0.0018], scrape: 0.2, rate: 850, tremble: [2, 4.5] }, sough: { mm: [5, 10], q: 0.7, share: 0.4 } },
  palms: { loud: 0.14, from: 1.2, steep: 1.15, touch: { band: [1200, 8000], tau: [0.0003, 0.0012], scrape: 0.4, rate: 420, tremble: [2, 4] }, sough: { mm: [2, 4], q: 0.8, share: 0.3 } },
  needles: { loud: 0.15, from: 0.6, steep: 1.25, touch: { band: [2600, 8000], tau: [0.0003, 0.001], scrape: 0.8, rate: 450, tremble: [0.6, 1.5] }, sough: { mm: [0.9, 1.4], q: 0.9, share: 3 } },
  softNeedles: { loud: 0.1, from: 0.6, steep: 1.3, touch: { band: [3000, 9000], tau: [0.0002, 0.0008], scrape: 0.8, rate: 550, tremble: [1, 2.5] }, sough: { mm: [0.6, 0.9], q: 0.8, share: 1.6 } },
  bareBranches: { loud: 0.12, from: 3, steep: 1.4, touch: { band: [900, 5000], tau: [0.0004, 0.001], scrape: 0.1, rate: 45, tremble: [1, 3] }, sough: { mm: [2.5, 6], q: 2.2, share: 4 } },
  grass: { loud: 0.07, from: 1.2, steep: 1.3, touch: { band: [2500, 9000], tau: [0.0004, 0.0012], scrape: 0.75, rate: 700, tremble: [1.5, 4] }, sough: { mm: [1.2, 2.2], q: 0.6, share: 0.5 }, low: true },
  dryGrass: { loud: 0.085, from: 1, steep: 1.2, touch: { band: [2600, 12000], tau: [0.0002, 0.0007], scrape: 0.5, rate: 1000, tremble: [3, 8] }, sough: { mm: [0.8, 1.6], q: 0.7, share: 0.6 }, low: true },
  reeds: { loud: 0.09, from: 1.2, steep: 1.2, touch: { band: [1000, 7500], tau: [0.0004, 0.0014], scrape: 0.6, rate: 500, tremble: [1, 2.5] }, sough: { mm: [2, 4], q: 1, share: 0.6 }, low: true },
  heather: { loud: 0.06, from: 2, steep: 1.3, touch: { band: [3000, 9000], tau: [0.0002, 0.0008], scrape: 0.5, rate: 600, tremble: [4, 9] }, sough: { mm: [0.6, 1.2], q: 1, share: 1.5 }, low: true },
  fans: { loud: 0.14, from: 1, steep: 1.1, touch: { band: [500, 3000], tau: [0.001, 0.003], scrape: 0.6, rate: 160, tremble: [0.6, 1.6] }, sough: { mm: [8, 16], q: 1, share: 0.6 } },
  films: { loud: 0.09, from: 0.5, steep: 1.2, touch: { band: [3500, 12000], tau: [0.00015, 0.0005], scrape: 0.2, rate: 700, tremble: [13, 22] } },
  streamers: { loud: 0.08, from: 1.5, steep: 1.2, touch: { band: [300, 2500], tau: [0.001, 0.004], scrape: 0.2, rate: 70, tremble: [4, 9] }, sough: { mm: [6, 12], q: 2.5, share: 0.8 } },
};

/** A gale's mean wind (m/s): everything the wind does is measured against it. */
export const GALE = 22;
const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

/** How loud a kind of plant is in this wind (m/s), against a gale's (1). */
export const inWind = (kind: PlantKind, speed: number) => clamp01((speed - PLANTS[kind].from) / (GALE - PLANTS[kind].from)) ** PLANTS[kind].steep;
/** How much of the leaves' sound is the whole crown's (`rush`), not a branch here and there (`stir`), in this wind: 0 to 1. */
export const rushing = (kind: PlantKind, speed: number) => clamp01((speed - PLANTS[kind].from - 0.8) / 6);
/** The pitch of the whirls off something `mm` thick in this wind (Hz). */
export const soughPitch = (speed: number, mm: number) => Math.min(7000, Math.max(90, (200 * speed) / mm));
/** A plant's own thickness (mm), by its planet. */
export const thickness = ({ kind, seed }: Plant) => {
  const mm = PLANTS[kind].sough?.mm;
  return mm ? scaled(seededRandom(seed, 41), ...mm) : 1;
};

/** The plants' loops (s): of lengths that never meet. */
export const PLANT_SECONDS = { stir: 13, rush: 10 };
export type PlantLayer = keyof typeof PLANT_SECONDS;

/** A branch or a tuft: where it is, how big its leaves are against its kind's, and its rhythm. */
type Branch = { pan: number; distance: number; gain: number; size: number };

/**
 * Touches over a loop, branch by branch: each stirred by the eddies that pass it (half a second to three, a few strong),
 * some its own, some sweeping across the whole crown from one side to the other (`sweeps`); its leaves meeting in bunches
 * as it trembles; `floor`: how much it moves between eddies.
 */
function branches(field: Field, seconds: number, count: number, perSecond: number, floor: number, sweeps: number, tremble: Range, each: (at: number, strength: number, branch: Branch) => void) {
  const { random } = field;
  const across = Array.from({ length: sweeps }, () => ({ at: random() * seconds, length: scaled(random, 1, 3.2), size: between(random, 0.35, 1), way: random() < 0.5 ? -0.45 : 0.45 }));
  for (let b = 0; b < count; b++) {
    const { pan, distance, gain } = place(random, 2.5, 16);
    const branch = { pan, distance, gain, size: scaled(random, 0.75, 1.35) };
    const eddies = Array.from({ length: Math.max(1, Math.round(seconds / 3.2)) }, () => ({ at: random() * seconds, length: scaled(random, 0.5, 3.4), size: between(random, 0.25, 1, 1.5) }));
    for (const s of across) eddies.push({ at: s.at + s.way * pan, length: s.length, size: s.size });
    // (Whole turns in the loop, so it joins.)
    const turns = Math.round(between(random, ...tremble) * seconds);
    const phase = random() * 6.28;
    const moved = (t: number) => {
      let a = floor;
      for (const e of eddies) {
        const x = (((t - e.at) % seconds) + seconds) % seconds / e.length;
        if (x < 1) a += (1 - floor) * e.size * Math.sin(Math.PI * x) ** 2;
      }
      return Math.min(1, a);
    };
    let mean = 0;
    for (let k = 0; k < 160; k++) mean += moved((k / 160) * seconds) / 160;
    // (The trembling lets through about half.)
    const pace = perSecond / count / Math.max(0.02, 0.5 * mean);
    for (let t = -Math.log(1 - random()) / pace; t < seconds; t -= Math.log(1 - random()) / pace) {
      const a = moved(t);
      const swing = 0.15 + 0.85 * (0.5 + 0.5 * Math.sin((2 * Math.PI * turns * t) / seconds + phase + 2 * Math.sin((2 * Math.PI * 3 * t) / seconds + b))) ** 1.5;
      if (random() < a * swing) each(t, gain * (0.4 + 0.6 * a) * between(random, 0.15, 1, 2), branch);
    }
  }
}

/** What else a kind does as its leaves touch: a palm's leaflets clattering along a frond, reeds knocking, branches, fans, streamers. */
function more(field: Field, kind: PlantKind, at: number, a: number, { pan, size }: Branch, high: number) {
  const { random } = field;
  const aside = () => Math.max(-1, Math.min(1, pan + 0.2 * (random() - 0.5)));
  switch (kind) {
    case 'dryLeaves':
      // Crisp: the dead leaf itself ticks.
      if (random() < 0.35) field.knock(at, 0.8 * a, pan, [[scaled(random, 2400, 5200) / size, 1.5, 1]]);
      return;
    case 'hardLeaves':
      if (random() < 0.5) field.knock(at, 0.6 * a, pan, [[scaled(random, 700, 1900) / size, between(random, 0.8, 1.5), 1], [scaled(random, 2200, 3600) / size, 1, 0.4]]);
      return;
    case 'palms':
      // A frond shaken: its stiff leaflets striking one after the other, along it and dying.
      if (random() < 0.05) {
        const f = scaled(random, 1100, 2600) / size;
        let t = at;
        for (let k = 0, n = 5 + Math.floor(11 * random()); k < n; k++) {
          t += between(random, 0.012, 0.035) * (1 + k / n);
          const v = a * between(random, 0.5, 1.3) * (1 - 0.7 * (k / n));
          field.burst(t, v, aside(), between(random, 0.0004, 0.0012), 900, high);
          field.knock(t, 0.5 * v, pan, [[f * between(random, 0.85, 1.15), 1.6, 1]]);
        }
      }
      return;
    case 'bareBranches':
      // Twigs tapping each other: hard dry wood, twice or three times.
      for (let k = 0, t = at, n = 1 + Math.floor(3 * random() ** 2); k < n; k++, t += between(random, 0.04, 0.16)) {
        const f = scaled(random, 900, 2600) / size;
        field.knock(t, (1.4 * a) / (1 + k), pan, [[f, between(random, 2, 4), 1], [f * 2.4, 2.5, 0.5]]);
      }
      return;
    case 'reeds':
      // Hollow dry stems.
      if (random() < 0.06) field.knock(at, 1.2 * a, pan, [[scaled(random, 480, 1300) / size, between(random, 1.6, 2.8), 1], [scaled(random, 1800, 3200) / size, 1.6, 0.35]]);
      return;
    case 'fans':
      // A fleshy fan sweeping through the air, or slapping its neighbour.
      if (random() < 0.07) field.burst(at, 1.3 * a, aside(), between(random, 0.15, 0.35), scaled(random, 250, 600), scaled(random, 1200, 2600), between(random, 0.12, 0.3));
      if (random() < 0.05) {
        field.knock(at, 1.6 * a, pan, [[scaled(random, 95, 240) / size, between(random, 0.6, 1.1), 1], [scaled(random, 300, 520) / size, 0.7, 0.5]]);
        field.burst(at, 1.4 * a, pan, between(random, 0.004, 0.012), 250, 2200, 0.001);
      }
      return;
    case 'streamers':
      // A streamer's end cracking back, soft and wet.
      field.burst(at, 2 * a, pan, between(random, 0.006, 0.02), scaled(random, 120, 400), scaled(random, 900, 2400), 0.003);
      if (random() < 0.3) field.knock(at, 0.9 * a, pan, [[scaled(random, 130, 320) / size, 0.8, 1]]);
      return;
  }
}

/** One of a plant's loops, stereo. */
export function plantLoop(kind: PlantKind, seed: number, layer: PlantLayer, rate: number, seconds = PLANT_SECONDS[layer]): [Float32Array, Float32Array] {
  const touch = PLANTS[kind].touch!;
  const field = new Field(rate, seconds, seededRandom(seed, layer === 'stir' ? 43 : 53));
  const { random } = field;
  // The planet's own leaves: a little bigger or smaller, so lower or higher, softer or crisper.
  const own = scaled(seededRandom(seed, 59), 0.8, 1.25);
  const [low, top] = touch.band;
  const stir = layer === 'stir';
  branches(field, seconds, stir ? 8 : 34, stir ? Math.max(5, touch.rate / 18) : touch.rate, stir ? 0.01 : 0.22, stir ? 0 : 5, touch.tremble, (at, a, branch) => {
    const size = own * branch.size;
    const high = top / size / (1 + branch.distance / 20);
    // A scrape: one leaf drawn over another; or a knock.
    if (random() < touch.scrape) field.burst(at, 0.5 * a, branch.pan, scaled(random, 0.003, 0.011), low / size, 0.8 * high, 0.003);
    else field.burst(at, a, branch.pan, scaled(random, ...touch.tau) * size, low / size, high);
    more(field, kind, at, a, { ...branch, size }, high);
  });
  return even(field, stir ? 24 : 15);
}

/** The air's own loop (s), and its turbulence: pink noise, each side its own, its loudness never still. */
export const AIR_SECONDS = 11;
export function airLoop(rate: number, random: () => number, seconds = AIR_SECONDS): [Float32Array, Float32Array] {
  const n = Math.round(rate * seconds);
  const pink = () => {
    const b = [0, 0, 0, 0, 0, 0];
    // (Run in over half a second first, then joined end to start.)
    const fade = Math.round(rate / 2);
    const x = new Float32Array(n + fade);
    for (let i = 0; i < x.length; i++) {
      const w = random() * 2 - 1;
      b[0] = 0.99886 * b[0]! + w * 0.0555179;
      b[1] = 0.99332 * b[1]! + w * 0.0750759;
      b[2] = 0.969 * b[2]! + w * 0.153852;
      b[3] = 0.8665 * b[3]! + w * 0.3104856;
      b[4] = 0.55 * b[4]! + w * 0.5329522;
      x[i] = b[0]! + b[1]! + b[2]! + b[3]! + b[4]! + b[5]! + w * 0.5362;
      b[5] = w * 0.115926;
    }
    for (let i = 0; i < fade; i++) x[i] = x[i]! * Math.sqrt(i / fade) + x[n + i]! * Math.sqrt(1 - i / fade);
    return x.subarray(0, n);
  };
  const both = pink();
  return [0, 1].map(() => {
    const own = pink();
    // Eddies from five seconds long down to half a second, the long ones deepest.
    const waves = Array.from({ length: 14 }, (_, k) => ({ turns: 2 + Math.round(k * 1.6 + 2 * random()), phase: random() * 6.28, depth: 0.22 / Math.sqrt(1 + k / 3) }));
    const out = new Float32Array(n);
    let a = 1;
    let da = 0;
    const swell = (i: number) => Math.max(0.2, 1 + waves.reduce((s, w) => s + w.depth * Math.sin((2 * Math.PI * w.turns * i) / n + w.phase), 0));
    a = swell(0);
    for (let i = 0; i < n; i++) {
      if (i % 256 === 0) da = (swell(i + 256) - a) / 256;
      a += da;
      out[i] = 0.045 * a * (0.87 * own[i]! + 0.5 * both[i]!);
    }
    return out;
  }) as [Float32Array, Float32Array];
}

// ------------------------------------------------------------------------------------------ wood

/**
 * What wood and dead leaves do now and then: a trunk creaking as it sways (`tree`: one of the few that do, always in its
 * own voice), branches knocking or one snapping, a dead palm frond slapping its trunk, dry leaves scuttling past (`way`,
 * the way the wind blows).
 */
export type WoodEvent = { of: 'timber' | 'branch' | 'deadFrond'; seed: number; tree: number } | { of: 'litter'; seed: number; way: -1 | 1 };
export const WOOD_SECONDS: Record<WoodEvent['of'], number> = { timber: 4.2, branch: 2.6, deadFrond: 2.6, litter: 4.4 };

export function woodEvent(event: WoodEvent, rate: number): [Float32Array, Float32Array] {
  const r = seededRandom(event.seed, 67);
  const field = new Field(rate, WOOD_SECONDS[event.of], r);
  if (event.of === 'litter') {
    // A handful of dead leaves, each hopping and scraping along, all the same way.
    for (let leaf = 2 + Math.floor(5 * r()); leaf > 0; leaf--) {
      const f = scaled(r, 1800, 4200);
      const speed = between(r, 0.35, 0.8);
      const gain = between(r, 0.3, 1);
      let t = between(r, 0.1, 1.2);
      const start = t;
      const from = between(r, -0.9, 0.1);
      while (t < 3.6) {
        const pan = Math.max(-1, Math.min(1, event.way * (from + speed * (t - start))));
        // A scrape, rough: the leaf's points catching the ground; then a hop.
        const end = t + between(r, 0.06, 0.45);
        while (t < end && t < 3.7) {
          field.burst(t, gain * between(r, 0.2, 1, 1.6), pan, scaled(r, 0.0004, 0.0016), f * 0.7, f * 3);
          if (r() < 0.3) field.knock(t, 0.4 * gain, pan, [[f * between(r, 0.8, 1.3), 1.4, 1]]);
          t += between(r, 0.006, 0.028);
        }
        t += between(r, 0.04, 0.5, 1.5);
        if (r() < 0.12) break;
      }
    }
  } else {
    const tree = seededRandom(Math.imul(event.tree + 1, 0x2545f491), 71);
    const own = new Float32Array(field.left.length);
    const voice = new Voice(own, rate, r);
    if (event.of === 'timber') {
      // Wood under load sticks and slips, quicker as the trunk leans, slower as it comes back; two branches rubbing
      // run the slips together into a groan or a squeak.
      const f = scaled(tree, 130, 420);
      const body = [[f, 4, 1], [f * 2.28, 5, 0.75], [f * 3.9, 6, 0.45], [f * 6.7, 6, 0.22], [f * 10.3, 5, 0.1]] as const;
      const rubs = tree() < 0.4;
      const pace = rubs ? scaled(tree, 95, 240) : scaled(tree, 13, 42);
      let t = 0.1;
      for (let k = 1 + Math.floor(2.6 * r()); k > 0 && t < 2.6; k--) {
        const length = between(r, 0.5, 1.5);
        const up = between(r, 1.3, 2.3);
        const loud = between(r, 0.6, 1);
        voice.pulses(t, Math.min(length, 3.9 - t), [[0, pace * 0.55], [between(r, 0.35, 0.65), rubs ? pace * (1 + 0.25 * up) : pace * up], [1, pace * 0.5]], [[0, 0.1], [0.3, 0.8 * loud], [0.6, loud], [1, 0.05]], body, { jitter: rubs ? 0.05 : 0.3, click: rubs ? 0.04 : 0.18 });
        t += length + between(r, 0.25, 0.9);
      }
    } else if (event.of === 'branch') {
      const f = scaled(tree, 260, 900);
      const wood = [[f, 3.5, 1], [f * 2.5, 4, 0.7], [f * 4.7, 4, 0.35]] as const;
      const knocks = (at: number, n: number, loud: number) => {
        for (let k = 0, t = at; k < n && t < 2.2; k++, t += between(r, 0.07, 0.34)) voice.pulses(t, 0.001, [[0, 10], [1, 10]], [[0, loud * between(r, 0.35, 1)], [1, loud]], wood, { click: 0.35 });
      };
      if (r() < 0.75) knocks(0.05, 1 + Math.floor(5 * r()), 1);
      else {
        // One snaps: its fibres going, a crack, and what it hits on its way down.
        for (let k = 0; k < 4; k++) field.burst(between(r, 0.02, 0.2), 1.2 * r(), 0, 0.0008, 900, 9000);
        field.burst(0.22, 5, 0, 0.006, 300, 8000);
        field.knock(0.22, 2.5, 0, [[f * 0.8, 1.2, 1], [f * 2.1, 1.4, 0.6]]);
        for (let t = 0.4, k = 0; t < 1.7; t += between(r, 0.02, 0.14), k++) field.burst(t, between(r, 0.1, 0.8, 1.6), between(r, -0.3, 0.3), scaled(r, 0.0008, 0.005), 900, 6000);
        knocks(between(r, 1, 1.6), 2, 0.5);
      }
    } else {
      // A dead frond, stiff and light, swinging against its trunk.
      const f = scaled(tree, 420, 900);
      for (let k = 1 + Math.floor(3 * r()), t = 0.05; k > 0 && t < 1.9; k--, t += between(r, 0.3, 0.8)) {
        const a = between(r, 0.5, 1);
        voice.pulses(t, 0.001, [[0, 10], [1, 10]], [[0, a], [1, a]], [[f, 1.6, 1], [f * 1.9, 2, 0.6], [f * 4.2, 2, 0.4]], { click: 0.5 });
        for (let i = 0, at = t; i < 14; i++, at += between(r, 0.008, 0.03)) field.burst(at, 0.9 * a * r() * (1 - i / 14), between(r, -0.2, 0.2), scaled(r, 0.0005, 0.002), 1200, 8000);
      }
    }
    for (let i = 0; i < own.length; i++) {
      field.left[i]! += own[i]!;
      field.right[i]! += own[i]!;
    }
  }
  return [field.left, field.right];
}
