// The relief's own rules, asked by themselves: at points some 30 km round a place of the world, the hills and the mountains there, and the craters.
import { seededRandom } from '@stargate/shared';
import { RADIUS } from '../../../../web/src/tuner/camera/globe.ts';
import { craters } from '../../../../web/src/tuner/camera/land.ts';
import { SEED } from '../../../../web/src/tuner/camera/planet.ts';
import { cellsOf, cratersAt, formedBy, heldRelief, hilled, LATTICES, pointOf, type V3 } from '../../../../web/src/tuner/camera/relief.ts';
import { laidOut, worldNumbers } from '../../../../web/src/tuner/camera/worldBlock.ts';
import type { Out } from './out.ts';

/** `points`: from the eye, m (3); its up (3); its country's height and cut (2); over its sea, m; its mean warmth, its rain, its term; seen over, m. */
export function rules(out: Out, many: number): void {
  out.raw(`rules/${SEED}/world`, new Uint8Array(laidOut(worldNumbers())));
  const rand = seededRandom(SEED, 23);
  const eyeWay = unit([rand() - 0.5, rand() - 0.5, rand() - 0.5]);
  const eye = pointOf(eyeWay, RADIUS);
  const [cell, within] = [new Int32Array(3 * LATTICES.length), new Float32Array(3 * LATTICES.length)];
  cellsOf(eye, cell, within);
  out.raw(`rules/${SEED}/cell`, cell);
  out.raw(`rules/${SEED}/within`, within);
  const points = new Float32Array(many * 13);
  const answers = new Float64Array(many * 2);
  for (let k = 0; k < many; k++) {
    const up = unit(eyeWay.map((v) => v + ((rand() - 0.5) * 60_000) / RADIUS) as unknown as V3);
    const at = pointOf(up, RADIUS);
    const [high, cut] = [clamp(1.4 * rand() - 0.2), clamp(1.6 * rand() - 0.6)];
    const [over, mean, rain, term, px] = [4500 * rand() - 500, 40 * rand() - 10, 3 * rand(), 0.5 * rand(), [0.5, 5, 50, 500][k % 4]!].map(Math.fround) as [number, number, number, number, number];
    points.set([at[0] - eye[0], at[1] - eye[1], at[2] - eye[2], ...up, high, cut, over, mean, rain, term, px], 13 * k);
    // (As it is given, no finer: both are asked the very same thing.)
    const p = points.subarray(13 * k, 13 * k + 13);
    const q: V3 = [eye[0] + p[0]!, eye[1] + p[1]!, eye[2] + p[2]!];
    const g = [0, 0, 0, 0, 0, 0];
    answers[2 * k] = hilled(over) * heldRelief(q, p[6]!, p[7]!, px, 3 * px, g, formedBy(mean, rain, term));
    answers[2 * k + 1] = cratersAt(q, [p[3]!, p[4]!, p[5]!], over, px, craters.world);
  }
  out.raw(`rules/${SEED}/points`, points);
  out.raw(`rules/${SEED}/answers`, answers);
}

const clamp = (v: number) => Math.fround(Math.min(1, Math.max(0, v)));
function unit(v: V3): V3 {
  const l = Math.hypot(...v);
  return [v[0] / l, v[1] / l, v[2] / l];
}
