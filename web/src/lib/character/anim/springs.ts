// What swings on a character (docs/CHARACTER_PLAN.md): his pack on its straps, her hair tied behind her, whatever a model says
// does (rig/model.ts `SpringLook`). Each is a weight held to its place, pulled along, slowed, blown by the wind. Pure.
import { NO_TURN, add, arc, clamp, dot, length, mix3, scale, sub, times, turn, undo, unit, type Quat, type V3 } from '../rig/math.ts';
import type { Model } from '../rig/model.ts';
import type { Posed } from '../rig/pose.ts';

/** Each spring's weight: where it is and how fast it goes, in the world; where its joint was. */
export type Swings = { ends: { at: V3; v: V3; root: V3 }[]; turns: Map<number, Quat>; calm: boolean };
const list = new WeakMap<Model, number[]>();
const springsOf = (model: Model) => {
  let l = list.get(model);
  if (!l) list.set(model, (l = model.nodes.flatMap((n, i) => (n.extra && 'spring' in n.extra ? [i] : []))));
  return l;
};
/** Further than this in one go, it was put somewhere else: it hangs. */
const PUT = 0.7;

/** Every spring of a model `dt` s later, its bones `pose`; `wind`: m/s, in the world. */
export function swung(model: Model, pose: Posed, was: Swings | null, dt: number, wind: { x: number; z: number } = { x: 0, z: 0 }): Swings {
  const springs = springsOf(model);
  const turns = new Map<number, Quat>();
  const own = new Map<number, { turn: Quat; at: V3 }>();
  let calm = true;
  const placed = (i: number): { turn: Quat; at: V3 } => {
    const had = own.get(i);
    if (had) return had;
    const n = model.nodes[i]!;
    const up = n.parent >= 0 ? placed(n.parent) : null;
    const made = n.by >= 0 ? { turn: times(pose.turns[n.by]!, undo(model.made[n.by]!)), at: pose.at[n.by]! } : up ? { turn: up.turn, at: add(up.at, turn(up.turn, sub(n.at, model.nodes[n.parent]!.at))) } : { turn: NO_TURN, at: n.at };
    own.set(i, made);
    return made;
  };
  const ends = springs.map((node, i) => {
    const n = model.nodes[node]!;
    const look = (n.extra as { spring: import('../rig/model.ts').SpringLook }).spring;
    const { turn: q, at } = placed(node);
    const rest = turn(q, look.end);
    const long = length(rest);
    const last = was?.ends[i];
    const home = add(at, rest);
    let p = last?.at ?? home;
    let v: V3 = last?.v ?? [0, 0, 0];
    if (!last || length(sub(p, home)) > PUT) {
      p = home;
      v = [0, 0, 0];
    } else if (dt > 0) {
      const steps = Math.ceil(dt * 120);
      const h = dt / steps;
      const blown = 0.5 * look.weight;
      for (let s = 0; s < steps; s++) {
        // (Its joint goes there step by step.)
        const root = mix3(last.root, at, (s + 1) / steps);
        const pull = scale(sub(add(root, rest), p), look.stiff);
        const a: V3 = [pull[0] + (wind.x - v[0]) * blown, pull[1] - 4 * look.weight, pull[2] + (wind.z - v[2]) * blown];
        v = scale(add(v, a, h), Math.exp(-look.slow * h));
        const next = add(p, v, h);
        // As far from its joint as it is long, and no further from its place than it goes.
        let way = unit(sub(next, root));
        const to = unit(rest);
        const angle = Math.acos(clamp(dot(way, to), -1, 1));
        if (angle > look.most) way = mix3(to, way, look.most / angle);
        const held = add(root, unit(way), long);
        v = scale(sub(held, p), 1 / h);
        p = held;
      }
      if (length(v) > 0.015) calm = false;
    }
    const swing = arc(unit(rest), unit(sub(p, at)));
    turns.set(node, swing);
    own.set(node, { turn: times(swing, q), at });
    return { at: p, v, root: at };
  });
  return { ends, turns, calm };
}
