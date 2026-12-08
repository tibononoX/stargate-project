// Recorded motion (docs/CHARACTER_PLAN.md, "Recorded motion"; the owner's request, 2026-12-07): how real people walked, ran, set
// off, stopped and turned (Carnegie Mellon's Motion Capture Database, free for all uses, credited on /legal), put on our
// skeleton by scripts/motion.ts. Motion matching: several times a second, of every recorded moment (and its mirror image),
// the one whose legs are most like his now and whose way ahead is most like what is asked of him goes on from there.
// Lengths in shares of his size. Pure, but for which motion is loaded (`setMotion`).
import { clamp, mirrored, normal, type Quat, type V3 } from '../rig/math.ts';
import { blend, times, turn, turnTo, turnY } from '../rig/math.ts';
import { BONE, PARENTS, REFERENCE_JOINTS, type BoneName } from '../rig/skeleton.ts';

const SIDED = ['Shoulder', 'UpperArm', 'LowerArm', 'Hand', 'UpperLeg', 'LowerLeg', 'Foot', 'Toes'] as const;
/** The bones whose turns are kept, in the way he faces: his trunk's, his left side's, his right's. */
export const KEPT: readonly BoneName[] = ['hips', 'spine', 'chest', 'upperChest', 'neck', 'head', ...SIDED.map((b) => `left${b}` as const), ...SIDED.map((b) => `right${b}` as const)];
/** A moment's numbers: where he is and which way he faces, his hips' height and their place from there, which feet are down, each bone's turn. */
export const WIDTH = 7 + KEPT.length * 3;
/** A turn's numbers are kept in shares of this: steps of 0.03 of a degree. */
export const TURN = 4096;
/** `walks`: they walk up to so fast, m/s (at any moment of a stride; none said: 1.75). */
export type MotionHead = { rate: number; walks?: number; clips: { name: string; from: number; count: number; /** One stride of a steady walk or run, going straight on (z), this far in all, m: it goes round. */ loop?: number }[] };

/** One moment: his place along the recording (m, radians), his hips from there, his feet down, his bones' turns. */
export type Moment = { x: number; z: number; heading: number; hips: V3; down: readonly [boolean, boolean]; turns: readonly Quat[] };
/** How far ahead his way counts, s. */
export const AHEAD = [0.2, 0.4, 0.7, 1] as const;
const TRAITS = 15 + AHEAD.length * 4;
export type Motion = {
  rate: number;
  /** Within a stride that goes round (over and over, `LOOPS` s of it): its speed, m/s, and how many moments it has; 0 elsewhere. Where there are some, one who goes straight on is on one (recorded.ts). */
  loop: Float32Array;
  period: Uint8Array;
  /** The speeds of those there are. */
  speeds: readonly number[];
  /** How many moments, and their numbers one after another (`momentOf`): arrays alone, so that a worker hands them over. */
  count: number;
  numbers: Float32Array;
  /** For each moment, its clip's last one; whether its way ahead is known far enough to go on from it. */
  last: Int32Array;
  from: Int32Array;
  /** Whether he runs then, or is about to: 1 hardly more than a fast walk, 2 surely. */
  runs: Uint8Array;
  /** Whether he is gathering speed, into a run or a sprint. */
  launches: Uint8Array;
  traits: Float32Array;
  means: Float32Array;
  weigh: Float32Array;
};

