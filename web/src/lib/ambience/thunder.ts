// Thunder as it is made (docs/SOUND_PLAN.md): a lightning channel is a tortuous line kilometres long, and every short
// piece of it sends out a shock wave (an N-wave: a sharp rise, a ramp down through zero, a sharp return) when the
// stroke heats it. What is heard is all of them arriving, each after its own distance over the speed of sound: the
// nearest piece first (a close strike's crack: sharp, its shock fronts still steep), then the rest of the channel (the
// crash and the peals: loudest where a stretch of channel lies across the line of hearing, its waves arriving together),
// then the channel inside the cloud (the long rumble). Far off, the waves have lengthened and their fronts dulled:
// only a low roll is left. A flash usually has several return strokes down the same channel, tens of milliseconds
// apart. Each flash's channel is drawn from its seed, so no two thunders are the same, and every player hears the
// same one. Pure: the samples are rendered here, the voice (voices.ts) plays them.
import { seededRandom } from '@stargate/shared/random';

/**
 * The model's figures, matched against a recording of a close strike the owner chose (2026-12-05): its blast's energy
 * mostly at 100 to 1000 Hz, a dense crash rather than clicks, its roar about 12 dB under it; then (the owner: "too
 * fake, not round enough, lacks bass") its spectrum third octave by third octave (tuner/thunderCompare.ts fitTexture):
 * short waves whose highs the air takes by their distance (airAbsorption), the roar a hump at 160 to 250 Hz falling
 * about 10 dB an octave above, a little more bass under 80 Hz than the recording, the sides by loudness alone.
 */
export type ThunderTuning = {
  /** How a wave's strength falls with distance: 1/r^spread (gentler than a point's 1: the waves lengthen, keep their energy). */
  spread: number;
  /** An N-wave's half-length (s): its least and its spread; longer with distance by `lengthen` a km. */
  halfMin: number;
  halfVar: number;
  lengthen: number;
  /** Its fronts' rise (s): close, and a km farther (the air takes the highs). */
  rise0: number;
  riseKm: number;
  /** The small kinks' tearing, close, and the distance (km) over which it fades (a close strike's ripping crack). */
  tearing: number;
  tearingKm: number;
  /** The most kinks a piece rips with close by (a ripping strike's; five at least), and how much of the air's dulling
   * a strong shock front escapes over its first few hundred metres (0 none: the air takes it as any sound). */
  ripKinks: number;
  steep: number;
  /** The branches' and the cloud's runs' strength against the main channel's. */
  branch: number;
  cloud: number;
  /** How often a close strike's lowest branches reach out toward the listener (the crackle before the blast). */
  reach: number;
  /** The highs the whole keeps (Hz, a gentle two-pole lowpass), and the lows it lets go (Hz, a two-pole highpass). */
  tone: number;
  bass: number;
  /** Its weight: a low shelf, `body` dB more under about `bodyHz` (a gentle two-pole), what a strike's chest-felt lows are. */
  body: number;
  bodyHz: number;
  /** The reaching branches' strength against the other branches'. */
  reachStrength: number;
  /** The return stroke's current weakens as it climbs: its strength's fall with height (m), to a floor. */
  climb: number;
  /** How wide (stereo): how much a piece's bearing moves it left or right (by when each ear hears it, as a head does). */
  width: number;
  /** The head's shadow (dB): how much weaker the far ear hears a piece straight to one side. */
  shadow: number;
  /** How much later the far ear hears it (s), straight to one side (a head: 0.65 ms; speakers sum the two, and a lag
   * there takes the lows of one side against the other's). */
  lag: number;
  /** How much the air takes, against Earth's (ISO 9613-1, airAbsorption): 1 the real air's. */
  air: number;
  /** How narrowly a piece sends its wave sideways (an exponent; real channels' beams are broad), and what it sends along itself. */
  beam: number;
  along: number;
  /** How much of a piece's length its small kinks spread its waves over, however it lies (0 to 1). */
  micro: number;
  /** How many branches (at least; up to five more), and from how far up the channel they start (0 the ground, 1 the cloud). */
  branches: number;
  branchFrom: number;
  /** The chance of each further return stroke down the channel (up to three more). */
  strokes: number;
  /** How often a flash spreads far through its cloud (a "spider" flash, tens of km: its rumble rolls for half a minute
   * and more): a ground strike's, a cloud flash's. */
  spiderGround: number;
  spiderCloud: number;
  /** How much a run through the cloud keeps its course at each step (0 a random wander). */
  course: number;
  /**
   * The echo off the land and the cloud base, which rolls a thunder on: its lows' decay (s), the frequency (Hz) past
   * which its decay shortens, the highs dying first (textures.ts outdoorImpulse, echoDecayAt), how much (the voice's).
   */
  echoDecay: number;
  echoKnee: number;
  echo: number;
  /** When the land's echoes start (s: the nearest hills' and the cloud base's, a few hundred metres off and back)
   * and how long they take to build up (s). */
  echoDelay: number;
  echoSwell: number;
};

