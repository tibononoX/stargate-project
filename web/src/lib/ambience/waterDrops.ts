// Drops (and hailstones in water), one by one, as they sound (the owner, 2026-12-06: "rework and improve the rain on water sounds and drops from
// the leaves sound drastically"): rain falling on open water and in puddles, and the big drops the leaves let go of.
// Nothing recorded. Pure: each a stereo loop made from a seeded random (render.ts, in the worker).
//
// On water a drop's splash is all but silent: what is heard is the air it traps (Phillips, Agarwal and Jordan, 2018: the
// bubble drives the water's surface like a loudspeaker). A bubble's size says it all: its pitch (Minnaert: 3.26 over its
// radius), how soon it dies (van den Doel, 2005: a 1 mm one in 3 ms, about nine cycles; longer, it is a glass "pling"),
// its small rise as it nears the surface. A raindrop is about 1 mm, a leaf's drip about 4 (its leaf holds it until
// it is too heavy; a conifer's are far finer): it lands as a heavy tap, with hardly a pitch but in water.

/** A bubble's pitch (Hz) and how fast it dies (1/s), from its radius (m). */
export const bubblePitch = (radius: number) => 3.26 / radius;
export const bubbleDamping = (radius: number) => 0.13 / radius + 0.0072 * radius ** -1.5;

/** What falls, and on what. */
export type DropField =
  /** Rain on open water: a drizzle's fine drops, a heavy rain's big ones. */
  | 'waterFine' | 'waterBig'
  /** Rain in puddles and on ground running with water: a thin film over something hard. */
  | 'puddle'
  /** The leaves' drops: on lower leaves, on the litter and the soil, into a puddle or a pool; a gust shaking many loose. */
  | 'dripLeaves' | 'dripGround' | 'dripWater' | 'dripShower'
  /** Hailstones falling in open water, and in puddles. */
  | 'hailWater' | 'hailPuddle';

type Random = () => number;
/** Between two figures, more often small (`skew` over 1) or evenly (1). */
export const between = (random: Random, lo: number, hi: number, skew = 1) => lo + (hi - lo) * random() ** skew;
/** A size between two, spread evenly by its ratio. */
export const scaled = (random: Random, lo: number, hi: number, skew = 1) => lo * (hi / lo) ** (random() ** skew);

/** A loop the drops are written into: each at its place, wrapping round its end so it joins. */
export class Field {
  readonly left: Float32Array;
  readonly right: Float32Array;
  constructor(readonly rate: number, seconds: number, readonly random: Random) {
    this.left = new Float32Array(Math.round(rate * seconds));
    this.right = new Float32Array(this.left.length);
  }

  /** One sound of a drop: `at` s, `n` samples of `wave`, from `pan` (-1 to 1): the far ear weaker and a little later. */
  private put(at: number, n: number, gain: number, pan: number, wave: (i: number) => number) {
    const size = this.left.length;
    const start = Math.round(at * this.rate);
    const late = Math.round(Math.abs(pan) * 0.0006 * this.rate);
    const [gl, gr] = [gain * Math.cos(((pan + 1) * Math.PI) / 4), gain * Math.sin(((pan + 1) * Math.PI) / 4)];
    const [dl, dr] = pan > 0 ? [late, 0] : [0, late];
    const { left, right } = this;
    let l = (((start + dl) % size) + size) % size;
    let r = (((start + dr) % size) + size) % size;
    for (let i = 0; i < n; i++) {
      const v = wave(i);
      left[l]! += v * gl;
      right[r]! += v * gr;
      if (++l === size) l = 0;
      if (++r === size) r = 0;
    }
  }

  /** A trapped bubble's ring: `rise`, how much it climbs (0.1: as most do); `torn`, how much sooner it dies (a big one, no sphere). */
  bubble(at: number, gain: number, pan: number, radius: number, rise: number, torn = 1) {
    const f = bubblePitch(radius);
    if (f > 0.45 * this.rate) return;
    const d = bubbleDamping(radius) * torn;
    let phase = 0;
    this.put(at, Math.ceil((6 / d) * this.rate), gain, pan, (i) => {
      const t = i / this.rate;
      phase += (2 * Math.PI * Math.min(f * (1 + rise * d * t), 0.45 * this.rate)) / this.rate;
      return Math.sin(phase) * Math.exp(-d * t);
    });
  }

