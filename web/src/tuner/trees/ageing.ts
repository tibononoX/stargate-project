// A grown tree past its prime (the owner, 2026-12-16: "a fourth age: Ancient, so that we can sparingly have very old trees that are bigger", "a fifth one: Dead"): a skeleton
// (growth.ts) with what age takes from it. An ancient one has lost a few of its great boughs, broken off short, and bears dead bare wood at its top, its
// leaves under it, as old oaks draw in their crowns; a dead one has no leaves, and the longer it has been dead the less of it there is: its twigs first, its
// small boughs, its great ones broken, its top snapped, a pole in the end. Pure.
import { stream, type Joint, type Skeleton } from './growth.ts';

/** A grown tree's ages (the owner, 2026-12-16: "Add a step between young and grown": the half-grown; "And you can add an 'Ancient dead' too": `RELIC`),
 * and the numbers they go by. */
export const GROWN_AGES = ['Young', 'Half-grown', 'Grown', 'Old', 'Ancient', 'Dead', 'Ancient dead'] as const;
export const YOUNG = 0, HALF = 1, GROWN = 2, OLD = 3, ANCIENT = 4, DEAD = 5, RELIC = 6;
export const isDead = (age: number) => age === DEAD || age === RELIC;
/** Of a hundred ancient trees, so many stand dead (J). */
export const DIED = 0.25;
/** How wide a crown is at each age against the grown's (species.ts genesAt; a dead one's hardly counts, but round an ancient one the room it long kept is still there). */
export const CROWN_AT = [0.36, 0.64, 1, 1.32, 1.7, 0.3, 1] as const;

/** How many shoots' ends each joint bears. */
function endsOf(joints: readonly Joint[]): number[] {
  const ends = joints.map((j) => (j.main < 0 && !j.sides.length ? 1 : 0));
  for (let i = joints.length - 1; i > 0; i--) ends[joints[i]!.parent]! += ends[i]!;
  return ends;
}
/** Its joints without those `gone` and all they bore; `broke`: where a bough goes no further, its end splintered to a point. */
function without(joints: readonly Joint[], gone: ReadonlySet<number>, broke: ReadonlySet<number>): Joint[] {
  const off = joints.map(() => false), places = new Map<number, number>();
  joints.forEach((j, i) => {
    off[i] = gone.has(i) || (j.parent >= 0 && off[j.parent]!);
    if (!off[i]) places.set(i, places.size);
  });
  const out: Joint[] = [];
  joints.forEach((j, i) => {
    if (off[i]) return;
    const kept = { ...j, parent: j.parent < 0 ? -1 : places.get(j.parent)!, main: places.get(j.main) ?? -1, sides: j.sides.flatMap((s) => places.get(s) ?? []), far: 0 };
    if (broke.has(i)) Object.assign(kept, { broke: true, bare: true, r: 0.4 * j.r });
    out.push(kept);
  });
  // (A line whose end is gone goes on as the thickest shoot left there, or ends.)
  for (const j of out)
    if (j.main < 0 && j.sides.length) {
      j.main = j.sides.reduce((a, b) => (out[b]!.r > out[a]!.r ? b : a));
      j.sides = j.sides.filter((s) => s !== j.main);
    }
  for (let i = out.length - 1; i > 0; i--) out[out[i]!.parent]!.far = Math.max(out[out[i]!.parent]!.far, out[i]!.far + 1);
  // (The stub of a broken bough is bare as far as the next that lives.)
  out.forEach((j, i) => {
    if (!j.broke) return;
    for (let k = out[i]!.parent; k > 0 && !out[k]!.sides.length; k = out[k]!.parent) out[k]!.bare = true;
  });
  return out;
}
const standing = (t: Skeleton, joints: Joint[]): Skeleton => ({ ...t, joints, top: joints.reduce((s, j) => Math.max(s, j.p[1]), 0), ends: joints.filter((j) => j.main < 0).length });