export const THUNDER_TUNING: ThunderTuning = {
  spread: 0.8,
  halfMin: 0.00015,
  halfVar: 0.0005,
  lengthen: 0.06,
  rise0: 0.00001,
  riseKm: 0.00003,
  tearing: 1.5,
  tearingKm: 0.5,
  ripKinks: 24,
  steep: 0.3,
  branch: 0.4,
  cloud: 1,
  reach: 0.7,
  tone: 12000,
  bass: 45,
  body: 5,
  bodyHz: 90,
  reachStrength: 0.1,
  climb: 1200,
  width: 1,
  shadow: 6,
  lag: 0,
  air: 1,
  beam: 1,
  along: 0.15,
  micro: 1,
  branches: 8,
  branchFrom: 0.3,
  strokes: 0.6,
  spiderGround: 0.22,
  spiderCloud: 0.35,
  course: 0.6,
  echoDecay: 3.2,
  echoKnee: 700,
  echo: 0.5,
  echoDelay: 0.15,
  echoSwell: 0.35,
};

/** A piece of the channel: its middle (m: x to the right, y ahead, z up), its direction (unit), length (m), strength. */
export type Segment = { x: number; y: number; z: number; ux: number; uy: number; uz: number; length: number; strength: number; stroke: boolean };

/** What a thunder is made from: where it struck (km away, the angle from straight ahead), the cloud, its kind. */
export type Bolt = {
  /** Its seed (the planet's and the flash's): the channel's every turn. */
  seed: number;
  /** Horizontal distance to where it struck (km), and its bearing (radians, 0 ahead, positive to the right). */
  distance: number;
  bearing: number;
  /** The cloud's base (km): the channel climbs to it, then runs inside it. */
  cloud: number;
  /** 'ground': a strike to the ground; 'cloud': a flash within the cloud (no ground stroke: rumble only). */
  kind: 'ground' | 'cloud';
  /** What the planet's air does (score.ts thunderAir, Earth's 1): how fast it takes the highs, how high the waves are. */
  absorb?: number;
  pitch?: number;
  /**
   * Its energy against a usual flash's (score.ts thunderOf: as its peak current squared, mostly a ninth to nine times;
   * a positive one about three times more): its waves' length grows with it (Few: the channel's hot core, so its
   * shock's reach, grows as its root; eased here to the power 0.3), so a strong one booms deep and a weak one
   * crackles; and its weight in the deep lows.
   */
  energy?: number;
  /** A violent world's (0 to 1, score.ts fiercer): held as long as it can be (`heavier`). */
  fierce?: number;
  /** One of many in its cell's outbreak: never a spider flash (those spread through a storm's quieter, wider part). */
  compact?: boolean;
  /** A positive ground flash: one long stroke, no others after it. */
  positive?: boolean;
  /**
   * How much it rips close by (score.ts thunderOf: mostly a half to twice the usual, none in a cloud flash): its
   * channel's small kinks near the ground, each a sharp shock front, heard as a quick train of cracks (a "ripping"
   * canvas) before and through its blast; some strikes tear, others boom.
   */
  rip?: number;
  /**
   * Its own figures, by its flash (score.ts thunderOf; the owner liked both as variety, 2026-12-05): how crisp its hits
   * (`micro`: a third to all of a piece's length smearing its waves) and how distinct its peals (`beam`, `along`: how
   * much the pieces across the line of hearing stand over the rest). The voice lays them over THUNDER_TUNING
   * (voices.ts figuresOf); the render itself takes its figures as given.
   */
  micro?: number;
  beam?: number;
  along?: number;
};

