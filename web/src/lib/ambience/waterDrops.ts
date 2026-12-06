// Drops, one by one, as they sound (the owner, 2026-12-06: "rework and improve the rain on water sounds and drops from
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
  | 'dripLeaves' | 'dripGround' | 'dripWater' | 'dripShower';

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

/** One leaf drop landing: on a leaf, the litter and the soil, or water. Its place's own leaf (`pitch`, 0 to 1) and size. */
function land(field: Field, on: 'leaf' | 'ground' | 'water', at: number, gain: number, pan: number, distance: number, pitch: number) {
  const { random } = field;
  // Dulled by the leaves between, the farther the more; and the wood round it answers, a short soft smear.
  const high = 11000 / (1 + distance / 8);
  field.burst(at + 0.012, gain * 0.05 * Math.sqrt(distance), pan * 0.5, 0.07, 250, 2200, 0.01);
  if (on === 'leaf') {
    // The slap of the drop, the leaf giving under it, its spatter; often a lower leaf hit by what is left of it.
    const f = scaled(() => pitch, 260, 900) * between(random, 0.94, 1.06);
    field.burst(at, gain * between(random, 1.2, 2.2), pan, scaled(random, 0.0005, 0.0014), 900, high);
    field.knock(at, gain * 0.5, pan, [[f, between(random, 0.8, 1.4), 1], [f * 2.3, 0.9, 0.45], [f * 3.9, 0.8, 0.25]]);
    field.burst(at + 0.001, gain * 0.4, pan, scaled(random, 0.003, 0.009), 1500, high, 0.001);
    for (let k = Math.floor(5 * random()); k > 0; k--) field.burst(at + between(random, 0.012, 0.09), gain * between(random, 0.03, 0.16), Math.max(-1, Math.min(1, pan + 0.15 * (random() - 0.5))), between(random, 0.0003, 0.0009), 1800, high);
    if (random() < 0.35) {
      const lower = at + between(random, 0.05, 0.16);
      const f2 = f * between(random, 0.6, 1.5);
      field.burst(lower, gain * 0.6, pan, 0.0008, 900, high);
      field.knock(lower, gain * between(random, 0.12, 0.3), pan, [[f2, 1, 1], [f2 * 2.4, 0.8, 0.4]]);
    }
  } else if (on === 'ground') {
    // A dull thud, wet: the soil takes it; the litter's crackle over it.
    const f = scaled(() => pitch, 95, 230) * between(random, 0.94, 1.06);
    field.knock(at, gain, pan, [[f, between(random, 0.5, 0.9), 1], [f * 2.1, 0.6, 0.5]]);
    field.burst(at, gain * 1.3, pan, scaled(random, 0.002, 0.006), 200, scaled(random, 900, 2600));
    for (let k = 1 + Math.floor(4 * random()); k > 0; k--) field.burst(at + between(random, 0, 0.014), gain * between(random, 0.3, 1.1), pan, between(random, 0.0003, 0.001), 1600, high);
  } else {
    // A big drop falling far: a splash, a deep cavity closing late on a big bubble, its spray raining back.
    plunge(field, at, gain, pan, { radius: [0.0011, 0.004], often: 0.8, splash: 0.5, after: [0.016, 0.042] });
    spray(field, at, 0.35 * gain, pan, Math.floor(7 * random()), 0.24);
  }
}

/**
 * The leaves' drops over `seconds`: from drip points, each a leaf's tip letting go every half second to four seconds, a
 * little early or late, always the same leaf landing on the same thing; and strays between them.
 */
function drips(field: Field, on: 'leaf' | 'ground' | 'water', seconds: number, points: number, strays: number) {
  const { random } = field;
  for (let p = 0; p < points; p++) {
    const { pan, distance, gain } = place(random, 2.5, 18);
    const pitch = random();
    const count = Math.max(1, Math.round(seconds / scaled(random, 1.1, 6)));
    const phase = random() * seconds;
    for (let k = 0; k < count; k++) land(field, on, phase + ((k + 0.3 * (random() - 0.5)) * seconds) / count, gain * between(random, 0.6, 1), pan, distance, pitch);
  }
  for (let k = Math.round(strays * seconds); k > 0; k--) {
    const { pan, distance, gain } = place(random, 2.5, 18);
    land(field, on, random() * seconds, gain * between(random, 0.3, 1), pan, distance, random());
  }
}

/** Each field's loop (s). Long: no one knows a drop again. */
export const DROP_SECONDS: Record<DropField, number> = { waterFine: 7, waterBig: 11, puddle: 9, dripLeaves: 13, dripGround: 14, dripWater: 16, dripShower: 7 };
/** The loops' loudness (RMS), and how far their peaks may stand over it (dB): a sparse one's drops are its peaks. */
const LOUD = 0.08;
const CREST: Record<DropField, number> = { waterFine: 16, waterBig: 19, puddle: 17, dripLeaves: 28, dripGround: 28, dripWater: 28, dripShower: 19 };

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
  } else if (kind === 'dripShower') {
    each(38, (at) => {
      const { pan, distance, gain } = place(random, 2.5, 14);
      land(field, random() < 0.75 ? 'leaf' : 'ground', at, gain * between(random, 0.3, 1), pan, distance, random());
    });
  } else if (kind === 'dripLeaves') drips(field, 'leaf', seconds, 4, 0.4);
  else if (kind === 'dripGround') drips(field, 'ground', seconds, 3, 0.3);
  else drips(field, 'water', seconds, 2, 0.15);

  return even(field, CREST[kind]);
}

/** A loop as loud as every other (its RMS), its rarest peaks, over `crest` dB above it, rounded off smoothly. */
export function even({ left, right }: Field, crest: number): [Float32Array, Float32Array] {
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