/** How much of an ancient crown is dead wood. */
const DEADWOOD = 0.14;
function ancient(t: Skeleton, r: () => number): Skeleton {
  const { joints } = t, ends = endsOf(joints), all = ends[0]!;
  const [gone, broke] = [new Set<number>(), new Set<number>()];
  // One to three great boughs, each 3 to 12 % of its crown, broken two to four joints out.
  const great = joints.flatMap((j, i) => (j.parent >= 0 && joints[j.parent]!.main !== i && j.order === 1 && ends[i]! > 0.03 * all && ends[i]! < 0.12 * all && j.p[1] < 0.75 * t.top ? [i] : []));
  for (let n = 1 + Math.floor(3 * r()); n > 0 && great.length; n--) {
    let at = great.splice(Math.floor(r() * great.length), 1)[0]!;
    for (let k = 1 + Math.floor(3 * r()); k > 0 && joints[at]!.main >= 0; k--) at = joints[at]!.main;
    if (joints[at]!.main < 0) continue;
    gone.add(joints[at]!.main);
    for (const s of joints[at]!.sides) gone.add(s);
    broke.add(at);
  }
  const left = without(joints, gone, broke), bears = endsOf(left);
  // Its highest boughs dead, some at a time, till enough of it is; most of their twigs gone.
  const high = left.flatMap((j, i) => (j.parent >= 0 && left[j.parent]!.main !== i && j.p[1] > 0.68 * t.top && bears[i]! >= 2 && bears[i]! < 0.06 * all ? [i] : [])).sort((a, b) => left[b]!.p[1] * (1 + 0.3 * r()) - left[a]!.p[1]);
  let some = 0;
  for (const i of high) {
    if (some > DEADWOOD * all) break;
    if (left[i]!.bare) continue;
    some += bears[i]!;
    const on = [i];
    for (let j = on.pop(); j !== undefined; j = on.pop()) {
      left[j]!.bare = true;
      on.push(...left[j]!.sides, ...(left[j]!.main >= 0 ? [left[j]!.main] : []));
    }
  }
  const twigs = new Set(left.flatMap((j, i) => (j.bare && !j.broke && j.far < 2 && r() < 0.6 ? [i] : [])));
  const old = without(left, twigs, new Set()), foot = old[0]!.r;
  // (Its stem has thickened for centuries; its last shoots are as thin as any tree's.)
  for (const j of old) j.r = Math.max(0.006, j.r * (0.3 + 0.7 * (j.r / foot) ** 0.45));
  return standing(t, old);
}

function dead(t: Skeleton, r: () => number): Skeleton {
  const { joints } = t, ends = endsOf(joints);
  const [gone, broke] = [new Set<number>(), new Set<number>()];
  const cut = (at: number) => {
    if (joints[at]!.main < 0) return;
    gone.add(joints[at]!.main);
    for (const s of joints[at]!.sides) gone.add(s);
    broke.add(at);
  };
  // How long it has been dead, 0 to 1.
  const long = r(), by = (soon: number, late: number) => soon + (late - soon) * long;
  // Its stem snapped, the lower the longer it stands.
  if (r() < by(0, 1.1)) {
    const high = (by(0.95, 0.45) + 0.12 * r()) * t.top;
    let at = 0;
    while (joints[at]!.main >= 0 && joints[at]!.p[1] < high) at = joints[at]!.main;
    cut(at);
  }
  // Its boughs: the small ones go first, the great ones break.
  joints.forEach((j, i) => {
    if (j.parent < 0 || joints[j.parent]!.main === i) return;
    const bears = ends[i]!;
    if (r() < (bears < 4 ? by(0.2, 0.95) : by(0.03, 0.5))) return void gone.add(i);
    if (bears >= 4 && r() < by(0.15, 0.8)) {
      let at = i;
      for (let k = 1 + Math.floor(5 * r()); k > 0 && joints[at]!.main >= 0; k--) at = joints[at]!.main;
      cut(at);
    }
  });
  const left = without(joints, gone, broke);
  const twigs = new Set(left.flatMap((j, i) => (i && !j.broke && j.far < 2 && r() < by(0.25, 1) ? [i] : [])));
  const last = without(left, twigs, new Set());
  for (const j of last) j.bare = true;
  return standing(t, last);
}

/** A skeleton as its age has left it: the others as they grew. */
export const agedBy = (t: Skeleton, age: number, seed: number): Skeleton => (age === ANCIENT ? ancient(t, stream(seed, 51)) : age === DEAD ? dead(t, stream(seed, 52)) : age === RELIC ? dead(ancient(t, stream(seed, 51)), stream(seed, 53)) : t);
