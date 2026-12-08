// A man's recordings (Ohio State University's ACCAD, "Open Motion Project", CC BY 3.0: accad.osu.edu, Male2_bvh.zip; not kept here) as scripts/motion.ts
// reads Carnegie Mellon's: each bone's turn and end, 120 moments a second. His bones' own axes lie any way: each turn is from how it lies as he stands still
// (Male2_A1_Stand), where our skeleton stands straight; his limbs point where his joints are. (His knees' joints lie ahead of where they are: standing straight, his legs were bent 13 degrees. They are as straight as he holds them.)
import { readFileSync } from 'node:fs';
import { RAD, arc, blend, times, turn, turnX, turnY, turnZ, undo, unit, add, sub, length, normal, scale, type Quat, type V3 } from '../src/lib/character/rig/math.ts';
import { limb } from '../src/lib/character/rig/pose.ts';

type Joint = { name: string; parent: number; off: V3; channels: string[] };
type Frame = { q: Quat[]; p: V3[] };
function read(file: string): { joints: Joint[]; frames: Frame[]; dt: number } {
  const rows = readFileSync(file, 'utf8').replaceAll('\r', '').split('\n').map((l) => l.trim().split(/\s+/));
  const joints: Joint[] = [];
  const open: number[] = [];
  let [i, end] = [0, false];
  for (; rows[i]![0] !== 'MOTION'; i++) {
    const [word, ...rest] = rows[i]!;
    if (word === 'ROOT' || word === 'JOINT') {
      joints.push({ name: rest[0]!, parent: open.at(-1) ?? -1, off: [0, 0, 0], channels: [] });
      open.push(joints.length - 1);
    } else if (word === 'End') end = true;
    else if (word === 'OFFSET' && !end) joints[open.at(-1)!]!.off = rest.map((v) => Number(v) / 100) as unknown as V3;
    else if (word === 'CHANNELS') joints[open.at(-1)!]!.channels = rest.slice(1);
    else if (word === '}') {
      if (end) end = false;
      else open.pop();
    }
  }
  const dt = Number(rows[i + 2]!.at(-1));
  const spins = { X: turnX, Y: turnY, Z: turnZ };
  const frames = rows.slice(i + 3).filter((r) => r.length > 10).map((r): Frame => {
    const [q, p]: [Quat[], V3[]] = [[], []];
    let c = 0;
    joints.forEach((j, k) => {
      let own: Quat = [0, 0, 0, 1];
      const at = [...j.off] as [number, number, number];
      for (const ch of j.channels) {
        const v = Number(r[c++]);
        const axis = ch[0] as 'X' | 'Y' | 'Z';
        if (ch.endsWith('position')) at['XYZ'.indexOf(axis)] = v / 100;
        else own = times(own, spins[axis](v * RAD));
      }
      q[k] = j.parent < 0 ? own : times(q[j.parent]!, own);
      p[k] = j.parent < 0 ? at : add(p[j.parent]!, turn(q[j.parent]!, at));
    });
    return { q, p };
  });
  return { joints, frames, dt };
}

/** Ours for each of his: the name the script knows a bone by, his joint, the one it points to. */
const LIMBS = [['femur', 'UpLeg', 'Leg'], ['tibia', 'Leg', 'Foot'], ['humerus', 'Arm', 'ForeArm'], ['radius', 'ForeArm', 'Hand'], ['hand', 'Hand', null], ['clavicle', 'Shoulder', null], ['foot', 'Foot', null], ['toes', 'ToeBase', null]] as const;
export type Recording = { turns: Map<string, Quat>; ends: Map<string, V3> };

