// Writes the recorded motion the characters walk and run by (src/assets/characters/motion.pack, read by lib/character/anim/motion.ts),
// from Carnegie Mellon's Motion Capture Database (http://mocap.cs.cmu.edu: "free for all uses"; its files are not kept
// here). From web/: npx tsx scripts/motion.ts <folder with 16.asf, 16_08.amc...>
// With a second folder, ACCAD's Male2_bvh (bvh.ts): the man's own, motion-man.pack: his walks, runs, starts, stops and turns, and CMU's three sprints (he has none).
// Every recording put on our skeleton (rig/skeleton.ts: standing straight, arms down), 30 moments a second.
import { readFileSync, readdirSync } from 'node:fs';
import { RAD, about, arc, cross, dot, facing, normal, times, turn, turnTo, turnX, turnY, turnZ, undo, unit, add, scale as scaled, sub, length, type Quat, type V3 } from '../src/lib/character/rig/math.ts';
import { BODY } from '../src/lib/character/anim/feet.ts';
import { KEPT, TURN, WIDTH, jointAt, type MotionHead } from '../src/lib/character/anim/motion.ts';
import { BONE, REFERENCE_JOINTS } from '../src/lib/character/rig/skeleton.ts';
import { limb } from '../src/lib/character/rig/pose.ts';
import { performer } from './bvh.ts';
import { writePacked } from './pack.ts';

const folder = process.argv[2]!;
const his = process.argv[3];
/** The man's recordings: walking (B) and running (C). */
const HIS = ['B1_StandToWalk', 'B2_WalkToStand', 'B3_Walk', 'B9_WalkTurnLeft90', 'B10_WalkTurnLeft45', 'B11_WalkTurnLeft135', 'B12_WalkTurnRight90', 'B13_WalkTurnRight135', 'B14_WalkTurnRight45', 'B15_WalkTurnAround', 'B16_WalkTurnChange', 'C1_StandToRun', 'C2_RunToStand', 'C3_Run', 'C4_RunToWalk', 'C5_WalkToRun', 'C11_RunTurnLeft90', 'C12_RunTurnLeft45', 'C13_RunTurnLeft135', 'C14_RunTurnRight90', 'C15_RunTurnRight45', 'C16_RunTurnAround', 'C16_RunTurnRight135', 'C17_RunChangeDirection'];
/** Of CMU's, with them: sprints. */
const SPRINTS = ['127_06', '127_07', '127_08'];
/** Their lengths, in inches at 0.45, in metres. */
const METRE = 0.0254 / 0.45;
const RATE = 30;
const STEP = 120 / RATE;

type Bone = { name: string; parent: string | null; dir: V3; long: number; axis: Quat; dof: string[] };
const xyz = (x: number, y: number, z: number): Quat => times(times(turnZ(z * RAD), turnY(y * RAD)), turnX(x * RAD));
function skeleton(file: string) {
  const [head, tree] = readFileSync(file, 'utf8').replaceAll('\r', '').split(':hierarchy') as [string, string];
  const bones = new Map<string, Bone>([['root', { name: 'root', parent: null, dir: [0, 0, 0], long: 0, axis: [0, 0, 0, 1], dof: [] }]]);
  for (const block of head.split('begin\n').slice(1)) {
    const rows = block.split('\n').map((l) => l.trim().split(/ +/));
    const of = (k: string) => rows.find((r) => r[0] === k)?.slice(1) ?? [];
    const [name, dir, axis] = [of('name')[0]!, of('direction').map(Number), of('axis').map(Number)];
    bones.set(name, { name, parent: null, dir: unit([dir[0]!, dir[1]!, dir[2]!]), long: Number(of('length')[0]) * METRE, axis: xyz(axis[0]!, axis[1]!, axis[2]!), dof: of('dof') });
  }
  for (const line of tree.split('\n')) {
    const [parent, ...children] = line.trim().split(/ +/);
    if (bones.has(parent!)) for (const c of children) bones.get(c)!.parent = parent!;
  }
  const order: Bone[] = [];
  const visit = (b: Bone) => {
    order.push(b);
    for (const c of bones.values()) if (c.parent === b.name) visit(c);
  };
  visit(bones.get('root')!);
  return { bones, order };
}
type Skeleton = ReturnType<typeof skeleton>;
type Moment = { turns: Map<string, Quat>; ends: Map<string, V3> };
function moments(file: string, { order }: Skeleton): Moment[] {
  const frames: Map<string, number[]>[] = [];
  for (const line of readFileSync(file, 'utf8').replaceAll('\r', '').split('\n')) {
    const [name, ...v] = line.trim().split(/ +/);
    if (/^[0-9]+$/.test(name!) && !v.length) frames.push(new Map());
    else if (frames.length && v.length) frames.at(-1)!.set(name!, v.map(Number));
  }
  return frames.map((f) => {
    const turns = new Map<string, Quat>();
    const ends = new Map<string, V3>();
    for (const b of order) {
      const v = f.get(b.name) ?? [];
      if (!b.parent) {
        turns.set(b.name, xyz(v[3]!, v[4]!, v[5]!));
        ends.set(b.name, [v[0]! * METRE, v[1]! * METRE, v[2]! * METRE]);
        continue;
      }
      const r = ['rx', 'ry', 'rz'].map((d) => (b.dof.includes(d) ? v[b.dof.indexOf(d)]! : 0)) as [number, number, number];
      const q = times(turns.get(b.parent)!, times(times(b.axis, xyz(...r)), undo(b.axis)));
      turns.set(b.name, q);
      ends.set(b.name, add(ends.get(b.parent)!, turn(q, b.dir), b.long));
    }
    return { turns, ends };
  });
}

