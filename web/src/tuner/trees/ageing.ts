// A grown tree past its prime (the owner, 2026-12-16: "a fourth age: Ancient, so that we can sparingly have very old trees that are bigger", "a fifth one: Dead"): a skeleton
// (growth.ts) with what age takes from it. An ancient one has lost a few of its great boughs, broken off short, and bears dead bare wood at its top, its
// leaves under it, as old oaks draw in their crowns; a dead one has no leaves, and the longer it has been dead the less of it there is: its twigs first, its
// small boughs, its great ones broken; then its trunk goes (the owner, the same day: "make the dead trunk cut/split/fallen"): snapped, its top lying by it or hanging
// from the break, split down the middle, or fallen whole, its roots in the air; a stump in the end. Never a thin shoot standing on a thick broken trunk. Pure.
import { cutter, type Cut } from './breaks.ts';
import { add, cross, dot, mul, rot, stream, sub, unit, type Joint, type Skeleton, type V3 } from './growth.ts';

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
/** Wood so thick against its foot is torn across where it breaks; thinner, it is snapped short. */
const THICK = 0.3;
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
    // (A thick one is torn across, breaks.ts; a thin one snapped short, a blunt end no longer than it is thick: never a spike.)
    if (broke.has(i)) {
      const on = joints[j.parent], r = on?.r ?? 0, thick = Math.max(j.r, 0.8 * r) >= THICK * joints[0]!.r || !on;
      Object.assign(kept, { broke: true, bare: true }, thick ? { r: Math.max(j.r, 0.87 * r) } : { r: 0.3 * r, p: add(on.p, mul(sub(j.p, on.p), Math.min(1, (1.6 * r) / (Math.hypot(...sub(j.p, on.p)) || 1)))) });
    }
    out.push(kept);
  });
  // (A line whose end is gone goes on as the thickest shoot left there, if it is near as thick as it.)
  for (const j of out)
    if (j.main < 0 && j.sides.length) {
      const next = j.sides.reduce((a, b) => (out[b]!.r > out[a]!.r ? b : a));
      if (j.broke || out[next]!.r < 0.5 * j.r) continue;
      j.main = next;
      j.sides = j.sides.filter((s) => s !== j.main);
    }
  for (let i = out.length - 1; i > 0; i--) {
    const on = out[out[i]!.parent];
    if (on) on.far = Math.max(on.far, out[i]!.far + 1);
  }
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