type V = [number, number, number];
const norm = (v: V): V => {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
};

/**
 * The channel: from the ground up to the cloud in steps of 8 to 28 m, each turning by a few tens of degrees from the
 * last (real channels kink about every 10 to 100 m, by 16° on average), drawn upward; a few branches off it, fainter;
 * then two or three runs inside the cloud, sideways for kilometres. A flash within the cloud is only those runs.
 */
export function channel(bolt: Bolt, tuning: ThunderTuning = THUNDER_TUNING): Segment[] {
  const random = seededRandom(bolt.seed, 131);
  const segments: Segment[] = [];
  // `stride`: its steps' length against the near channel's (a far-spreading run's pieces longer: as fine a rumble
  // from there, for a third of the work).
  // `keep`: how much it holds to its heading at each step (a run through the cloud keeps its course along the charge
  // layer, kinking on the way; with none it wanders, as the branches do).
  const walk = (from: V, heading: V, length: number, strength: number, stroke: boolean, up: number, floor: number, ceiling: number, stride = 1, keep = 0) => {
    let p = from;
    const course = norm(heading);
    let dir = course;
    let travelled = 0;
    while (travelled < length) {
      const step = (8 + 20 * random()) * stride;
      dir = norm([dir[0] + 0.55 * (random() * 2 - 1) + keep * course[0], dir[1] + 0.55 * (random() * 2 - 1) + keep * course[1], dir[2] + 0.55 * (random() * 2 - 1) + up + keep * course[2]]);
      const next: V = [p[0] + dir[0] * step, p[1] + dir[1] * step, Math.min(ceiling, Math.max(floor, p[2] + dir[2] * step))];
      segments.push({ x: (p[0] + next[0]) / 2, y: (p[1] + next[1]) / 2, z: (p[2] + next[2]) / 2, ux: dir[0], uy: dir[1], uz: dir[2], length: step, strength, stroke });
      travelled += step;
      p = next;
      if (up > 0 && p[2] >= ceiling - 1) break;
    }
    return p;
  };
  const base = bolt.cloud * 1000;
  const ground: V = [Math.sin(bolt.bearing) * bolt.distance * 1000, Math.cos(bolt.bearing) * bolt.distance * 1000, 0];
  let top: V;
  if (bolt.kind === 'ground') {
    const start = segments.length;
    top = walk(ground, [0, 0, 1], base * 3, 1, true, 0.45, 0, base);
    // Branches off the channel, fainter, reaching down and out.
    const main = segments.slice(start);
    const branches = tuning.branches + Math.floor(random() * 6);
    for (let i = 0; i < branches && main.length > 4; i++) {
      // All along the channel (the leader branched on its way down).
      const at = main[Math.floor(main.length * (tuning.branchFrom + (0.95 - tuning.branchFrom) * random()))]!;
      walk([at.x, at.y, at.z], [random() * 2 - 1, random() * 2 - 1, -0.3], 300 + 1200 * random(), tuning.branch, true, -0.08, 50, base);
    }
    // Often the lowest branches reach out toward the listener: heard first, crackling, before the channel's blast.
    if (random() < tuning.reach) {
      const reaching = 1 + Math.floor(random() * 3);
      for (let i = 0; i < reaching && main.length > 4; i++) {
        const at = main[Math.floor(main.length * 0.15 * random())]!;
        walk([at.x, at.y, at.z], [-at.x, -at.y, -0.2 * Math.hypot(at.x, at.y)], Math.min(0.4 * Math.hypot(at.x, at.y), 80 + 220 * random()), tuning.reachStrength * tuning.branch, true, -0.05, 5, base);
      }
    }
  } else {
    top = [ground[0], ground[1], base + 500 * random()];
  }
  // The runs inside the cloud: sideways, a little up and down, each flash its own: three to six, 3 to 12 km, some
  // stronger than others. Often a flash spreads far through its cloud (a "spider" flash: more runs, 2.5 to 4.5 times
  // as long, tens of km): its rumble rolls on for half a minute and more.
  const spider = random() < (bolt.kind === 'cloud' ? tuning.spiderCloud : tuning.spiderGround) && !bolt.compact;
  const far = spider ? 2.5 + 2 * random() : 1;
  const runs = 3 + Math.floor(random() * 4) + (spider ? 2 : 0);
  for (let i = 0; i < runs; i++) {
    const angle = random() * Math.PI * 2;
    walk(top, [Math.cos(angle), Math.sin(angle), 0], (3000 + 9000 * random()) * far, tuning.cloud * (0.6 + 0.8 * random()), bolt.kind === 'cloud', 0, base - 400, base + 2500, spider ? 3 : 1, tuning.course);
  }
  return segments;
}