/** Their bone for each of ours, and how ours lies in it as they stand arms out. */
const LIMB = { Shoulder: 'clavicle', UpperArm: 'humerus', LowerArm: 'radius', Hand: 'hand', UpperLeg: 'femur', LowerLeg: 'tibia', Foot: 'foot', Toes: 'toes' } as const;
const TRUNK: Record<string, string> = { hips: 'root', spine: 'lowerback', chest: 'upperback', upperChest: 'thorax', neck: 'lowerneck', head: 'head' };
const theirs = (ours: string) => TRUNK[ours] ?? ours.replace(/^(left|right)(.*)$/, (_, s: string, b: keyof typeof LIMB) => s[0]! + LIMB[b]);

function smoothed(v: readonly number[], seconds: number): number[] {
  const n = Math.ceil(seconds * 120 * 3);
  return v.map((_, i) => {
    let [sum, all] = [0, 0];
    for (let d = -n; d <= n; d++) {
      const j = i + d;
      const k = Math.exp(-((d / (seconds * 120)) ** 2) / 2);
      // (Past its ends it goes on as it went.)
      const at = j < 0 ? 2 * v[0]! - v[Math.min(v.length - 1, -j)]! : j >= v.length ? 2 * v.at(-1)! - v[Math.max(0, 2 * v.length - 2 - j)]! : v[j]!;
      sum += at * k;
      all += k;
    }
    return sum / all;
  });
}
const part = (v: readonly number[], share: number) => [...v].sort((a, b) => a - b)[Math.floor((v.length - 1) * share)]!;
/** How far each bone of his trunk leans ahead at a speed, degrees (under 0: ahead). */
const LEANS: Record<string, (speed: number) => number> = { hips: (v) => -v, spine: (v) => -2 - 2 * v, chest: (v) => -3 - 2 * v, upperChest: (v) => -2 - 2 * v, neck: () => -8, head: () => -3 };
/** How far out his arms hang on the whole, at a speed: he wears a vest they did not. */
const ARMS_OUT = (v: number) => (8 + 1.5 * v) * RAD;
/** A foot's turn that undoes how its bone lies: tipped ahead, then to its side. */
const layFlat = ([ahead, aside]: readonly [number, number]): Quat => undo(times(turnX(-ahead), turnZ(aside)));
/** Our man's thigh and shin, m. */
const LEG = 0.855;