  /** A burst of noise between `low` and `high` Hz, up in `attack` s and dying over `tau`: a splash, a spatter, a tick. */
  burst(at: number, gain: number, pan: number, tau: number, low: number, high: number, attack = 0.0002) {
    const k = 1 - Math.exp((-2 * Math.PI * Math.min(high, 0.45 * this.rate)) / this.rate);
    const c = 1 - Math.exp((-2 * Math.PI * low) / this.rate);
    let s = 0;
    let slow = 0;
    const { random } = this;
    const rise = 1 / (attack * this.rate);
    const dying = Math.exp(-1 / (tau * this.rate));
    let a = 1;
    this.put(at, Math.ceil(6 * tau * this.rate), gain, pan, (i) => {
      s += k * (random() * 2 - 1 - s);
      slow += c * (s - slow);
      const v = (s - slow) * a * (i * rise < 1 ? i * rise : 1);
      a *= dying;
      return v;
    });
  }

  /**
   * Something rubbed along something: noise between `low` and `high` Hz (12 dB an octave outside) for `seconds`, as loud as `shape` says along it (0 to 1);
   * `rough`, how much it catches and slips (0 a smooth hiss, 1 all grain), `grain` times a second.
   */
  rub(at: number, seconds: number, gain: number, pan: number, low: number, high: number, shape: (u: number) => number, rough = 0.5, grain = 120) {
    const { random, rate } = this;
    const k = 1 - Math.exp((-2 * Math.PI * Math.min(high, 0.45 * rate)) / rate);
    const c = 1 - Math.exp((-2 * Math.PI * low) / rate);
    const g = 1 - Math.exp((-2 * Math.PI * grain) / rate);
    const spread = Math.sqrt(g / (2 - g) / 3);
    const n = Math.ceil(seconds * rate);
    let [s, s2, slow, slow2, catching, a, da] = [0, 0, 0, 0, 0, 0, 0];
    this.put(at, n, gain, pan, (i) => {
      s += k * (random() * 2 - 1 - s);
      s2 += k * (s - s2);
      slow += c * (s2 - slow);
      slow2 += c * (s2 - slow - slow2);
      catching += g * (random() * 2 - 1 - catching);
      if (i % 16 === 0) da = (shape(Math.min(1, (i + 16) / n)) - a) / 16;
      a += da;
      return (s2 - slow - slow2) * a * (1 - rough + rough * Math.min(4, (catching / spread) ** 2));
    });
  }

  /** Something soft struck: each mode a pitch and how many cycles it lasts (one or two: a tap, not a note). */
  knock(at: number, gain: number, pan: number, modes: readonly (readonly [f: number, cycles: number, share: number])[]) {
    for (const [f, cycles, share] of modes) {
      const tau = cycles / f;
      this.put(at, Math.ceil(6 * tau * this.rate), gain * share, pan, (i) => Math.sin((2 * Math.PI * f * i) / this.rate) * Math.exp(-i / this.rate / tau));
    }
  }
}

/** A drop's place: across the view, and how far (its loudness there; the near ones few, as a field's are). */
export function place(random: Random, nearest: number, farthest: number) {
  const distance = Math.max(nearest, farthest * Math.sqrt(random()));
  return { pan: random() * 2 - 1, distance, gain: nearest / distance };
}

/** The spray a drop throws, falling back: tiny bubbles and ticks over the next tenth of a second. */
export function spray(field: Field, at: number, gain: number, pan: number, count: number, over: number) {
  const { random } = field;
  for (let k = 0; k < count; k++) {
    const when = at + between(random, 0.03, over, 1.4);
    const side = Math.max(-1, Math.min(1, pan + 0.2 * (random() - 0.5)));
    if (random() < 0.6) field.bubble(when, gain * between(random, 0.1, 0.6, 2), side, scaled(random, 0.00028, 0.0007), 0.1 * random());
    else field.burst(when, gain * between(random, 0.1, 0.5, 2), side, between(random, 0.0003, 0.0009), 2500, 11000);
  }
}

/** A drop into water deep enough for a cavity: a faint splash, then the bubble it pinches off, and its smaller ones. */
export function plunge(field: Field, at: number, gain: number, pan: number, size: { radius: [number, number]; often: number; splash: number; after: [number, number] }) {
  const { random } = field;
  field.burst(at, gain * size.splash * between(random, 0.5, 1), pan, scaled(random, 0.002, 0.006), 1800, scaled(random, 5000, 10000), 0.0008);
  if (random() >= size.often) return;
  const closes = at + between(random, ...size.after);
  // Most climb a little, some not at all, one now and then enough to be heard climbing.
  field.bubble(closes, gain * between(random, 0.5, 1), pan, scaled(random, ...size.radius, 1.3), random() < 0.12 ? 0.22 : 0.12 * random());
  for (let k = Math.floor(3.5 * random() ** 1.5); k > 0; k--) field.bubble(closes + between(random, 0.001, 0.03), gain * between(random, 0.1, 0.5), pan, scaled(random, 0.0003, 0.001), 0.1 * random());
}

