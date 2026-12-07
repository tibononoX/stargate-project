// Writes the recorded motion the characters walk and run by (src/assets/characters/motion.bin, read by lib/character/anim/motion.ts),
// from Carnegie Mellon's Motion Capture Database (http://mocap.cs.cmu.edu: "free for all uses"; its files are not kept
// here). From web/: npx tsx scripts/motion.ts <folder with 16.asf, 16_08.amc...>
// Every recording put on our skeleton (rig/skeleton.ts: standing straight, arms down), 30 moments a second.
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { RAD, arc, normal, times, turn, turnTo, turnX, turnY, turnZ, undo, unit, add, sub, length, type Quat, type V3 } from '../src/lib/character/rig/math.ts';
import { KEPT, WIDTH, jointAt, type MotionHead } from '../src/lib/character/anim/motion.ts';
import { BONE, REFERENCE_JOINTS } from '../src/lib/character/rig/skeleton.ts';

const folder = process.argv[2]!;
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
/** Our man's thigh and shin, m. */
const LEG = 0.855;

const head: MotionHead = { rate: RATE, clips: [] };
const out: number[] = [];
for (const subject of ['16', '127', '09']) {
  const sk = skeleton(`${folder}/${subject}.asf`);
  const files = readdirSync(folder).filter((f) => f.startsWith(`${subject}_`) && f.endsWith('.amc')).sort();
  const scale = LEG / (sk.bones.get('lfemur')!.long + sk.bones.get('ltibia')!.long);
  const clips = files.map((f) => ({ name: f.replace('.amc', ''), all: moments(`${folder}/${f}`, sk) }));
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
  const lies = ['l', 'r'].map((s, side) => {
    const pitch: number[] = [];
    clips.forEach(({ all }, c) => all.forEach((m, i) => {
      const t = down[c]![side]!;
      // (The middle of its time on the ground: flat.)
      if (!t[i] || !t[i - 8] || !t[i + 8]) return;
      const z = turn(m.turns.get(`${s}foot`)!, [0, 0, 1]);
      pitch.push(Math.atan2(z[1], Math.hypot(z[0], z[2])));
    }));
    return part(pitch, 0.6);
  });
  // (Their markers sit at an angle on their heads: he looks ahead, his neck a little forward, as they did on the whole.)
  const looks = Object.fromEntries(([['neck', -8], ['head', -3]] as const).map(([b, up]) => {
    const pitch = clips.flatMap(({ all }) => all.map((m) => { const z = turn(m.turns.get(theirs(b))!, [0, 0, 1]); return Math.atan2(z[1], Math.hypot(z[0], z[2])); }));
    return [b, part(pitch, 0.5) - up * RAD];
  }));
  for (const [c, { name, all }] of clips.entries()) {
    const [x, z] = [0, 2].map((k) => smoothed(all.map((m) => m.ends.get('root')![k]! * scale), 0.12)) as [number[], number[]];
    const yaw: number[] = [];
    for (const m of all) {
      const ahead = turn(m.turns.get('root')!, [0, 0, 1]);
      const now = Math.atan2(ahead[0], ahead[2]);
      yaw.push(yaw.length ? yaw.at(-1)! + turnTo(yaw.at(-1)!, now) : now);
    }
    const heading = smoothed(yaw, 0.14);
    const from = out.length / WIDTH;
    const rows: number[][] = [];
    const high: number[] = [];
    for (let i = 0; i < all.length; i += STEP) {
      const m = all[i]!;
      const back = turnY(-heading[i]!);
      const hips = m.ends.get('root')!;
      const off = turn(back, [hips[0] * scale - x[i]!, 0, hips[2] * scale - z[i]!]);
      const turns: Quat[] = [];
      const row = [x[i]! - x[0]!, z[i]! - z[0]!, heading[i]! / 4, (hips[1] - floors[c]!) * scale, off[0], off[2]].map((v) => Math.round(v * 3000));
      row.push((down[c]![0]![i] ? 1 : 0) + (down[c]![1]![i] ? 2 : 0));
      for (const ours of KEPT) {
        const their = theirs(ours);
        const bone = sk.bones.get(their)!;
        const limb = /Arm|Leg/.test(ours) || /Hand/.test(ours);
        const lie: Quat = limb ? arc([0, -1, 0], bone.dir) : /Foot|Toes/.test(ours) ? turnX(lies[ours.startsWith('left') ? 0 : 1]!) : turnX(looks[ours] ?? 0);
        let q = normal(times(back, times(m.turns.get(their)!, lie)));
        if (q[3] < 0) q = [-q[0], -q[1], -q[2], -q[3]];
        turns.push(q);
        row.push(...q.slice(0, 3).map((v) => Math.round(v * 32767)));
      }
      for (const side of [0, 1]) if (down[c]![side]![i]) high.push(jointAt(turns, [0, (hips[1] - floors[c]!) * scale, 0], side ? BONE.rightToes : BONE.leftToes)[1] - REFERENCE_JOINTS[BONE.leftToes]![1]);
      if (row.length !== WIDTH || row.some((v) => Math.abs(v) > 32767 || Number.isNaN(v))) throw new Error(`${name} ${i}: ${row.length} ${Math.max(...row.map(Math.abs))}`);
      rows.push(row);
    }
    // (His ankles and boots are not theirs: his hips as high as puts his soles on the ground.)
    const over = Math.round(part(high, 0.6) * 3000);
    for (const row of rows) out.push(...row.map((v, k) => (k === 3 ? v - over : v)));
    head.clips.push({ name, from, count: out.length / WIDTH - from });
  }
  console.log(subject, files.length, 'recordings, scale', scale.toFixed(3), 'boots lie', lies.map((l) => (l / RAD).toFixed(0)).join(' '), 'floors', part(floors, 0).toFixed(3), part(floors, 1).toFixed(3));
}
const text = new TextEncoder().encode(JSON.stringify(head));
const pad = (4 - (text.length % 4)) % 4;
const file = Buffer.concat([Buffer.from(new Uint32Array([text.length + pad]).buffer), Buffer.from(text), Buffer.alloc(pad, 32), Buffer.from(new Int16Array(out).buffer)]);
writeFileSync('src/assets/characters/motion.bin', file);
console.log(head.clips.length, 'clips,', out.length / WIDTH, 'moments,', Math.round(file.length / 1024), 'KB');