/** Wood so thick, m from its middle, may bear a young tree. */
const WIDE = 0.2;
/** How a dead tree stands, or lies. */
export type Fate = 'whole' | 'snapped' | 'hanging' | 'split' | 'fallen' | 'stump';
/** Its fate, by how long it has been dead (0 to 1) and a draw: the freshest stand whole, the oldest are stumps. */
export function fateOf(long: number, u: number): Fate {
  if (long < 0.22) return 'whole';
  if (long > 0.88) return 'stump';
  return u < 0.34 ? 'snapped' : u < 0.48 ? 'hanging' : u < 0.66 ? 'split' : 'fallen';
}
/** The joints from one on, as a skeleton of their own (its own the first), and the rest without them. */
function parted(joints: readonly Joint[], from: number): { left: Joint[]; off: Joint[] } {
  const mine = joints.map(() => false);
  joints.forEach((j, i) => (mine[i] = i === from || (j.parent >= 0 && mine[j.parent]!)));
  const others = new Set(joints.flatMap((_, i) => (mine[i] ? [i] : [])));
  const places = new Map([...others].map((i, k) => [i, k]));
  const off = [...others].map((i): Joint => {
    const j = joints[i]!;
    return { ...j, parent: i === from ? -1 : places.get(j.parent)!, main: places.get(j.main) ?? -1, sides: j.sides.flatMap((s) => places.get(s) ?? []) };
  });
  return { left: without(joints, others, new Set([joints[from]!.parent])), off };
}
/** Joints carried: each as `to` puts it; what would be under the ground gone, with all it bore. */
function carried(joints: readonly Joint[], to: (p: V3) => V3): Joint[] {
  const put = joints.map((j) => ({ ...j, p: to(j.p) })), stem = new Set(trunkOf(joints)), low = new Set(put.flatMap((j, i) => (!stem.has(i) && j.p[1] < 0.02 ? [i] : [])));
  return low.size ? without(put, low, new Set()) : put;
}
/** Two skeletons as one, the second with its own foot. */
const both = (a: readonly Joint[], b: readonly Joint[]): Joint[] => [...a, ...b.map((j) => ({ ...j, parent: j.parent < 0 ? -1 : j.parent + a.length, main: j.main < 0 ? -1 : j.main + a.length, sides: j.sides.map((s) => s + a.length) }))];
/** The joints of its trunk, from its foot up. */
function trunkOf(joints: readonly Joint[], from = 0): number[] {
  const line = [from];
  while (joints[line.at(-1)!]!.main >= 0) line.push(joints[line.at(-1)!]!.main);
  return line;
}
/** A trunk laid down: from where its thick end is, along `flat`, resting on the ground or falling to it. */
function laid(joints: readonly Joint[], from: V3, flat: V3, long: number): Joint[] {
  const line = trunkOf(joints), cutAt = line.find((i) => Math.hypot(...sub(joints[i]!.p, joints[0]!.p)) > long);
  const some = cutAt === undefined || joints[cutAt]!.main < 0 ? joints : without(joints, new Set([joints[cutAt]!.main, ...joints[cutAt]!.sides]), new Set([cutAt]));
  const end = some[trunkOf(some).at(-1)!]!, chord = sub(end.p, some[0]!.p), far = Math.hypot(...chord);
  // (Its thin end on the ground, its thick end where it was said to be.)
  const down = Math.asin(Math.max(-0.95, Math.min(0.95, (from[1] - 0.75 * end.r) / (far || 1)))), way = unit(add(mul(flat, Math.cos(down)), [0, -Math.sin(down), 0]));
  const was = unit(chord), axis = cross(was, way), turn = Math.atan2(Math.hypot(...axis), dot(was, way)), about = Math.hypot(...axis) > 1e-6 ? unit(axis) : ([1, 0, 0] as V3);
  const lain = some.map((j) => ({ ...j, p: add(from, rot(sub(j.p, some[0]!.p), about, turn)) }));
  // (Its trunk on the ground, never in it: lifted there with all it bears.)
  const stem = new Set(trunkOf(some)), lift: number[] = [];
  lain.forEach((j, i) => (lift[i] = stem.has(i) ? Math.max(0, 0.7 * j.r - j.p[1]) : lift[j.parent]!));
  return carried(lain.map((j, i) => ({ ...j, p: add(j.p, [0, lift[i]!, 0]) })), (p) => p);
}
/** Where its thick wood ends broken, for its surface to be cut there. */
function cutsOf(joints: readonly Joint[], seed: number): Cut[] {
  const foot = joints[0]!.r;
  return joints.flatMap((j, i) => {
    const out: Cut[] = [], way = (a: number, b: number) => unit(sub(joints[b]!.p, joints[a]!.p));
    if (j.main < 0 && j.broke && j.r >= THICK * foot && j.parent >= 0) out.push({ p: sub(j.p, mul(way(j.parent, i), 0.2 * j.r)), way: way(j.parent, i), r: j.r, seed: seed + i, rough: 1 });
    // (A log's thick end.)
    if (i && j.parent < 0 && j.main >= 0) out.push({ p: add(j.p, mul(way(i, j.main), 0.25 * j.r)), way: way(j.main, i), r: j.r, seed: seed + i, rough: 0.8 });
    return out;
  });
}

/** What a break would cut through beside it, gone whole with all it bears: half a bough would hang in the air. */
function clear(joints: Joint[], cuts: readonly Cut[]): Joint[] {
  const own = new Set(joints.flatMap((j, i) => (j.parent < 0 ? trunkOf(joints, i) : [])));
  const through = cuts.filter((c) => !c.across).map(cutter), gone = new Set(joints.flatMap((j, i) => (!own.has(i) && j.parent >= 0 && through.some(({ at }) => at(j.p) > -1.2 * j.r) ? [i] : [])));
  return gone.size ? without(joints, gone, new Set()) : joints;
}