/**
 * A hailstone into water, `size` its width (m): no raindrop (the owner, 2026-12-07: "sound of hail dropping in water needs
 * rework"). It is solid and falls twice as fast or more, so the water is struck, not merged with: a hard slap, the bigger the
 * stone the deeper. It drives a hollow into the water, which closes behind it after about twice the square root of its radius
 * over gravity (30 ms a small stone, 70 a big one) on a ragged bubble about half the stone's size: a dull "tock", torn, never
 * the clean note of a drop's round one. Then the crown it threw up falls back. A puddle (`shallow`) has no room for the hollow: the
 * stone goes through and knocks on the ground under it, most of the water thrown up.
 */
export function hailPlunge(field: Field, at: number, gain: number, pan: number, size: number, high: number, shallow = false) {
  const { random } = field;
  const radius = size / 2;
  // 0 the smallest (5 mm), 1 the biggest (25 mm).
  const big = Math.min(1, Math.max(0, (size - 0.005) / 0.02));
  const aside = () => Math.max(-1, Math.min(1, pan + 0.24 * (random() - 0.5)));
  // The slap: its edge, and the water's weight thrown aside under it.
  field.burst(at, 2.6 * gain * between(random, 0.75, 1.1), pan, scaled(random, 0.0006, 0.0013) * (1 + big), 1100 - 600 * big, high, 0.00008);
  field.burst(at, 2.2 * gain * between(random, 0.7, 1), pan, scaled(random, 0.0025, 0.005) * (1 + 0.9 * big), 420 - 240 * big, 2600 - 1000 * big, 0.0004);
  // The crown tearing into spray: a short hiss after it.
  field.rub(at + 0.001, 0.02 + 0.05 * big * between(random, 0.7, 1.2), gain * (0.5 + 0.5 * big), aside(), 2400 - 700 * big, high, (u) => Math.min(1, 7 * u) * (1 - u) ** 1.7, 0.6, 260);
  if (shallow) {
    const f = scaled(random, 420, 950) * (1.2 - 0.5 * big);
    field.knock(at + between(random, 0.0008, 0.003), 0.55 * gain, pan, [[f, 0.9, 1], [f * between(random, 2, 2.7), 1.2, 0.5]]);
    for (let k = Math.round((1 + 4 * big) * random()); k > 0; k--) field.bubble(at + between(random, 0.004, 0.03), gain * between(random, 0.1, 0.4, 1.5), aside(), scaled(random, 0.0004, 0.0016), 0.06 * random(), 2);
  } else if (random() < 0.62 + 0.38 * big) {
    // The hollow closing (ice is smooth and wet: a small one sometimes takes no air down).
    const closes = at + 2 * Math.sqrt(radius / 9.81) * between(random, 0.45, 0.8);
    field.bubble(closes, gain * between(random, 0.6, 1.1) * (0.8 + 0.2 * big), pan, radius * between(random, 0.34, 0.6), 0.04 * random(), between(random, 3.5, 6));
    for (let k = Math.round((1 + 5 * big) * random()); k > 0; k--) field.bubble(closes + between(random, 0, 0.03 + 0.04 * big), gain * between(random, 0.08, 0.35, 1.5), aside(), scaled(random, 0.0005, 0.0005 + 0.16 * size), 0.06 * random(), 2.2);
  }
  spray(field, at + (shallow ? 0.01 : 0.02), gain * (0.3 + 0.2 * big), pan, Math.round((shallow ? 1.5 : 1) * (3 + 16 * big) * between(random, 0.3, 1)), 0.12 + (shallow ? 0.12 : 0.28) * big);
}

/**
 * One leaf drop landing: on a leaf, the litter and the soil, or water. Soft (the owner, 2026-12-06: "drip still sounds a bit
 * weird, or maybe is it too loud?"): what it lands on gives under it, so a dull pat with hardly a click or a note, never
 * twice the same; no hiss trailing it.
 */