/** The man's feet point a little out as he stands on them (they pointed in), his knees as they do; flat until they are well behind him: his heels came up as soon as he was over them. */
const TOES_OUT = 7 * RAD;
function soles(turns: Quat[][], feet: readonly { down: boolean; ahead: number }[][]): void {
  (['left', 'right'] as const).forEach((s, side) => {
    const out = side ? -1 : 1;
    const of = (b: 'UpperLeg' | 'LowerLeg' | 'Foot' | 'Toes') => KEPT.indexOf(`${s}${b}`);
    const yaw = (q: Quat) => {
      const z = turn(q, [0, 0, 1]);
      return Math.atan2(z[0], z[2]) * out;
    };
    const flat = (i: number) => feet[i]![side]!.down && Math.abs(feet[i]![side]!.ahead) < 0.2;
    const mean = part(turns.flatMap((t, i) => (flat(i) ? [yaw(t[of('Foot')]!)] : [])), 0.5);
    const knee = part(turns.flatMap((t, i) => (flat(i) ? [yaw(t[of('LowerLeg')]!)] : [])), 0.5);
    turns.forEach((t, i) => {
      for (const b of ['Foot', 'Toes'] as const) t[of(b)] = times(turnY(out * (TOES_OUT - mean)), t[of(b)]!);
      for (const b of ['UpperLeg', 'LowerLeg'] as const) t[of(b)] = times(turnY(out * (TOES_OUT * 0.7 - knee)), t[of(b)]!);
      const { down, ahead } = feet[i]![side]!;
      if (!down) return;
      const z = turn(t[of('Foot')]!, [0, 0, 1]);
      const dips = -Math.asin(z[1]);
      // (Under him, none of it; from 0.16 m behind him more and more, all of it at 0.36.)
      const left = Math.min(1, Math.max(0, (-ahead - 0.16) / 0.2));
      if (dips > 0) t[of('Foot')] = times(about(unit(cross([0, 1, 0], z)), -dips * (1 - left * left * (3 - 2 * left))), t[of('Foot')]!);
    });
  });
}
/** The man's legs made to fit: each foot as low as a boot's ankle is when it is flat on the ground (his right was 2.5 cm lower than his left), his hips as high as has the leg he stands on nearly straight, his knees found again. */
function onHisFeet(name: string, rows: number[][]): void {
  const turnsOf = (r: number[]) => KEPT.map((_, b): Quat => {
    const [x, y, z] = [0, 1, 2].map((k) => r[7 + b * 3 + k]! / TURN) as [number, number, number];
    return normal([x, y, z, Math.sqrt(Math.max(0, 1 - x * x - y * y - z * z))]);
  });
  const all = rows.map((r) => {
    const turns = turnsOf(r);
    const hips: V3 = [r[4]! / 3000, r[3]! / 3000, r[5]! / 3000];
    return { turns, hips, legs: (['left', 'right'] as const).map((s, side) => ({ s, down: (r[6]! >> side) % 2 === 1, hip: jointAt(turns, hips, BONE[`${s}UpperLeg`]), ankle: jointAt(turns, hips, BONE[`${s}Foot`]) })) };
  });
  soles(all.map((m) => m.turns), all.map((m) => m.legs.map((l) => ({ down: l.down, ahead: l.ankle[2] - l.hip[2] }))));
  rows.forEach((r, i) => {
    for (const s of ['left', 'right'] as const)
      for (const b of ['Foot', 'Toes'] as const) {
        const k = KEPT.indexOf(`${s}${b}`);
        const q = normal(all[i]!.turns[k]!);
        (q[3] < 0 ? q.map((v) => -v) : q).slice(0, 3).forEach((v, j) => (r[7 + k * 3 + j] = Math.round(v * TURN)));
      }
  });
  const low = [0, 1].map((side) => part(all.filter((m) => m.legs[side]!.down).map((m) => m.legs[side]!.ankle[1]), 0.2) - BODY.ankle);
  const reach = BODY.thigh + BODY.shin;
  const spare = part(all.flatMap((m) => m.legs.flatMap((l, side) => (l.down && Math.abs(l.ankle[2] - l.hip[2]) < 0.12 ? [reach - 0.0035 - (l.hip[1] - l.ankle[1] + low[side]!)] : []))), 0.25);
  const up = name.startsWith('B') ? Math.min(0.045, Math.max(0, spare)) : name.startsWith('C') ? 0.012 : 0.04;
  console.log(name, 'feet too high by', low.map((v) => (v * 100).toFixed(1)).join(' '), 'cm; hips up', (up * 100).toFixed(1));
  /** Soft over the moments round each. */
  const soft = (v: readonly number[], wide: number) => v.map((_, i) => {
    let [sum, n] = [0, 0];
    for (let d = -6; d <= 6; d++) {
      const k = Math.exp(-((d / wide) ** 2) / 2);
      sum += v[Math.min(v.length - 1, Math.max(0, i + d))]! * k;
      n += k;
    }
    return sum / n;
  });
  // Each ankle as high as its foot has it, its sole on the ground while it is down.
  const ankles = [0, 1].map((side) => {
    const by = all.map((m) => {
      const { s, down, ankle } = m.legs[side]!;
      const foot = m.turns[KEPT.indexOf(`${s}Foot`)]!;
      const under = Math.min(turn(foot, [0, -BODY.ankle, -BODY.heel])[1], turn(foot, [0, -BODY.ankle, BODY.ball])[1]);
      return down ? -under - ankle[1] : -low[side]!;
    });
    return soft(by, 0.8).map((v, i) => all[i]!.legs[side]!.ankle[1] + (all[i]!.legs[side]!.down ? by[i]! : v));
  });
  // His hips no higher than the legs he stands on reach, his heels down.
  const over = all.map((m, i) => Math.max(0, ...m.legs.map((l, side) => (l.down ? l.hip[1] + up - ankles[side]![i]! - Math.sqrt((reach - 0.0035) ** 2 - (l.ankle[0] - l.hip[0]) ** 2 - (l.ankle[2] - l.hip[2]) ** 2) : 0))));
  const sinks = soft(over.map((_, i) => Math.max(...over.slice(Math.max(0, i - 1), i + 2))), 1.6);
  rows.forEach((r, i) => {
    const { turns, legs } = all[i]!;
    const rise = up - sinks[i]!;
    r[3] = r[3]! + Math.round(rise * 3000);
    legs.forEach(({ s, hip, ankle }, side) => {
      const [thigh, shin] = [KEPT.indexOf(`${s}UpperLeg`), KEPT.indexOf(`${s}LowerLeg`)];
      const leg = limb(add(hip, [0, rise, 0]), [ankle[0], ankles[side]![i]!, ankle[2]], BODY.thigh, BODY.shin, add(turn(turns[thigh]!, [0, 0, 1]), turn(turns[shin]!, [0, 0, 1]), 0.6), false);
      for (const [b, q] of [[thigh, leg.upper], [shin, leg.lower]] as const) (q[3] < 0 ? q.map((v) => -v) : q).slice(0, 3).forEach((v, k) => (r[7 + b * 3 + k] = Math.round(v * TURN)));
    });
  });
}
/** His body as his arms meet it, m: half its width, how deep (his belt, holster and vest on), his arms' bones a little outside it. */
const TRUNK_WIDE = 0.205 + 0.022;
const TRUNK_DEEP = 0.145 + 0.022;
/** His arms kept out of his hips, his holster and his vest: each swung out from its shoulder while it would go through them, as little as does, gently. */
function clearOfHim(name: string, rows: number[][]): void {
  const turnsOf = (r: number[]) => KEPT.map((_, b): Quat => {
    const [x, y, z] = [0, 1, 2].map((k) => r[7 + b * 3 + k]! / TURN) as [number, number, number];
    return normal([x, y, z, Math.sqrt(Math.max(0, 1 - x * x - y * y - z * z))]);
  });
  const all = rows.map((r) => ({ turns: turnsOf(r), hips: [r[4]! / 3000, r[3]! / 3000, r[5]! / 3000] as V3 }));
  const most = (['left', 'right'] as const).map((s, side) => {
    const out = side ? -1 : 1;
    const need = all.map(({ turns, hips }) => {
      const at = (b: 'UpperArm' | 'LowerArm' | 'Hand') => jointAt(turns, hips, BONE[`${s}${b}`]);
      const [shoulder, elbow, wrist, chest] = [at('UpperArm'), at('LowerArm'), at('Hand'), jointAt(turns, hips, BONE.upperChest)];
      const fist = add(wrist, turn(turns[KEPT.indexOf(`${s}Hand`)]!, [0, -0.1, 0]));
      const points = [elbow, scaled(add(elbow, wrist), 0.5), wrist, fist].map((p) => sub(p, shoulder));
      for (let a = 0; a < 40; a++) {
        const q = turnZ(out * a * RAD);
        const clear = points.every((p) => {
          const v = add(shoulder, turn(q, p));
          // (His trunk's middle at that height: he leans.)
          const up = Math.min(1, (v[1] - hips[1]) / (chest[1] - hips[1]));
          const [x, z] = [out * (v[0] - hips[0] - (chest[0] - hips[0]) * Math.max(0, up)), (v[2] - hips[2] - (chest[2] - hips[2]) * Math.max(0, up)) / TRUNK_DEEP];
          return Math.abs(z) >= 1 || x >= TRUNK_WIDE * Math.cbrt(1 - Math.abs(z) ** 3);
        });
        if (clear) return a;
      }
      return 40;
    });
    const held = need.map((_, i) => Math.max(...need.slice(Math.max(0, i - 2), i + 3)));
    const soft = held.map((_, i) => {
      let [sum, n] = [0, 0];
      for (let d = -5; d <= 5; d++) {
        const k = Math.exp(-(d * d) / 8);
        sum += held[Math.min(rows.length - 1, Math.max(0, i + d))]! * k;
        n += k;
      }
      return sum / n;
    });
    rows.forEach((r, i) => {
      for (const b of ['UpperArm', 'LowerArm', 'Hand'] as const) {
        const k = KEPT.indexOf(`${s}${b}`);
        const q = normal(times(turnZ(out * soft[i]! * RAD), all[i]!.turns[k]!));
        (q[3] < 0 ? q.map((v) => -v) : q).slice(0, 3).forEach((v, j) => (r[7 + k * 3 + j] = Math.round(v * TURN)));
      }
    });
    return `${part(soft, 0.5).toFixed(0)} to ${Math.max(...soft).toFixed(0)}`;
  });
  console.log(name, 'arms out of him by', most.join(', '), 'degrees');
}
/** The man's steady strides, of every recording: from a moment to the same one a stride later, straight on at one speed. */
type Stride = { name: string; rows: number[][]; speed: number; off: number };
const found: Stride[] = [];
function strides(name: string, rows: number[][]) {
  for (let i = 0; i < rows.length; i++)
    for (let p = 16; p <= 42 && i + p + 1 < rows.length; p++) {
      const [a, b] = [rows[i]!, rows[i + p]!];
      const [dx, dz] = [b[0]! - a[0]!, b[1]! - a[1]!];
      const far = Math.hypot(dx, dz) / 3000;
      const speed = (far * RATE) / p;
      // (A walk's stride takes 0.95 to 1.4 s, a run's 0.6 to 0.8.)
      if (speed < 0.9 || (speed < 2.1 ? p < 28 : p > 25 || speed < 2.6)) continue;
      const way = Math.atan2(dx, dz);
      let off = 0;
      for (const shift of [0, 1]) for (let k = 3; k < WIDTH; k++) if (k !== 6) off += ((rows[i + p + shift]![k]! - rows[i + shift]![k]!) / (k < 7 ? 3000 * 0.02 : TURN * 0.04)) ** 2 / 2 / WIDTH;
      off += (Math.abs(b[2]! - a[2]!) * 4) / 3000 / 0.06;
      for (let j = i; j < i + p; j++) off += Math.abs(turnTo(way, (rows[j]![2]! * 4) / 3000)) / p / 0.15;
      // (At one speed: halfway, half the way.)
      off += Math.abs(Math.hypot(rows[i + (p >> 1)]![0]! - a[0]!, rows[i + (p >> 1)]![1]! - a[1]!) / 3000 / far - (p >> 1) / p) / 0.02;
      found.push({ name, rows: rows.slice(i, i + p + 1), speed, off });
    }
}
/** One made to go round: straight along z, what differs at its end taken up little by little. */
function rounded({ rows }: Stride): { rows: number[][]; long: number } {
  const [a, b] = [rows[0]!, rows.at(-1)!];
  const p = rows.length - 1;
  const way = Math.atan2(b[0]! - a[0]!, b[1]! - a[1]!);
  const [c, s] = [Math.cos(way), Math.sin(way)];
  const mean = rows.slice(0, p).reduce((t, r) => t + r[2]!, 0) / p;
  return {
    long: Math.hypot(b[0]! - a[0]!, b[1]! - a[1]!) / 3000,
    rows: rows.slice(0, p).map((r, i) => r.map((v, k) => {
      const [x, z] = [r[0]! - a[0]!, r[1]! - a[1]!];
      if (k === 6) return v;
      return Math.round(k === 0 ? x * c - z * s : k === 1 ? x * s + z * c : v - (k === 2 ? mean : 0) - ((b[k]! - a[k]!) * (i / p - (k === 2 ? 0.5 : 0))));
    })),
  };
}
/**
 * A sprint, made of one of his runs (no recording goes faster than 4.8 m/s): his trunk's as it was, leaning more; his legs and arms as sprinters' go. Long strides, a short
 * time on the ball of each foot, the heel up to the seat, the knee up high in front; his elbows at about a right angle, his hands from his hip to his chin.
 */