/**
 * How much the air takes from a sound (dB a km) at `f` Hz: ISO 9613-1's classical and molecular absorption, for
 * Earth's air at 15 °C and 70 % humidity (0.4 dB a km at 125 Hz, 1.1 at 250, 4 at 1 kHz, 27 at 4 kHz). What lets a far
 * thunder's highs go and leaves its rumble: other airs scale it (Bolt.absorb).
 */
export function airAbsorption(f: number): number {
  const T = 288.15;
  const T0 = 293.15;
  // Water vapour's molar share (%) at 70 % humidity, and oxygen's and nitrogen's relaxation frequencies.
  const h = 70 * 10 ** (-6.8346 * (273.16 / T) ** 1.261 + 4.6151);
  const frO = 24 + (4.04e4 * h * (0.02 + h)) / (0.391 + h);
  const frN = (T / T0) ** -0.5 * (9 + 280 * h * Math.exp(-4.17 * ((T / T0) ** (-1 / 3) - 1)));
  const f2 = f * f;
  return 8686 * f2 * (1.84e-11 * (T / T0) ** 0.5 + (T / T0) ** -2.5 * ((0.01275 * Math.exp(-2239.1 / T)) / (frO + f2 / frO) + (0.1068 * Math.exp(-3352 / T)) / (frN + f2 / frN)));
}

/** The frequency (Hz) at which `loss` (km, times the air's absorption against Earth's) of air takes 3 dB. */
export function airCutoff(loss: number): number {
  if (loss <= 0 || airAbsorption(1e5) * loss < 3) return Infinity;
  let lo = 5;
  let hi = 1e5;
  for (let i = 0; i < 40; i++) {
    const mid = Math.sqrt(lo * hi);
    if (airAbsorption(mid) * loss > 3) hi = mid;
    else lo = mid;
  }
  return lo;
}

/**
 * A wave as it arrives through the air: three one-pole lowpasses together losing 3 dB where the air does (`f3`), and
 * more and more above (the air's loss grows with the frequency squared). Its tail kept.
 */
function throughAir(wave: Float32Array, f3: number, rate: number): Float32Array {
  // Three alike lose 3 dB together where each loses 1: at 0.51 of its own cutoff.
  const f1 = f3 / 0.51;
  if (!(f1 < 0.45 * rate)) return wave;
  const k = 1 - Math.exp((-2 * Math.PI * f1) / rate);
  const out = new Float32Array(wave.length + Math.ceil((8 * rate) / (2 * Math.PI * f1)));
  let a = 0;
  let b = 0;
  let c = 0;
  for (let i = 0; i < out.length; i++) {
    a += k * ((wave[i] ?? 0) - a);
    b += k * (a - b);
    c += k * (b - c);
    out[i] = c;
  }
  return out;
}

/** The render's sample rate: thunder's highs end well under 12 kHz. */
export const THUNDER_RATE = 24000;
/** The longest thunder rendered (s): a spider flash's rumble, half a minute and more. */
const LONGEST = 50;

/**
 * The thunder heard from a bolt: stereo samples at `rate` (Hz), starting with the first wave's arrival, with the
 * speed of sound `speed` (m/s). Each piece of the channel's N-wave: its strength by its length and its bolt's stroke,
 * over its distance (spherical spreading), most of it sideways to its own axis (a piece across the line of hearing
 * sends its wave whole); its length a few ms, longer the farther it has come; its fronts sharp close, dulled far
 * (the air takes the highs). Placed left or right by where it is. Two to four strokes down the ground channel, 30 to
 * 120 ms apart, each weaker. Not scaled: the voice sets its loudness (thunderPeak tells its peak).
 */