/** A joint's place in a moment, on the average man, his hips at `hips`. */
export const jointAt = (turns: readonly Quat[], hips: V3, bone: number): V3 => {
  const parent = PARENTS[bone]!;
  if (parent < 0) return hips;
  const p = jointAt(turns, hips, parent);
  const [a, b] = [REFERENCE_JOINTS[parent]!, REFERENCE_JOINTS[bone]!];
  const off = turn(turns[KEPT.indexOf(BONE_NAMES[parent]!)]!, [b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
  return [p[0] + off[0], p[1] + off[1], p[2] + off[2]];
};
const BONE_NAMES = Object.entries(BONE).sort((a, b) => a[1] - b[1]).map(([n]) => n as BoneName);
const FEET = [BONE.leftFoot, BONE.rightFoot] as const;

/** How much each trait counts: his feet's places, their speeds, his hips' speed, his way ahead, the way he faces there. */
const COUNTS = { foot: 1, swing: 1, hips: 1.2, way: 1.3, face: 1.1 };

/** A moment's numbers once read: its place and way, its hips, its feet down, each bone's turn. */
const READ = 7 + KEPT.length * 4;
/** A moment, by its number. */
export function momentOf(m: Pick<Motion, 'numbers'>, i: number): Moment {
  const { numbers: n } = m;
  const o = i * READ;
  const down = n[o + 6]!;
  return { x: n[o]!, z: n[o + 1]!, heading: n[o + 2]!, hips: [n[o + 3]!, n[o + 4]!, n[o + 5]!], down: [(down & 1) > 0, (down & 2) > 0], turns: KEPT.map((_, b): Quat => [n[o + 7 + b * 4]!, n[o + 8 + b * 4]!, n[o + 9 + b * 4]!, n[o + 10 + b * 4]!]) };
}

/** A stride that goes round is laid out for so long, s: as far as his way ahead counts, and some. */
const LOOPS = 4;
/** Played so much slower or faster at most, a stride still looks itself. */
const LOOP_RATES = [0.82, 1.35] as const;
/** How far off a speed is for one going at another. */
const apart = (a: number, b: number) => Math.abs(Math.log(a / b));
/** The stride that goes round nearest to a speed, by its own; 0: none can go so fast. */
export function loopFor(m: Motion, speed: number): number {
  return m.speeds.reduce((best, v) => (speed > v * LOOP_RATES[0] && speed < v * LOOP_RATES[1] && (!best || apart(v, speed) < apart(best, speed)) ? v : best), 0);
}
/** The file read: some 50 ms, in a worker (reader.ts). */
export function motionOf(file: ArrayBuffer): Motion {
  const long = new Uint32Array(file, 0, 1)[0]!;
  const head = JSON.parse(new TextDecoder().decode(new Uint8Array(file, 4, long))) as MotionHead;
  const data = new Int16Array(file, 4 + long);
  const moments: Moment[] = [];
  const last: number[] = [];
  const from: number[] = [];
  const loops: [speed: number, period: number][] = [];
  for (const mirror of [false, true])
    for (const clip of head.clips) {
      const first = moments.length;
      const rounds = clip.loop ? Math.ceil((LOOPS * head.rate) / clip.count) : 1;
      const all = clip.count * rounds;
      for (let i = 0; i < all; i++) {
        const o = (clip.from + (i % clip.count)) * WIDTH;
        const on = (clip.loop ?? 0) * Math.floor(i / clip.count);
        const n = (k: number) => data[o + k]! / 3000;
        const turns = KEPT.map((_, b): Quat => {
          const [x, y, z] = [0, 1, 2].map((k) => data[o + 7 + b * 3 + k]! / TURN) as [number, number, number];
          return normal([x, y, z, Math.sqrt(Math.max(0, 1 - x * x - y * y - z * z))]);
        });
        const down = [(data[o + 6]! & 1) > 0, (data[o + 6]! & 2) > 0] as const;
        moments.push(
          mirror
            ? { x: -n(0), z: n(1) + on, heading: -n(2) * 4, hips: [-n(4), n(3), n(5)], down: [down[1], down[0]], turns: turns.map((_, b) => mirrored(turns[b < 6 ? b : b < 14 ? b + 8 : b - 8]!)) }
            : { x: n(0), z: n(1) + on, heading: n(2) * 4, hips: [n(4), n(3), n(5)], down, turns },
        );
        last.push(first + all - 1);
        from.push(first);
        loops.push(clip.loop ? [(clip.loop * head.rate) / clip.count, clip.count] : [0, 0]);
      }
    }
  const numbers = new Float32Array(moments.length * READ);
  moments.forEach((m, i) => numbers.set([m.x, m.z, m.heading, ...m.hips, (m.down[0] ? 1 : 0) + (m.down[1] ? 2 : 0), ...m.turns.flat()], i * READ));
  const motion: Motion = { rate: head.rate, loop: Float32Array.from(loops, (l) => l[0]), period: Uint8Array.from(loops, (l) => l[1]), speeds: [...new Set(loops.map((l) => Math.fround(l[0])))].filter((v) => v > 0), count: moments.length, numbers, last: Int32Array.from(last), from: Int32Array.from(from), runs: new Uint8Array(moments.length), launches: new Uint8Array(moments.length), traits: new Float32Array(moments.length * TRAITS), means: new Float32Array(TRAITS), weigh: new Float32Array(TRAITS) };
  const feet = moments.map((m) => FEET.map((b) => jointAt(m.turns, m.hips, b)));
  for (let i = 0; i < moments.length; i++) {
    const [a, b] = [Math.max(from[i]!, i - 1), Math.min(last[i]!, i + 1)];
    const s = head.rate / Math.max(1, b - a);
    const [m, p, q] = [moments[i]!, moments[a]!, moments[b]!];
    const local = (x: number, z: number) => turn(turnY(-m.heading), [x, 0, z]);
    const v = local((q.x - p.x) * s, (q.z - p.z) * s);
    const t: number[] = [];
    for (const side of [0, 1] as const) t.push(...feet[i]![side]!);
    for (const side of [0, 1] as const) {
      const [f, g] = [feet[a]![side]!, feet[b]![side]!];
      // (As he goes: a foot on the ground goes back under him.)
      t.push((g[0] - f[0]) * s + v[0], (g[1] - f[1]) * s, (g[2] - f[2]) * s + v[2]);
    }
    t.push(v[0], (q.hips[1] - p.hips[1]) * s, v[2]);
    for (const ahead of AHEAD) {
      // (Past the recording's end, he goes on as he went.)
      const j = i + Math.round(ahead * head.rate);
      const e = moments[Math.min(j, last[i]!)]!;
      const over = Math.max(0, j - last[i]!) / head.rate;
      const before = moments[Math.max(from[i]!, last[i]! - 4)]!;
      const k = (over * head.rate) / Math.max(1, last[i]! - Math.max(from[i]!, last[i]! - 4));
      const end = moments[last[i]!]!;
      const way = local(e.x + (end.x - before.x) * k - m.x, e.z + (end.z - before.z) * k - m.z);
      const face = turnTo(m.heading, e.heading);
      t.push(way[0], way[2], Math.sin(face), Math.cos(face));
    }
    motion.traits.set(t, i * TRAITS);
    for (let j = i; j < Math.min(last[i]! - 3, i + head.rate * 1.1); j += 3) {
      const fast = (Math.hypot(moments[j + 3]!.x - moments[j]!.x, moments[j + 3]!.z - moments[j]!.z) * head.rate) / 3;
      motion.runs[i] = Math.max(motion.runs[i]!, fast > Math.max(2.3, head.walks ?? 0) ? 2 : fast > (head.walks ?? 1.75) ? 1 : 0);
    }
  }
  // (Over half a second: a stride's own quickening is no launch.)
  const pace = (i: number) => {
    const [a, b] = [Math.max(from[i]!, i - 8), Math.min(last[i]!, i + 8)];
    return (Math.hypot(moments[b]!.x - moments[a]!.x, moments[b]!.z - moments[a]!.z) * head.rate) / Math.max(1, b - a);
  };
  for (let i = 0; i < moments.length; i++) for (let j = i + 4; j <= Math.min(last[i]!, i + head.rate); j += 4) if (pace(j) > pace(i) + 0.6) motion.launches[i] = 1;
  // Each kind of trait on one scale: as much as it varies.
  const groups: [number, number, number][] = [[0, 6, COUNTS.foot], [6, 12, COUNTS.swing], [12, 15, COUNTS.hips]];
  AHEAD.forEach((_, k) => groups.push([15 + k * 4, 17 + k * 4, COUNTS.way], [17 + k * 4, 19 + k * 4, COUNTS.face]));
  for (const [a, b, counts] of groups) {
    let spread = 0;
    for (let k = a; k < b; k++) {
      let mean = 0;
      for (let i = 0; i < moments.length; i++) mean += motion.traits[i * TRAITS + k]! / moments.length;
      let varies = 0;
      for (let i = 0; i < moments.length; i++) varies += (motion.traits[i * TRAITS + k]! - mean) ** 2 / moments.length;
      motion.means[k] = mean;
      spread += Math.sqrt(varies) / (b - a);
    }
    for (let k = a; k < b; k++) motion.weigh[k] = counts / spread;
  }
  for (let i = 0; i < moments.length; i++) for (let k = 0; k < TRAITS; k++) motion.traits[i * TRAITS + k] = (motion.traits[i * TRAITS + k]! - motion.means[k]!) * motion.weigh[k]!;
  return motion;
}

const loaded = new Map<string, Motion>();
/** The motion a figure moves by (a man's, a woman's), once it has come. */
export const motionNow = (whose: string) => loaded.get(whose) ?? null;
export const setMotion = (m: Motion | null, whose: string) => void (m ? loaded.set(whose, m) : loaded.delete(whose));

/** His way ahead in his own terms: for each of `AHEAD`, where he will be (to his left, ahead, m) and the way he will face from now (radians). */
export type Way = readonly (readonly [left: number, ahead: number, turned: number])[];
/** What he is like now, for `best`: a moment's legs (`like`), going where `way` says. */
export function asked(m: Motion, like: number, way: Way): Float32Array {
  const t = m.traits.slice(like * TRAITS, (like + 1) * TRAITS);
  way.forEach(([left, ahead, turned], k) => {
    const o = 15 + k * 4;
    [left, ahead, Math.sin(turned), Math.cos(turned)].forEach((v, j) => (t[o + j] = (v - m.means[o + j]!) * m.weigh[o + j]!));
  });
  return t;
}
/** His legs: where each ankle is from under his hips (to his left, up, ahead, m), and how fast it goes, m/s. */
export type Legs = readonly (readonly [at: V3, goes: V3])[];
/** Asked of one not on a recording yet, going `v` (to his left, ahead, m/s), his legs so. */
export function fromOwn(m: Motion, way: Way, v: readonly [number, number], legs: Legs): Float32Array {
  const t = new Float32Array(TRAITS);
  [...legs[0]![0], ...legs[1]![0], ...legs[0]![1], ...legs[1]![1], v[0], 0, v[1]].forEach((v, k) => (t[k] = (v - m.means[k]!) * m.weigh[k]!));
  const w = asked(m, 0, way);
  t.set(w.subarray(15), 15);
  return t;
}
/** How far a moment is from what is asked. */
export function differs(m: Motion, i: number, t: Float32Array, most = Infinity): number {
  let sum = 0;
  const o = i * TRAITS;
  for (let k = 0; k < TRAITS && sum < most; k++) sum += (m.traits[o + k]! - t[k]!) ** 2;
  return sum;
}
/** Whether a moment is on a stride that goes round, and as good as any for that speed. */
export function fitsLoop(m: Motion, i: number, speed: number): boolean {
  const near = loopFor(m, speed);
  return near > 0 && m.loop[i]! > 0 && apart(m.loop[i]!, speed) < apart(near, speed) + 0.06;
}
/** The moment nearest to what is asked, with a little of its recording left; `walks`: of those who walk; `jogs`: of those who run; `steady`: not gathering speed; `loop`: of the stride that goes round at that speed, m/s (`loopFor`). */
export function best(m: Motion, t: Float32Array, walks = false, jogs = false, steady = false, loop = 0): { i: number; off: number } {
  let [i, off] = [0, Infinity];
  for (let j = 0; j < m.count; j++) {
    if (m.last[j]! - j < 8 || (walks && m.runs[j]) || (jogs && m.runs[j]! < 2) || (steady && m.launches[j]) || (loop > 0 && m.loop[j] !== loop)) continue;
    const d = differs(m, j, t, off);
    if (d < off) [i, off] = [j, d];
  }
  return { i, off };
}

/** Between two moments of a recording, `at` counted in moments. */
export function momentAt(m: Motion, where: number): Moment {
  const i = Math.floor(where);
  const a = momentOf(m, i);
  const t = clamp(where - i, 0, 1);
  if (t === 0 || i >= m.last[i]!) return a;
  const b = momentOf(m, i + 1);
  const mix = (p: number, q: number) => p + (q - p) * t;
  return { x: mix(a.x, b.x), z: mix(a.z, b.z), heading: mix(a.heading, b.heading), hips: [mix(a.hips[0], b.hips[0]), mix(a.hips[1], b.hips[1]), mix(a.hips[2], b.hips[2])], down: a.down, turns: a.turns.map((q, k) => blend(q, b.turns[k]!, t)) };
}
