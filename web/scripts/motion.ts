// Writes the recorded motion the characters walk and run by (src/assets/characters/motion.pack, read by lib/character/anim/motion.ts),
// from Carnegie Mellon's Motion Capture Database (http://mocap.cs.cmu.edu: "free for all uses"; its files are not kept
// here). From web/: npx tsx scripts/motion.ts <folder with 16.asf, 16_08.amc...>
// Every recording put on our skeleton (rig/skeleton.ts: standing straight, arms down), 30 moments a second.
import { readFileSync, readdirSync } from 'node:fs';
import { RAD, arc, cross, dot, facing, normal, times, turn, turnTo, turnX, turnY, turnZ, undo, unit, add, scale as scaled, sub, length, type Quat, type V3 } from '../src/lib/character/rig/math.ts';
import { BODY } from '../src/lib/character/anim/feet.ts';
import { KEPT, TURN, WIDTH, jointAt, type MotionHead } from '../src/lib/character/anim/motion.ts';
import { BONE, REFERENCE_JOINTS } from '../src/lib/character/rig/skeleton.ts';
import { writePacked } from './pack.ts';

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
/** How far each bone of his trunk leans ahead at a speed, degrees (under 0: ahead). */
const LEANS: Record<string, (speed: number) => number> = { hips: (v) => -v, spine: (v) => -2 - 2 * v, chest: (v) => -3 - 2 * v, upperChest: (v) => -2 - 2 * v, neck: () => -8, head: () => -3 };
/** How far out his arms hang on the whole, at a speed: he wears a vest they did not. */
const ARMS_OUT = (v: number) => (8 + 1.5 * v) * RAD;
/** A foot's turn that undoes how its bone lies: tipped ahead, then to its side. */
const layFlat = ([ahead, aside]: readonly [number, number]): Quat => undo(times(turnX(-ahead), turnZ(aside)));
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
  const straight = Object.fromEntries(Object.entries(LEANS).map(([b, lean]) => {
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
      const arms = [0, 1].map((side) => {
        const [a, f] = ['humerus', 'radius'].map((b) => {
          const their = `${side ? 'r' : 'l'}${b}`;
          return turn(turnZ((side ? -1 : 1) * armsOut[side]!), turn(times(back, m.turns.get(their)!), sk.bones.get(their)!.dir));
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
    for (const row of rows) out.push(...row.map((v, k) => (k === 3 ? v - over : v)));
    head.clips.push({ name, from, count: out.length / WIDTH - from });
  }
  console.log(subject, files.length, 'recordings, scale', scale.toFixed(3), 'boots lie', lies.flat().map((l) => (l / RAD).toFixed(0)).join(' '), 'floors', part(floors, 0).toFixed(3), part(floors, 1).toFixed(3));
}
const text = new TextEncoder().encode(JSON.stringify(head));
const pad = (4 - (text.length % 4)) % 4;
const file = Buffer.concat([Buffer.from(new Uint32Array([text.length + pad]).buffer), Buffer.from(text), Buffer.alloc(pad, 32), Buffer.from(new Int16Array(out).buffer)]);
const sent = writePacked('src/assets/characters/motion.pack', file, [{ at: 4 + text.length + pad, rows: out.length / WIDTH, width: WIDTH, bytes: 2, moves: true }]);
console.log(head.clips.length, 'clips,', out.length / WIDTH, 'moments,', Math.round(sent / 1024), 'KB');