function land(field: Field, on: 'leaf' | 'ground' | 'water', at: number, gain: number, pan: number, distance: number) {
  const { random } = field;
  // Dulled by the leaves between, the farther the more.
  const high = 5500 / (1 + distance / 14);
  // And the trunks round it, a few faint dull returns, scattered: it lands in a wood, not in a box.
  for (let k = 3 + Math.floor(5 * random()), t = at + 0.008; k > 0; k--) {
    t += between(random, 0.004, 0.018);
    field.burst(t, gain * between(random, 0.04, 0.16) * Math.exp(-(t - at) / 0.04), Math.max(-1, Math.min(1, pan + 1.4 * (random() - 0.5))), 0.004, 250, 1300, 0.002);
  }
  if (on === 'leaf') {
    // The drop flattening on the leaf, the leaf dipping under it; now and then what is left of it on a lower one.
    const f = scaled(random, 240, 620);
    field.burst(at, gain * between(random, 1.2, 2), pan, scaled(random, 0.0014, 0.0035), 350, high * between(random, 0.6, 1), 0.0006);
    field.knock(at, gain * 0.22, pan, [[f, 0.7, 1], [f * between(random, 1.7, 2.6), 0.6, 0.5]]);
    if (random() < 0.25) field.burst(at + between(random, 0.06, 0.2), gain * between(random, 0.15, 0.45), pan, scaled(random, 0.001, 0.0025), 450, 0.8 * high, 0.0005);
  } else if (on === 'ground') {
    // Wet litter: a dull pat, the soil taking it, a dead leaf's tick now and then.
    field.burst(at, gain * between(random, 1.4, 2.4), pan, scaled(random, 0.002, 0.005), 160, scaled(random, 700, 1900), 0.0008);
    field.knock(at, gain * 0.35, pan, [[scaled(random, 110, 260), 0.5, 1]]);
    if (random() < 0.35) field.burst(at + between(random, 0, 0.006), gain * between(random, 0.2, 0.6), pan, between(random, 0.0005, 0.0012), 900, high, 0.0003);
  } else {
    // A puddle under the trees: a small plop, a bubble most times.
    plunge(field, at, 0.7 * gain, pan, { radius: [0.0014, 0.004], often: 0.65, splash: 0.35, after: [0.016, 0.042] });
    spray(field, at, 0.15 * gain, pan, Math.floor(4 * random()), 0.2);
  }
}

/**
 * The leaves' drops over `seconds`: from drip points all round, each letting go every few seconds, early or late (a leaf
 * fills as the ones above it drip), and strays between them: a scatter, no beat in it. The nearest a few metres off.
 */
function drips(field: Field, on: 'leaf' | 'ground' | 'water', seconds: number, points: number, strays: number) {
  const { random } = field;
  for (let p = 0; p < points; p++) {
    const { pan, distance, gain } = place(random, 5, 22);
    const count = Math.max(1, Math.round(seconds / scaled(random, 2, 8)));
    const phase = random() * seconds;
    for (let k = 0; k < count; k++) land(field, on, phase + ((k + 0.9 * (random() - 0.5)) * seconds) / count, gain * between(random, 0.35, 1), pan, distance);
  }
  for (let k = Math.round(strays * seconds); k > 0; k--) {
    const { pan, distance, gain } = place(random, 5, 22);
    land(field, on, random() * seconds, gain * between(random, 0.25, 1), pan, distance);
  }
}

/** Each field's loop (s). Long: no one knows a drop again. */
export const DROP_SECONDS: Record<DropField, number> = { waterFine: 7, waterBig: 11, puddle: 9, dripLeaves: 13, dripGround: 14, dripWater: 16, dripShower: 7, hailWater: 9, hailPuddle: 8 };
/** The loops' loudness (RMS), and how far their peaks may stand over it (dB): a sparse one's drops are its peaks. */
const LOUD = 0.08;
const CREST: Record<DropField, number> = { waterFine: 16, waterBig: 19, puddle: 17, dripLeaves: 22, dripGround: 22, dripWater: 24, dripShower: 17, hailWater: 19, hailPuddle: 19 };

