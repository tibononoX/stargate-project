// The eye going round a model (ModelViewer.tsx): how far round it is, how high over it, how far off, what it looks at. In metres, y up, a model's
// front towards z. Pure.
import type { Eye } from '../../lib/character/ground.ts';
import type { Pose } from '../../lib/dhd/pose.ts';
import { poseFrom } from '../../lib/dhd/pose.ts';

type V3 = readonly [number, number, number];
export type Orbit = { round: number; lift: number; far: number; at: V3 };
export type Stage = { width: number; height: number };

const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const plus = (a: V3, b: V3, k: number): V3 => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
/** As high as the eye goes: straight over it, nearly. */
const STEEP = 1.55;

/** Where the eye is, and its ways: to its right, up, back from what it looks at. */
export function eyeOf({ round, lift, far, at }: Orbit): { eye: V3; right: V3; up: V3; back: V3 } {
  const [s, c, t, d] = [Math.sin(round), Math.cos(round), Math.sin(lift), Math.cos(lift)];
  const back: V3 = [s * d, t, c * d];
  return { eye: plus(at, back, far), right: [c, 0, -s], up: [-s * t, d, -c * t], back };
}

/** The line from the eye through a px of the stage: from where, which way. */
export function rayAt(o: Orbit, stage: Stage, x: number, y: number): { from: V3; way: V3 } {
  const { eye, right, up, back } = eyeOf(o);
  const way = plus(plus(plus([0, 0, 0], back, -focalOf(stage)), right, x - stage.width / 2), up, stage.height / 2 - y);
  return { from: eye, way: plus([0, 0, 0], way, 1 / Math.sqrt(dot(way, way))) };
}

/** How many px a metre is at one metre off. */
export const focalOf = ({ width, height }: Stage) => 1.45 * Math.min(height, width * 0.95);

/** Dragged so many px: as if a hand turned the model; the eye no lower than `low` (radians: what stands on the ground hides nothing under it). */
export const turned = (o: Orbit, dx: number, dy: number, low = -STEEP): Orbit => ({ ...o, round: o.round - dx * 0.007, lift: Math.min(STEEP, Math.max(low, o.lift + dy * 0.007)) });
/** So many times as far. */
export const nearer = (o: Orbit, by: number, [least, most]: readonly [number, number]): Orbit => ({ ...o, far: Math.min(most, Math.max(least, o.far * by)) });
/** Slid so many px aside, what is looked at staying under the hand. */
export function slid(o: Orbit, dx: number, dy: number, stage: Stage): Orbit {
  const { right, up } = eyeOf(o);
  const k = o.far / focalOf(stage);
  return { ...o, at: plus(plus(o.at, right, -dx * k), up, dy * k) };
}

/**
 * For what is drawn as the scene's eye sees it, level and straight ahead (lib/gl3d.ts): the same eye, and the model turned and moved before it
 * instead (`place`: a 4 by 3 matrix, by columns).
 */
export function before(o: Orbit, stage: Stage): { eye: Eye; place: number[] } {
  const { eye, right, up, back } = eyeOf(o);
  const place = [0, 1, 2].flatMap((i) => [right[i]!, up[i]!, back[i]!]);
  return { eye: { cx: stage.width / 2, horizon: stage.height / 2, focal: focalOf(stage), eye: dot(up, eye), distance: dot(back, eye) }, place: [...place, -dot(right, eye), 0, 0] };
}

/** A person's joints (rig/model.ts skinOf), as the model turned and moved by `place`. */
export function skinBefore(skin: Float32Array, m: readonly number[]): Float32Array {
  const out = new Float32Array(skin.length);
  for (let o = 0; o < skin.length; o += 12)
    for (let r = 0; r < 3; r++)
      for (let c = 0; c < 4; c++) out[o + r * 4 + c] = m[r]! * skin[o + c]! + m[3 + r]! * skin[o + 4 + c]! + m[6 + r]! * skin[o + 8 + c]! + (c === 3 ? m[9 + r]! : 0);
  return out;
}

/** For the DHD and the keyboard (lib/dhd/pose.ts); `frame`: an upright way in the model's own. */
export function poseOf(o: Orbit, stage: Stage, frame: (v: V3) => V3 = (v) => v): Pose {
  const { eye, right, up, back } = eyeOf(o);
  return poseFrom(frame(eye), frame(right), frame(up), frame([-back[0], -back[1], -back[2]]), stage.width / 2, stage.height / 2, focalOf(stage));
}

/** The way to a light so far round and so high, degrees; `by`: seen from there, it goes with the eye. */
export function lightFrom(round: number, up: number, by: Orbit | null): V3 {
  const a = (round * Math.PI) / 180 + (by?.round ?? 0);
  const h = (up * Math.PI) / 180;
  return [Math.sin(a) * Math.cos(h), Math.sin(h), Math.cos(a) * Math.cos(h)];
}