const SPRINT = { rows: 16, long: 3.2, lean: 8, thigh: [-24, -14, 4, 24, 44, 58, 66, 66, 58, 47, 37], knee: [38, 72, 102, 120, 124, 112, 92, 70, 47, 29, 19], foot: [15, 12, 8, 4, 0, -4, -6, -8, -6, -2, 6] } as const;
function sprinting(run: number[][]): number[][] {
  const lands = run.findIndex((r, i) => r[6]! % 2 === 1 && run.at(i - 1)![6]! % 2 === 0);
  const pitched = (a: number) => turnX(a * RAD);
  return Array.from({ length: SPRINT.rows }, (_, i) => {
    const at = i / SPRINT.rows;
    const from = lands + at * run.length;
    const [a, b] = [run[Math.floor(from) % run.length]!, run[(Math.floor(from) + 1) % run.length]!];
    const r = a.map((v, k) => v + (b[k]! - v) * (from % 1));
    const turns = KEPT.map((_, n): Quat => {
      const [x, y, z] = [0, 1, 2].map((k) => r[7 + n * 3 + k]! / TURN) as [number, number, number];
      return normal([x, y, z, Math.sqrt(Math.max(0, 1 - x * x - y * y - z * z))]);
    });
    const put = (b: (typeof KEPT)[number], q: Quat) => void (turns[KEPT.indexOf(b)] = normal(q));
    for (const [b, k] of [['spine', 0.5], ['chest', 1], ['upperChest', 1]] as const) put(b, times(pitched(k * SPRINT.lean), turns[KEPT.indexOf(b)]!));
    // (His hips lowest over each foot, highest between two.)
    const hips: V3 = [r[4]! / 3000, 0, r[5]! / 3000];
    const joints = [BONE.leftUpperLeg, BONE.rightUpperLeg].map((b) => jointAt(turns, hips, b)[1]);
    hips[1] = 0.91 - 0.02 * Math.cos(4 * Math.PI * (at - 0.115)) - (joints[0]! + joints[1]!) / 2;
    let down = 0;
    (['left', 'right'] as const).forEach((s, side) => {
      const out = side ? -1 : 1;
      const n = (i + (side * SPRINT.rows) / 2) % SPRINT.rows;
      const hip = jointAt(turns, hips, BONE[`${s}UpperLeg`]);
      let [ankle, dips, knee]: [V3, number, V3] = [[0, 0, 0], 0, [0, 0, 1]];
      if (n < 5) {
        // On the ground: the ball of his foot stays where it is, his heel comes up as he pushes off.
        down |= 1 << side;
        dips = [0, 0, 2, 18, 48][n]!;
        ankle = sub([0, 0, hips[2] + 0.4 - (SPRINT.long * n) / SPRINT.rows], turn(pitched(dips), [0, -BODY.ankle, BODY.ball]));
      } else {
        const [thigh, bent] = [SPRINT.thigh[n - 5]!, SPRINT.knee[n - 5]!];
        dips = bent - thigh + SPRINT.foot[n - 5]!;
        ankle = add(add(hip, turn(pitched(-thigh), [0, -BODY.thigh, 0])), turn(pitched(bent - thigh), [0, -BODY.shin, 0]));
        knee = turn(pitched(bent / 2 - thigh), [0, 0, 1]);
      }
      ankle = [hips[0] + out * 0.06, ankle[1], ankle[2]];
      const leg = limb(hip, ankle, BODY.thigh, BODY.shin, knee, false);
      put(`${s}UpperLeg`, leg.upper);
      put(`${s}LowerLeg`, leg.lower);
      put(`${s}Foot`, times(turnY(out * 5 * RAD), pitched(dips)));
      put(`${s}Toes`, times(turnY(out * 5 * RAD), pitched(n < 5 ? 0 : dips)));
      // Each arm goes with the other leg.
      const swing = Math.cos(2 * Math.PI * (at + side / 2 - 0.23));
      const [arm, elbow] = [-14 + 46 * swing, 95 + 15 * swing];
      put(`${s}UpperArm`, times(turnZ(out * 12 * RAD), pitched(-arm)));
      const fore = times(turnY(-out * (12 + 12 * swing) * RAD), times(turnZ(out * 6 * RAD), pitched(-arm - elbow)));
      for (const b of ['LowerArm', 'Hand'] as const) put(`${s}${b}`, fore);
    });
    return [0, at * SPRINT.long * 3000, r[2]!, hips[1] * 3000, r[4]!, r[5]!, down, ...turns.flatMap((q) => (q[3] < 0 ? q.map((v) => -v) : q).slice(0, 3).map((v) => v * TURN))].map(Math.round);
  });
}
/** The speeds he has one for, m/s; `short`: its steps made this much shorter, for slower ones (his bones nearer to how he stands: his steadiest walk is a brisk one, and his run no jog: shorter, quicker, more upright, as a jog is). */
const SPEEDS: readonly { at: number; short?: number; /** His trunk this much more upright, degrees. */ upright?: number; /** Made a sprint (`sprinting`). */ sprint?: boolean }[] = [{ at: 1.68, short: 0.68 }, { at: 1.68, short: 0.87 }, { at: 1.68 }, { at: 3.65, short: 0.88, upright: 7 }, { at: 4.75 }, { at: 3.65, sprint: true }];
function shortened(rows: number[][], by: number): number[][] {
  const mean = rows[0]!.map((_, k) => rows.reduce((t, r) => t + r[k]!, 0) / rows.length);
  const tall = Math.max(...rows.map((r) => r[3]!));
  const leg = (k: number) => k >= 7 && /Leg|Foot|Toes/.test(KEPT[Math.floor((k - 7) / 3)]!);
  return rows.map((r) => r.map((v, k) => (k === 6 || k === 0 ? v : k === 1 ? Math.round(v * by) : Math.round((k === 3 ? tall : leg(k) ? 0 : mean[k]!) * (1 - by) + v * by))));
}