export function renderThunder(bolt: Bolt, speed: number, rate = THUNDER_RATE, tuning: ThunderTuning = THUNDER_TUNING): [Float32Array, Float32Array] {
  const segments = channel(bolt, tuning);
  const random = seededRandom(bolt.seed, 137);
  const distances = segments.map((s) => Math.hypot(s.x, s.y, s.z));
  const nearest = Math.min(...distances);
  const strokes = [0];
  let extra = 0;
  while (extra < 3 && random() < tuning.strokes) extra++;
  // A positive strike: one long stroke. A flash within the cloud: no return strokes at all (its channel lit once).
  if (bolt.positive || bolt.kind === 'cloud') extra = 0;
  const energy = bolt.energy ?? 1;
  // Its waves' length by its energy (Few: as its root; eased, so the deepest and the sharpest stay thunder).
  const reach = energy ** 0.3;
  for (let i = 0; i < extra; i++) strokes.push(strokes[strokes.length - 1]! + 0.03 + 0.09 * random());
  const span = Math.min(LONGEST, (Math.max(...distances) - nearest) / speed + strokes[strokes.length - 1]! + 0.6);
  const length = Math.ceil(span * rate);
  const left = new Float32Array(length);
  const right = new Float32Array(length);
  const absorb = (bolt.absorb ?? 1) * tuning.air;
  const cutoffs = new Map<number, number>();
  // The air's cutoff by the piece's distance, every 25 m.
  const cutoffAt = (km: number) => {
    const key = Math.round(km * 40);
    let f = cutoffs.get(key);
    if (f === undefined) cutoffs.set(key, (f = airCutoff((key / 40) * absorb)));
    return f;
  };
  segments.forEach((s, i) => {
    const r = distances[i]!;
    const km = r / 1000;
    // Sideways to its axis: the wave whole; along it, a little.
    const along = Math.abs((s.ux * s.x + s.uy * s.y + s.uz * s.z) / r);
    const lobe = (1 - along * along) ** tuning.beam + tuning.along;
    // Spreading (a little gentler than a point's: the waves lengthen and keep their energy longer).
    const current = s.stroke ? 0.5 + 0.5 * Math.exp(-s.z / tuning.climb) : 1;
    const amp = (current * s.strength * Math.sqrt(s.length / 30) * lobe) / Math.max(0.05, km) ** tuning.spread;
    // The N-wave: its half-length (s) and its fronts' rise (s), longer and duller with distance.
    const half = ((tuning.halfMin + tuning.halfVar * random() + s.length / 20000) * reach * (1 + tuning.lengthen * km)) / (bolt.pitch ?? 1);
    const rise = tuning.rise0 + tuning.riseKm * km * (bolt.absorb ?? 1);
    // Where it is, as a head hears it: the far ear a little later (up to 0.65 ms, straight to one side; nothing for a
    // piece overhead or ahead) and a little weaker (its shadow), so the lows stay alike in both ears and the side is
    // heard by the timing. A few hundredths of a ms more or less each piece: the highs a little apart, as they are.
    const side = Math.max(-1, Math.min(1, (tuning.width * s.x) / r));
    const skew = Math.round((side * tuning.lag + (random() - 0.5) * 0.00008) * rate);
    const gl = 10 ** ((-tuning.shadow * Math.max(0, side)) / 20);
    const gr = 10 ** ((-tuning.shadow * Math.max(0, -side)) / 20);
    // A strong shock keeps its front steep over its first few hundred metres (it steepens as the air dulls it): the
    // air takes less from a near piece's crack than from a sound as weak.
    const near = Math.exp(-km / 0.8);
    const f3 = cutoffAt(km * (1 - tuning.steep * near));
    // How it rips: its flash's, near the ground (fading over the tearing's distance).
    const ripping = (bolt.rip ?? 1) * Math.exp(-km / tuning.tearingKm);
    // Its waves: a piece is kinked at every scale down to a metre, its small pieces each a little nearer or farther,
    // so its energy arrives spread (a crash, not a pop): over the time its length takes along the line of hearing,
    // and a share of its length (`micro`) however it lies. Many weaker waves, the energy kept.
    const shape = throughAir(nWave(half, rise, rate), f3, rate);
    // (A ripping strike's near pieces less so: their cracks stay apart.)
    const spread = (s.length * Math.max(along, tuning.micro * (1 - 0.75 * Math.min(1, ripping)))) / speed;
    // (Fewer the farther: there its waves are long and smeared anyway, and far runs are many.)
    const tiles = Math.max(1, Math.min(Math.max(4, Math.round(16 - 2 * km)), Math.round(spread / (2 * half)) + 1));
    // Its small kinks' own short waves, smeared over the time its length takes to arrive: the tearing of a close
    // strike (sharp near, gone with distance).
    const smear = (s.length * along) / speed;
    const tearing = tuning.tearing * Math.exp(-km / tuning.tearingKm) * Math.sqrt(bolt.rip ?? 1);
    // Its kinks' shock fronts (a fraction of a ms each): the air takes from them a little less than from a sound as
    // weak (as from six tenths of the way: brighter, they made a close crack shrill). A ripping strike's near pieces
    // have many.
    const kinkAir = cutoffAt(km * 0.6);
    const count = Math.round(5 + Math.min(tuning.ripKinks - 5, (tuning.ripKinks - 5) * ripping));
    // Over the time its length takes to arrive, and at least 10 ms (a piece across the line of hearing still tears).
    const span = Math.max(smear, 0.01);
    const kinks = tearing > 0.02 ? Array.from({ length: count }, () => ({ at: random() * span, shape: throughAir(front(0.0003 + 0.0012 * random(), rise, rate), kinkAir, rate), amp: tearing * (0.3 + 0.7 * random() ** 2) * (random() < 0.5 ? 1 : -1) })) : [];
    for (const [k, delay] of strokes.entries()) {
      if (k > 0 && !s.stroke) break;
      const weight = k === 0 ? 1 : 0.75 * 0.8 ** k;
      const at = (r - nearest) / speed + delay;
      for (let n = 0; n < tiles; n++) add(shape, Math.round((at + random() * spread) * rate), (amp * weight) / Math.sqrt(tiles));
      for (const kink of kinks) add(kink.shape, Math.round((at + kink.at) * rate), amp * weight * kink.amp);
    }
    function add(wave: Float32Array, start: number, a: number) {
      // The far ear later: the left when the piece is to the right.
      const l = Math.max(0, start + Math.max(0, skew));
      const r = Math.max(0, start + Math.max(0, -skew));
      // (Each side by itself, to the end of the thunder at most: the render's innermost loops.)
      const nl = Math.min(wave.length, length - l);
      for (let j = 0; j < nl; j++) left[l + j] = left[l + j]! + wave[j]! * a * gl;
      const nr = Math.min(wave.length, length - r);
      for (let j = 0; j < nr; j++) right[r + j] = right[r + j]! + wave[j]! * a * gr;
    }
  });
  // The highs the whole keeps and the lows it lets go: two one-pole lowpasses, two one-pole highpasses; then its
  // weight, the lows under bodyHz raised by `body` dB.
  const k = 1 - Math.exp((-2 * Math.PI * tuning.tone) / rate);
  const h = 1 - Math.exp((-2 * Math.PI * tuning.bass) / rate);
  const w = 1 - Math.exp((-2 * Math.PI * tuning.bodyHz) / rate);
  // A strong flash weighs more in the deep lows, a weak one less.
  const lift = 10 ** (Math.max(0, Math.min(11, tuning.body + 1.3 * Math.log(energy))) / 20) - 1;
  for (const side of [left, right]) {
    let a = 0;
    let b = 0;
    let c = 0;
    let d = 0;
    let e = 0;
    let f = 0;
    for (let i = 0; i < length; i++) {
      a += k * (side[i]! - a);
      b += k * (a - b);
      c += h * (b - c);
      d += h * (b - c - d);
      const x = b - c - d;
      e += w * (x - e);
      f += w * (e - f);
      side[i] = x + lift * f;
    }
  }
  // The tail faded, so a long one cut at LONGEST ends quietly.
  const fade = Math.min(length, Math.round(0.4 * rate));
  for (let i = 0; i < fade; i++) {
    const f = i / fade;
    left[length - 1 - i] = left[length - 1 - i]! * f;
    right[length - 1 - i] = right[length - 1 - i]! * f;
  }
  return [left, right];
}