export function performer(folder: string, name: string) {
  const stand = read(`${folder}/${name}_A1_Stand.bvh`);
  const at = (n: string) => stand.joints.findIndex((j) => j.name === n);
  const still = stand.frames[Math.floor(stand.frames.length / 2)]!;
  const hips = sub(still.p[at('LeftUpLeg')]!, still.p[at('RightUpLeg')]!);
  const faces = Math.atan2(-hips[2], hips[0]);
  /** What a joint's turn must be followed by for him to stand straight as he stands still. */
  const lies = (n: string, yaw = faces): Quat => times(undo(still.q[at(n)]!), turnY(yaw));
  const long = (a: string, b: string) => length(sub(still.p[at(a)]!, still.p[at(b)]!));
  const toed = (s: string) => {
    const way = sub(still.p[at(`${s}ToeBase`)]!, still.p[at(`${s}Foot`)]!);
    return Math.atan2(way[0], way[2]);
  };
  const straight = new Map<string, Quat>(['Hips', 'Spine', 'Spine1', 'Neck', 'Head'].map((n) => [n, lies(n)]));
  for (const s of ['Left', 'Right']) for (const [, joint] of LIMBS) straight.set(s + joint, lies(s + joint, joint === 'Foot' || joint === 'ToeBase' ? toed(s) : faces));
  /** His legs standing straight, and their two bones made to be as long as that together. */
  const leg = { Left: long('LeftUpLeg', 'LeftFoot'), Right: long('RightUpLeg', 'RightFoot') };
  const share = long('LeftUpLeg', 'LeftLeg') / (long('LeftUpLeg', 'LeftLeg') + long('LeftLeg', 'LeftFoot'));
  const take = (file: string): Recording[] => {
    const { joints, frames, dt } = read(`${folder}/${file}.bvh`);
    if (joints.some((j, i) => j.name !== stand.joints[i]!.name)) throw new Error(`${file}: another skeleton`);
    const out: Recording[] = [];
    for (let t = 0; t <= (frames.length - 1) * dt; t += 1 / 120) {
      const k = Math.min(frames.length - 2, Math.floor(t / dt));
      const u = t / dt - k;
      const [a, b] = [frames[k]!, frames[k + 1]!];
      const p = a.p.map((v, i) => add(v, sub(b.p[i]!, v), u));
      const of = (n: string) => normal(times(blend(a.q[at(n)]!, b.q[at(n)]!, u), straight.get(n)!));
      const [hip, low, high] = [of('Hips'), of('Spine'), of('Spine1')];
      const turns = new Map<string, Quat>([['root', hip], ['lowerback', blend(hip, low, 0.6)], ['upperback', blend(low, high, 0.4)], ['thorax', high], ['lowerneck', of('Neck')], ['head', of('Head')]]);
      const ends = new Map<string, V3>([['root', p[0]!]]);
      for (const s of ['Left', 'Right'] as const) {
        const l = s[0]!.toLowerCase();
        const [hipAt, kneeAt, ankleAt] = ['UpLeg', 'Leg', 'Foot'].map((n) => p[at(s + n)]!) as [V3, V3, V3];
        const all = leg[s] * 1.0015;
        p[at(`${s}Leg`)] = add(hipAt, turn(limb(hipAt, ankleAt, all * share, all * (1 - share), sub(kneeAt, scale(add(hipAt, ankleAt), 0.5)), false).upper, [0, -1, 0]), all * share);
        for (const [bone, joint, to] of LIMBS) {
          let q = of(s + joint);
          if (to) q = normal(times(arc(turn(q, [0, -1, 0]), unit(sub(p[at(s + to)]!, p[at(s + joint)]!))), q));
          turns.set(l + bone, q);
        }
        ends.set(`${l}hipjoint`, p[at(`${s}UpLeg`)]!).set(`${l}foot`, p[at(`${s}ToeBase`)]!);
      }
      out.push({ turns, ends });
    }
    return out;
  };
  const dir: V3 = [0, -1, 0];
  const bones = new Map([['lfemur', leg.Left * share], ['ltibia', leg.Left * (1 - share)], ...['l', 'r'].flatMap((s) => LIMBS.map(([b]) => [s + b, 0] as [string, number]))].reverse().map(([n, l]) => [n, { dir, long: l }] as [string, { dir: V3; long: number }]));
  for (const b of ['root', 'lowerback', 'upperback', 'thorax', 'lowerneck', 'head']) bones.set(b, { dir, long: 0 });
  return { bones, take };
}