/** A field of drops: a stereo loop. */
export function dropField(kind: DropField, rate: number, random: Random, seconds = DROP_SECONDS[kind]): [Float32Array, Float32Array] {
  const field = new Field(rate, seconds, random);
  const each = (perSecond: number, drop: (at: number) => void) => {
    for (let k = Math.round(perSecond * seconds); k > 0; k--) drop(random() * seconds);
  };
  if (kind === 'waterFine') {
    // Fine drops: each a tiny bubble or a tick, far more than can be told apart; a sizzle with sparkle near.
    each(650, (at) => {
      const { pan, gain } = place(random, 0.8, 9);
      if (random() < 0.75) field.bubble(at, gain * between(random, 0.3, 1, 1.5), pan, scaled(random, 0.00026, 0.001, 1.2), 0.1 * random());
      field.burst(at, gain * between(random, 0.1, 0.5), pan, between(random, 0.0002, 0.0007), 2500, 13000);
    });
  } else if (kind === 'waterBig') {
    each(85, (at) => {
      const { pan, gain } = place(random, 1.3, 8);
      plunge(field, at, gain, pan, { radius: [0.0005, 0.0026], often: 0.7, splash: 0.7, after: [0.006, 0.024] });
      spray(field, at, 0.35 * gain, pan, Math.floor(5 * random()), 0.15);
    });
  } else if (kind === 'puddle') {
    // Too thin for a cavity: the drop slaps what is under the film and throws it up.
    each(130, (at) => {
      const { pan, gain } = place(random, 1.1, 7);
      field.burst(at, gain * between(random, 0.4, 1), pan, scaled(random, 0.0012, 0.004), 700, scaled(random, 3500, 9000), 0.0003);
      if (random() < 0.4) field.bubble(at + between(random, 0.002, 0.012), gain * between(random, 0.2, 0.7), pan, scaled(random, 0.0003, 0.0012), 0.1 * random());
      spray(field, at, 0.4 * gain, pan, Math.floor(4 * random()), 0.09);
    });
  } else if (kind === 'hailWater' || kind === 'hailPuddle') {
    // Most stones small, their patter the texture; a big one now and then, near or far, over them.
    each(130, (at) => {
      const { pan, distance, gain } = place(random, 1.6, 12);
      const size = 0.005 + 0.02 * random() ** 2.6;
      hailPlunge(field, at, gain * (size / 0.025) ** 0.75, pan, size, 8000 / (1 + distance / 14), kind === 'hailPuddle');
    });
  } else if (kind === 'dripShower') {
    each(60, (at) => {
      const { pan, distance, gain } = place(random, 5, 20);
      land(field, random() < 0.75 ? 'leaf' : 'ground', at, gain * between(random, 0.3, 1), pan, distance);
    });
  } else if (kind === 'dripLeaves') drips(field, 'leaf', seconds, 7, 1.2);
  else if (kind === 'dripGround') drips(field, 'ground', seconds, 5, 0.8);
  else drips(field, 'water', seconds, 3, 0.3);
  // What gives way under a drop rounds it off: next to nothing of it in the highs.
  if (kind === 'dripLeaves' || kind === 'dripShower') soften(field, 2600);
  if (kind === 'dripGround') soften(field, 1500);
  if (kind === 'hailWater' || kind === 'hailPuddle') soften(field, 9000);

  return even(field, CREST[kind]);
}

/** A loop's highs taken off above `cutoff` (Hz), steeply (24 dB an octave), run in once round so it still joins. */
export function soften({ left, right, rate }: Field, cutoff: number) {
  const k = 1 - Math.exp((-2 * Math.PI * 1.6 * cutoff) / rate);
  for (const x of [left, right]) {
    let [a, b, c, d] = [0, 0, 0, 0];
    for (let i = -Math.min(x.length, 2000); i < x.length; i++) {
      a += k * (x.at(i)! - a);
      b += k * (a - b);
      c += k * (b - c);
      d += k * (c - d);
      if (i >= 0) x[i] = d;
    }
  }
}

/** A loop as loud as every other (its RMS), its rarest peaks, over `crest` dB above it, rounded off smoothly. */
export function even({ left, right }: Pick<Field, 'left' | 'right'>, crest: number): [Float32Array, Float32Array] {
  let e = 0;
  for (let i = 0; i < left.length; i++) e += (left[i]! ** 2 + right[i]! ** 2) / 2;
  const scale = LOUD / (Math.sqrt(e / left.length) || 1);
  const ceiling = LOUD * 10 ** (crest / 20);
  for (const side of [left, right]) {
    for (let i = 0; i < side.length; i++) {
      const x = Math.abs(side[i]! * scale);
      side[i] = Math.sign(side[i]!) * (x <= ceiling ? x : ceiling * (1 + Math.log(x / ceiling) / 2));
    }
  }
  return [left, right];
}