/**
 * A lone shock front's samples: up over `rise`, then dying away over `tau` (s). A kink's crack: broad, without the
 * band a short N-wave rings in (its two jumps a fraction of a ms apart made a close strike honk, "tin can").
 */
function front(tau: number, rise: number, rate: number): Float32Array {
  const r = Math.max(1, Math.round(rise * rate));
  const out = new Float32Array(r + Math.ceil(5 * tau * rate));
  for (let i = 0; i < r; i++) out[i] = (i + 1) / r;
  const fall = Math.exp(-1 / (tau * rate));
  let v = 1;
  for (let i = r; i < out.length; i++) out[i] = v *= fall;
  return out;
}

/** An N-wave's samples: up over `rise`, down through zero over 2 × `half`, back over `rise`. */
function nWave(half: number, rise: number, rate: number): Float32Array {
  const r = Math.max(1, Math.round(rise * rate));
  const body = Math.max(2, Math.round(2 * half * rate));
  const out = new Float32Array(r + body + r);
  for (let i = 0; i < r; i++) out[i] = (i + 1) / r;
  for (let i = 0; i < body; i++) out[r + i] = 1 - (2 * (i + 1)) / body;
  for (let i = 0; i < r; i++) out[r + body + i] = -1 + (i + 1) / r;
  return out;
}