function dead(t: Skeleton, r: () => number, seed: number): Skeleton {
  const { joints } = t, ends = endsOf(joints);
  const [gone, broke] = [new Set<number>(), new Set<number>()];
  const cut = (at: number) => {
    if (joints[at]!.main < 0) return;
    gone.add(joints[at]!.main);
    for (const s of joints[at]!.sides) gone.add(s);
    broke.add(at);
  };
  // How long it has been dead, 0 to 1; what has come of it.
  const long = r(), by = (soon: number, late: number) => soon + (late - soon) * long, fate = fateOf(long, r());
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
  const bared = without(joints, gone, broke);
  const twigs = new Set(bared.flatMap((j, i) => (i && !j.broke && j.far < 2 && r() < by(0.25, 1) ? [i] : [])));
  let last = without(bared, twigs, new Set()), lies: Skeleton['lies'], perch: V3 | undefined, end: V3 | undefined;
  // Where its trunk thins at once, all its great boughs gone: broken there, no whisker left standing on it.
  // (Not at the foot several trunks share: each is thinner than it.)
  const goesOn = (j: Joint) => [j.main, ...j.sides].reduce((s, k) => s + last[k]!.r ** 2.35, 0) ** (1 / 2.35);
  const thins = trunkOf(last).find((i) => i > 0 && last[i]!.main >= 0 && last[i]!.r > THICK * last[0]!.r && goesOn(last[i]!) < 0.6 * last[i]!.r);
  if (thins !== undefined) last = without(last, new Set([last[thins]!.main, ...last[thins]!.sides]), new Set([thins]));

  const trunk = trunkOf(last), foot = last[0]!.r, a = 6.28 * r(), flat: V3 = [Math.cos(a), 0, Math.sin(a)];
  /** The joint of its trunk nearest so high, never its first two or its last. */
  const high = (y: number) => trunk.slice(2, -2).reduce((s, i) => (Math.abs(last[i]!.p[1] - y) < Math.abs(last[s]!.p[1] - y) ? i : s), trunk[2] ?? 0);
  const cuts: Cut[] = [];
  if (trunk.length > 6 && fate !== 'whole') {
    if (fate === 'fallen') {
      // Over whole, its torn roots up; its top gone to pieces.
      const up = 1.15 * foot;
      last = laid(last, [0, up, 0], flat, (0.45 + 0.25 * r()) * t.top);
      lies = { at: [0, up, 0], up: unit(sub(last[last[0]!.main]!.p, last[0]!.p)) };
      cuts.push({ p: sub(lies.at, mul(lies.up, 0.3 * foot)), way: mul(lies.up, -1), r: 1.1 * foot, seed: seed + 7, rough: 0.45 });
      end = last[trunkOf(last).at(-1)!]!.p;
      const half = last[trunkOf(last)[Math.floor(trunkOf(last).length * (0.3 + 0.3 * r()))]!]!;
      if (half.r > WIDE) perch = [half.p[0], half.p[1] + 0.8 * half.r, half.p[2]];
    } else if (fate === 'split') {
      // Down its middle: one half goes on up, the other leans away, broken off short.
      const at = high((0.12 + 0.12 * r()) * t.top), p = last[at]!.p, side = cross([0, 1, 0], flat), lean = 0.16 + 0.1 * r();
      const { left, off } = parted(last, last[at]!.main), thin = off.map((j) => ({ ...j, r: 0.74 * j.r }));
      const halves = [1, -1].map((s) => {
        const line = trunkOf(thin), stop = line[Math.min(line.length - 1, Math.max(2, Math.round(line.length * (s > 0 ? 0.62 + 0.3 * r() : 0.22 + 0.16 * r()))))]!;
        const some = thin[stop]!.main < 0 ? thin : without(thin, new Set([thin[stop]!.main, ...thin[stop]!.sides]), new Set([stop]));
        const own = s > 0 ? some : without(some, new Set(some.flatMap((j, i) => (i && j.order > 0 ? [i] : []))), new Set());
        return carried(own, (q) => add(p, rot(add(sub(q, p), mul(flat, 0.3 * last[at]!.r * s)), side, s * lean)));
      });
      // (The joint they part from, whole again: the end of what is left of its trunk.)
      const on = trunkOf(left).at(-1)!, whole = last[at]!.r, kept = left.map((j, i) => (i === on ? { ...j, p, r: whole, broke: false } : j));
      last = kept;
      for (const half of halves) {
        const from = last.length;
        last = both(last, half);
        last[from]!.parent = on;
        if (last[on]!.main < 0) last[on] = { ...last[on]!, main: from };
        else last[on] = { ...last[on]!, sides: [...last[on]!.sides, from] };
      }
      cuts.push({ p: sub(p, [0, 0.5 * foot, 0]), way: [0, 1, 0], r: whole, seed: seed + 7, rough: 1, across: flat, open: 0.8 * Math.tan(lean) });
    } else {
      // Broken across: its top by it, or hanging from the break to the ground; a stump's long rotted away.
      // (Too short to reach the ground from there, it fell.)
      const at = high((fate === 'stump' ? 0.05 + 0.12 * r() : fate === 'hanging' ? 0.16 + 0.16 * r() : 0.2 + 0.4 * r()) * t.top), { left, off } = parted(last, last[at]!.main), top = last[at]!;
      last = left;
      const reaches = Math.hypot(...sub(off[trunkOf(off).at(-1)!]!.p, off[0]!.p)) > 1.2 * top.p[1], hangs = fate === 'hanging' && reaches, fell = fate === 'snapped' || (fate === 'hanging' && !reaches);
      if (hangs) last = both(last, laid(off, add(top.p, mul(flat, 0.55 * top.r)), flat, 2.6 * top.p[1] + 1));
      if (fell) last = both(last, laid(off, add(mul(flat, 1.2 * foot + 0.4 + r()), add([0, 0.75 * off[0]!.r, 0], mul(cross([0, 1, 0], flat), (r() - 0.5) * 2 * foot))), flat, 0.34 * t.top));
      const log = last.findIndex((j, i) => i > 0 && j.parent < 0), line = log > 0 ? trunkOf(last, log) : [];
      if (line.length) end = last[line.at(-1)!]!.p;
      // (On its stump, low enough and wide enough to bear one; on a tall one's top, if it lies there.)
      const on = fell && line.length ? last[line[Math.floor(0.4 * line.length)]!]! : null;
      perch = top.p[1] < 2.6 && top.r > WIDE ? [top.p[0], top.p[1] - 0.1 * top.r, top.p[2]] : on && on.r > WIDE ? [on.p[0], on.p[1] + 0.8 * on.r, on.p[2]] : undefined;
    }
  }
  last = clear(last, [...cuts, ...cutsOf(last, seed)]);
  // (Its boughs gone, its wood does not thin at once where they left: so much a joint at most.)
  for (const j of last) {
    j.bare = true;
    const next = j.main >= 0 ? last[j.main]! : null;
    if (next) next.r = next.broke && j.r < THICK * foot ? 0.3 * j.r : Math.max(next.r, 0.87 * j.r);
  }
  return { ...standing(t, last), cuts: [...cuts, ...cutsOf(last, seed)], ...(lies ? { lies } : {}), ...(perch ? { perch } : {}), ...(end ? { end } : {}) };
}

/** A skeleton as its age has left it: the others as they grew. */
export function agedBy(t: Skeleton, age: number, seed: number): Skeleton {
  if (age === DEAD) return dead(t, stream(seed, 52), seed);
  if (age !== ANCIENT && age !== RELIC) return t;
  const old = ancient(t, stream(seed, 51));
  return age === RELIC ? dead(old, stream(seed, 53), seed) : { ...old, cuts: cutsOf(old.joints, seed) };
}