/** How far ahead his arms are turned at a speed, degrees: his shoulders' joints lie off where they are, and his arms hung and swung behind him (the owner: more ahead than behind). */
const ARMS_AHEAD = (v: number) => (v < 1.5 ? 4 + (9 * v) / 1.5 : 13 + 21 * Math.min(1, (v - 1.5) / 1.7));

const head: MotionHead = { rate: RATE, ...(his ? { walks: 2.15 } : {}), clips: [] };
const out: number[] = [];
for (const subject of his ? ['Male2', ...new Set(SPRINTS.map((f) => f.split('_')[0]!))] : ['16', '127', '09']) {
  const him = subject === 'Male2' ? performer(his!, subject) : null;
  const sk = him ?? skeleton(`${folder}/${subject}.asf`);
  const files = him ? HIS : readdirSync(folder).filter((f) => f.startsWith(`${subject}_`) && f.endsWith('.amc') && (!his || SPRINTS.includes(f.replace('.amc', '')))).sort();
  const scale = LEG / (sk.bones.get('lfemur')!.long + sk.bones.get('ltibia')!.long);
  const clips = files.map((f) => ({ name: f.replace('.amc', ''), all: him ? him.take(`${subject}_${f}`) : moments(`${folder}/${f}`, sk as Skeleton) }));
  // Where a boot is on the ground, and how its bone lies then.
  const floors = clips.map(({ all }) => part(all.flatMap((m) => ['lfoot', 'rfoot'].map((b) => m.ends.get(b)![1])), 0.04));
  const down = clips.map(({ all }, c) =>
    ['l', 'r'].map((s) => {
      const raw = all.map((m, i) => {
        const [a, b] = [all[Math.max(0, i - 3)]!, all[Math.min(all.length - 1, i + 3)]!];
        const speed = length(sub(b.ends.get(`${s}foot`)!, a.ends.get(`${s}foot`)!)) / ((Math.min(all.length - 1, i + 3) - Math.max(0, i - 3)) / 120);
        return m.ends.get(`${s}foot`)![1] - floors[c]! < 0.05 && speed < 0.75;
      });
      // (Neither a blink of it nor a gap.)
      return raw.map((_, i) => raw.slice(Math.max(0, i - 4), i + 5).filter(Boolean).length > 4);
    }),
  );
  // How their feet's bones lie while they stand on them: turned so that a sole on the ground lies flat on it.
  const lies = ['l', 'r'].map((s, side) => {
    const tilt: number[][] = [[], []];
    clips.forEach(({ all }, c) => all.forEach((m, i) => {
      const t = down[c]![side]!;
      // (The middle of its time on the ground: flat.)
      if (!t[i] || !t[i - 8] || !t[i + 8]) return;
      const [x, z] = [turn(m.turns.get(`${s}foot`)!, [1, 0, 0]), turn(m.turns.get(`${s}foot`)!, [0, 0, 1])];
      tilt[0]!.push(Math.atan2(z[1], Math.hypot(z[0], z[2])));
      tilt[1]!.push(Math.atan2(x[1], Math.hypot(x[0], x[2])));
    }));
    return [part(tilt[0]!, 0.6), part(tilt[1]!, 0.5)] as const;
  });
  // Their hips' middle between their hips' joints, as ours are.
  const pelvis = (m: Moment) => scaled(add(m.ends.get('lhipjoint')!, m.ends.get('rhipjoint')!), 0.5);
  const headings = clips.map(({ all }) => {
    const yaw: number[] = [];
    for (const m of all) {
      const ahead = turn(m.turns.get('root')!, [0, 0, 1]);
      const now = Math.atan2(ahead[0], ahead[2]);
      yaw.push(yaw.length ? yaw.at(-1)! + turnTo(yaw.at(-1)!, now) : now);
    }
    return smoothed(yaw, 0.14);
  });
  // (Their markers sit at an angle on them: on the whole he leans to neither side, looks ahead, and leans ahead as much as goes with his speed.)
  const straight: Record<string, Quat> = Object.fromEntries(Object.entries(LEANS).map(([b, lean]) => {
    const off = clips.map(({ all }, c) => {
      const [first, last] = [pelvis(all[0]!), pelvis(all.at(-1)!)];
      const speed = (Math.hypot(last[0] - first[0], last[2] - first[2]) * 120) / all.length;
      const sum = [0, 0, 0];
      all.forEach((m, i) => {
        const q = times(turnY(-headings[c]![i]!), m.turns.get(theirs(b))!);
        const [side, ahead] = [turn(q, [1, 0, 0]), turn(q, [0, 0, 1])];
        [Math.atan2(ahead[1], Math.hypot(ahead[0], ahead[2])) - lean(speed) * RAD, Math.atan2(ahead[0], ahead[2]), Math.atan2(side[1], Math.hypot(side[0], side[2]))].forEach((v, k) => (sum[k]! += v / all.length));
      });
      return sum;
    });
    const [pitch, yaw, roll] = [0, 1, 2].map((k) => part(off.map((o) => o[k]!), 0.5)) as [number, number, number];
    console.log(subject, b, [pitch, yaw, roll].map((v) => (v / RAD).toFixed(1)).join(' '));
    return [b, undo(times(turnY(yaw), times(turnX(-pitch), turnZ(roll))))];
  }));
  const speeds = clips.map(({ all }) => (Math.hypot(...sub(pelvis(all[0]!), pelvis(all.at(-1)!))) * 120) / all.length);
  const armsOut = ['l', 'r'].map((s, side) => part(clips.map(({ all }, c) => {
    let sum = 0;
    all.forEach((m, i) => {
      const [x, y] = turn(times(turnY(-headings[c]![i]!), m.turns.get(`${s}humerus`)!), sk.bones.get(`${s}humerus`)!.dir);
      sum += Math.atan2(side ? -x : x, -Math.min(y, -0.3)) / all.length;
    });
    return ARMS_OUT(speeds[c]!) - sum;
  }), 0.5));
  console.log(subject, 'arms out by', armsOut.map((v) => (v / RAD).toFixed(0)).join(' '));
  for (const [c, { name, all }] of clips.entries()) {
    const [x, z] = [0, 2].map((k) => smoothed(all.map((m) => pelvis(m)[k]! * scale), 0.12)) as [number[], number[]];
    const heading = headings[c]!;
    const from = out.length / WIDTH;
    const rows: number[][] = [];
    const soles: V3[][][] = [];
    const high: number[] = [];
    for (let i = 0; i < all.length; i += STEP) {
      const m = all[i]!;
      const back = turnY(-heading[i]!);
      const hips = pelvis(m);
      const off = turn(back, [hips[0] * scale - x[i]!, 0, hips[2] * scale - z[i]!]);
      const turns: Quat[] = [];
      const row = [x[i]! - x[0]!, z[i]! - z[0]!, heading[i]! / 4, (hips[1] - floors[c]!) * scale, off[0], off[2]].map((v) => Math.round(v * 3000));
      row.push((down[c]![0]![i] ? 1 : 0) + (down[c]![1]![i] ? 2 : 0));
      // His arms by the way theirs point: turned about the elbow's own hinge (nearly straight, about his side to side).
      const [a0, a1] = [Math.max(0, i - 36), Math.min(all.length - 1, i + 36)];
      const ahead = his ? turnX(-ARMS_AHEAD((Math.hypot(x[a1]! - x[a0]!, z[a1]! - z[a0]!) * 120) / (a1 - a0)) * RAD) : turnX(0);
      const arms = [0, 1].map((side) => {
        const [a, f] = ['humerus', 'radius'].map((b) => {
          const their = `${side ? 'r' : 'l'}${b}`;
          return turn(ahead, turn(turnZ((side ? -1 : 1) * (him && name.startsWith('C') ? 0 : armsOut[side]!)), turn(times(back, m.turns.get(their)!), sk.bones.get(their)!.dir)));
        }) as [V3, V3];
        const hinge = add(cross(f, a), [1, 0, 0], 0.2);
        return [a, f].map((way) => {
          const y = scaled(way, -1);
          const x = unit(add(hinge, y, -dot(hinge, y)));
          return facing(x, y, cross(x, y));
        });
      });
      for (const ours of KEPT) {
        const their = theirs(ours);
        const bone = sk.bones.get(their)!;
        const limb = /Arm|Leg/.test(ours) || /Hand/.test(ours);
        const lie: Quat = limb ? arc([0, -1, 0], bone.dir) : /Foot|Toes/.test(ours) ? layFlat(lies[ours.startsWith('left') ? 0 : 1]!) : (straight[ours] ?? [0, 0, 0, 1]);
        let q = normal(times(back, times(m.turns.get(their)!, lie)));
        const s = ours.startsWith('left') ? 1 : -1;
        if (/Arm/.test(ours)) q = normal(arms[s > 0 ? 0 : 1]![/Upper/.test(ours) ? 0 : 1]!);
        // (Their hands' markers say little: his hang from his forearms, at ease.)
        if (/Hand/.test(ours)) q = normal(times(turns.at(-1)!, times(times(turnY(-s * 12 * RAD), turnZ(-s * 6 * RAD)), turnX(-0.06))));
        if (q[3] < 0) q = [-q[0], -q[1], -q[2], -q[3]];
        turns.push(q);
        row.push(...q.slice(0, 3).map((v) => Math.round(v * TURN)));
      }
      for (const side of [0, 1]) if (down[c]![side]![i]) high.push(jointAt(turns, [0, (hips[1] - floors[c]!) * scale, 0], side ? BONE.rightToes : BONE.leftToes)[1] - REFERENCE_JOINTS[BONE.leftToes]![1]);
      if (row.length !== WIDTH || row.some((v) => Math.abs(v) > 32767 || Number.isNaN(v))) throw new Error(`${name} ${i}: ${row.length} ${Math.max(...row.map(Math.abs))}`);
      rows.push(row);
      // Where the parts of each sole are (a heel, a ball, the toes' tip), the hips' height still theirs.
      const spin = turnY(heading[i]!);
      const root: V3 = [x[i]!, 0, z[i]!];
      soles.push(['left', 'right'].map((s) => {
        const at = (b: 'Foot' | 'Toes') => add(root, turn(spin, jointAt(turns, [off[0], (hips[1] - floors[c]!) * scale, off[2]], BONE[`${s}${b}` as 'leftFoot'])));
        const on = (b: 'Foot' | 'Toes', p: V3) => add(at(b), turn(spin, turn(turns[KEPT.indexOf(`${s}${b}` as 'leftFoot')]!, p)));
        return [on('Foot', [0, -BODY.ankle, -BODY.heel]), on('Foot', [0, -BODY.ankle, BODY.ball]), on('Toes', [0, -0.02, BODY.toe - BODY.ball])];
      }));
    }
    // (His ankles and boots are not theirs: his hips as high as puts his soles on the ground.)
    const lower = part(high, 0.6);
    const over = Math.round(lower * 3000);
    // A foot is down while a part of its sole is near the ground and hardly moves over it.
    const feet = [0, 1].map((side) => {
      const raw = soles.map((_, i) => [0, 1, 2].some((p) => {
        const [a, b] = [Math.max(0, i - 1), Math.min(soles.length - 1, i + 1)];
        const [from, to] = [soles[a]![side]![p]!, soles[b]![side]![p]!];
        return soles[i]![side]![p]![1] - lower < 0.03 && (Math.hypot(to[0] - from[0], to[2] - from[2]) * RATE) / (b - a) < 0.85;
      }));
      // (Neither a blink of it nor a gap.)
      return raw.map((v, i) => (raw[i - 1] === raw[i + 1] && raw[i - 1] !== undefined ? raw[i - 1]! : v));
    });
    rows.forEach((row, i) => (row[6] = (feet[0]![i] ? 1 : 0) + (feet[1]![i] ? 2 : 0)));
    const share = (f: boolean[]) => ((f.filter(Boolean).length / f.length) * 100).toFixed(0);
    console.log(name, 'feet down', feet.map(share).join(' '), '% of the time');
    for (const row of rows) row[3] = row[3]! - over;
    if (him) onHisFeet(name, rows);
    // (Running, his elbows bent: walking, they hang clear of him.)
    if (his && !name.startsWith('B')) clearOfHim(name, rows);
    for (const row of rows) out.push(...row);
    head.clips.push({ name, from, count: out.length / WIDTH - from });
    if (his) strides(name, rows);
  }
  console.log(subject, files.length, 'recordings, scale', scale.toFixed(3), 'boots lie', lies.flat().map((l) => (l / RAD).toFixed(0)).join(' '), 'floors', part(floors, 0).toFixed(3), part(floors, 1).toFixed(3));
}
for (const { at: speed, short = 1, upright = 0, sprint = false } of his ? SPEEDS : []) {
  const best = found.filter((f) => Math.abs(f.speed - speed) < 0.05 * speed).sort((a, b) => a.off - b.off)[0];
  if (!best) throw new Error(`no stride at ${speed}`);
  const made = rounded(best);
  const [rows, long] = sprint ? [sprinting(made.rows), SPRINT.long] : [short < 1 ? shortened(made.rows, short) : made.rows, made.long * short];
  for (const r of rows)
    for (const [b, k] of [['spine', 0.5], ['chest', 1], ['upperChest', 1]] as const) {
      const o = 7 + KEPT.indexOf(b) * 3;
      const [x, y, z] = [0, 1, 2].map((j) => r[o + j]! / TURN) as [number, number, number];
      const q = normal(times(turnX(-k * upright * RAD), [x, y, z, Math.sqrt(Math.max(0, 1 - x * x - y * y - z * z))]));
      (q[3] < 0 ? q.map((v) => -v) : q).slice(0, 3).forEach((v, j) => (r[o + j] = Math.round(v * TURN)));
    }
  // (The ground is not quite level all along a recording: on his feet here.)
  if (!sprint) onHisFeet(best.name, rows);
  if (!best.name.startsWith('B')) clearOfHim(best.name, rows);
  head.clips.push({ name: `${best.name}@${((long * RATE) / rows.length).toFixed(2)}`, from: out.length / WIDTH, count: rows.length, loop: long });
  for (const row of rows) out.push(...row);
  console.log('round and round', best.name, best.speed.toFixed(2), 'm/s', rows.length, 'moments, off by', best.off.toFixed(2));
}
const text = new TextEncoder().encode(JSON.stringify(head));
const pad = (4 - (text.length % 4)) % 4;
const file = Buffer.concat([Buffer.from(new Uint32Array([text.length + pad]).buffer), Buffer.from(text), Buffer.alloc(pad, 32), Buffer.from(new Int16Array(out).buffer)]);
const sent = writePacked(`src/assets/characters/${his ? 'motion-man' : 'motion'}.pack`, file, [{ at: 4 + text.length + pad, rows: out.length / WIDTH, width: WIDTH, bytes: 2, moves: true }]);
console.log(head.clips.length, 'clips,', out.length / WIDTH, 'moments,', Math.round(sent / 1024), 'KB');