/**
 * A thunder made dense, as the ear hears a real one (and as the owner's reference recordings are): its peaks held to
 * `crest` dB over its blast's loudness by a limiter that looks a few ms ahead (it never clips: the gain is down before a
 * peak comes) and lets go over `release` s. In place.
 */
export function limitThunder(samples: [Float32Array, Float32Array], rate: number, crest = 8, release = 0.12): void {
  // Holding the peaks lowers the loudness the ceiling is measured from: a few passes settle it.
  for (let pass = 0; pass < 4; pass++) limitOnce(samples, rate, crest, release);
}

function limitOnce([left, right]: [Float32Array, Float32Array], rate: number, crest: number, release: number): void {
  const ceiling = thunderLoudness([left, right], rate) * 10 ** (crest / 20);
  const block = Math.max(1, Math.round(0.002 * rate));
  const blocks = Math.ceil(left.length / block);
  // Each block's peak, the next two's too (the look ahead).
  const peaks = new Float32Array(blocks);
  for (let b = 0; b < blocks; b++) {
    let p = 0;
    for (let i = b * block; i < Math.min(left.length, (b + 1) * block); i++) p = Math.max(p, Math.abs(left[i]!), Math.abs(right[i]!));
    peaks[b] = p;
  }
  const back = Math.exp(-(block / rate) / release);
  // From the first block's own gain: nothing slips through at the start.
  const first = Math.max(peaks[0] ?? 0, peaks[1] ?? 0, peaks[2] ?? 0);
  let gain = first > ceiling ? ceiling / first : 1;
  let previous = gain;
  for (let b = 0; b < blocks; b++) {
    const ahead = Math.max(peaks[b]!, peaks[b + 1] ?? 0, peaks[b + 2] ?? 0);
    const target = ahead > ceiling ? ceiling / ahead : 1;
    gain = target < gain ? target : target - (target - gain) * back;
    // Across the block, from the last block's gain to this one's: no step.
    const from = b * block;
    const to = Math.min(left.length, from + block);
    for (let i = from; i < to; i++) {
      const g = previous + ((gain - previous) * (i - from + 1)) / (to - from);
      left[i] = left[i]! * g;
      right[i] = right[i]! * g;
    }
    previous = gain;
  }
}

/**
 * A thunder held, as real ones are heard to (the owner, 2026-12-07, with a recording of 66 close strikes: "use it to get closer to real thunder"; on the whole
 * 5 dB under its blast after one to two seconds and 7 after two to four, where ours was 14 and 17 under; its weight from 120 to 700 Hz, little over 3 kHz): its
 * later peals brought up towards its blast, its blows driven into a growl that stays in the middle. A usual one part of the way (microphones level what they hear, the
 * ear less); a violent world's (`fierce` 1) all of it, as in the storm the owner gave as the result to aim for, and its crack less sharp. In place.
 */
export function heavier([left, right]: [Float32Array, Float32Array], rate: number, fierce: number): void {
  const step = Math.max(1, Math.round(0.02 * rate));
  const n = Math.ceil(left.length / step);
  const loud = new Float32Array(n);
  let e = 0;
  let most = 1e-9;
  for (let k = 0; k < n; k++) {
    let s = 0;
    for (let i = k * step; i < Math.min(left.length, (k + 1) * step); i++) s += (left[i]! ** 2 + right[i]! ** 2) / 2;
    // (Up at once, down over a third of a second: each boom keeps its own shape.)
    e = Math.max(Math.sqrt(s / step), e * Math.exp(-0.02 / 0.35));
    loud[k] = e;
    most = Math.max(most, e);
  }
  // (A little before each peal, so its front is not caught rising.)
  const gain = loud.map((_, k) => Math.min(2.2 + 2.8 * fierce, (most / Math.max(1e-9, loud[k]!, loud[Math.min(n - 1, k + 1)]!)) ** (0.35 + 0.25 * fierce)));
  const c = 1 - Math.exp((-2 * Math.PI * 320) / rate);
  const top = 1 - Math.exp((-2 * Math.PI * 1500) / rate);
  const soft = 1 - Math.exp((-2 * Math.PI * 1900) / rate);
  const growls = 0.25 + 0.5 * fierce;
  for (const x of [left, right]) {
    let [slow, slow2, mid, dull] = [0, 0, 0, 0];
    for (let i = 0; i < x.length; i++) {
      const at = i / step - 0.5;
      const k = Math.min(n - 1, Math.max(0, Math.floor(at)));
      const g = gain[k]! + (gain[Math.min(n - 1, k + 1)]! - gain[k]!) * Math.min(1, Math.max(0, at - k));
      const v = x[i]! * g;
      const torn = most * Math.tanh((3.5 * v) / most);
      slow += c * (torn - slow);
      slow2 += c * (torn - slow - slow2);
      mid += top * (torn - slow - slow2 - mid);
      dull += soft * (v - dull);
      x[i] = v + 0.6 * fierce * (dull - v) + growls * mid;
    }
  }
}

/** How loud a thunder is: the RMS of its loudest 0.3 s (its blast, or its loudest peal). */
export function thunderLoudness([left, right]: [Float32Array, Float32Array], rate: number): number {
  const w = Math.max(1, Math.round(0.3 * rate));
  const step = Math.max(1, Math.round(0.05 * rate));
  let best = 0;
  if (w === 6 * step && left.length >= w) {
    // The same windows, each step's energy taken once, not six times.
    const steps = new Float64Array(Math.floor(left.length / step));
    for (let k = 0; k < steps.length; k++) {
      let e = 0;
      for (let j = k * step; j < (k + 1) * step; j++) e += (left[j]! * left[j]! + right[j]! * right[j]!) / 2;
      steps[k] = e;
    }
    for (let k = 0; k + 6 <= steps.length; k++) best = Math.max(best, steps[k]! + steps[k + 1]! + steps[k + 2]! + steps[k + 3]! + steps[k + 4]! + steps[k + 5]!);
    return Math.sqrt(best / w);
  }
  for (let i = 0; i + w <= left.length || i === 0; i += step) {
    let e = 0;
    const end = Math.min(left.length, i + w);
    for (let j = i; j < end; j++) e += (left[j]! ** 2 + right[j]! ** 2) / 2;
    best = Math.max(best, e / Math.max(1, end - i));
    if (end === left.length) break;
  }
  return Math.sqrt(best);
}

/** A thunder's loudness over time: the RMS of each `step` s, for the beds to dip under. */
export function thunderEnvelope([left, right]: [Float32Array, Float32Array], rate: number, step = 0.1): Float32Array {
  const w = Math.max(1, Math.round(step * rate));
  const out = new Float32Array(Math.max(1, Math.ceil(left.length / w)));
  for (let k = 0; k < out.length; k++) {
    let e = 0;
    const end = Math.min(left.length, (k + 1) * w);
    for (let j = k * w; j < end; j++) e += (left[j]! ** 2 + right[j]! ** 2) / 2;
    out[k] = Math.sqrt(e / Math.max(1, end - k * w));
  }
  return out;
}

/** The peak of stereo samples. */
export function thunderPeak([left, right]: [Float32Array, Float32Array]): number {
  let peak = 0;
  for (let i = 0; i < left.length; i++) peak = Math.max(peak, Math.abs(left[i]!), Math.abs(right[i]!));
  return peak;
}
