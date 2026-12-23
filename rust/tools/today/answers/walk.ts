// Today's walking as Play in 3D calls it (camera/onFoot.ts `moved`), on a made-up ground: a slope with a ledge to bump onto, a post, a low beam to
// crouch under, a rock with an outline and a sloping top. What is asked changes every forty beats, by a seeded chance. `walked.jsonl`: the ground's
// numbers, then him every twenty beats.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { moved, type Ground3 } from '../../../../web/src/tuner/camera/onFoot.ts';
import { standing, type Input } from '../../../../web/src/lib/character/moves.ts';
import type { Solid } from '../../../../web/src/lib/character/ground.ts';
import type { Out } from './out.ts';

/** (Far from the 2D game's gate, as Play in 3D's own frame is: its ring and its screen meet nobody.) */
const FAR = 1000;
export function walk(out: Out): void {
  const put = out.lines('walked');
  const earth = (x: number, z: number) => 0.03 * x + 0.02 * (z - FAR) + (x > 6 ? 0.25 : 0);
  const rock: Solid = { x0: -4.2, x1: -1.8, z0: FAR + 3, z1: FAR + 5, top0: 1.2, top1: 1.2, poly: [-4, FAR + 3, -2, FAR + 3.2, -1.8, FAR + 5, -4.2, FAR + 4.8], surface: (x, z) => 0.6 + 0.3 * (x + 3) + 0 * z };
  const blocks: Solid[] = [
    { x0: 2, x1: 2.6, z0: FAR - 3, z1: FAR - 2.4, top0: 99, top1: 99 },
    { x0: -3, x1: 3, z0: FAR + 7, z1: FAR + 7.4, top0: 3, top1: 3, low: 1.5 },
    rock,
  ];
  const ground: Ground3 = {
    eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 }, footing: 'buried', raised: 0, view: { width: 2e6, height: 1e3 }, free: false,
    solids: [], blocks, cover: null, earth, back: () => 1, line: 0, drawn: () => -4, round: false, step: 0.3,
  };
  const random = seededRandom(99, 7);
  let m = standing({ x: 0, y: earth(0, FAR), z: FAR });
  let input: Input = { x: 0, z: 0, pace: 'run', jump: false, crouch: false };
  const asked: Input[] = [];
  for (let beat = 0; beat < 6000; beat++) {
    if (beat % 40 === 0) {
      // (Mostly towards the middle, so that he keeps meeting what stands there.)
      const [tx, tz] = [8 * random() - 4 - m.x, FAR + 10 * random() - 3 - m.z];
      const far = Math.hypot(tx, tz) || 1;
      const much = random() < 0.15 ? 0 : 0.3 + 0.7 * random();
      input = { x: (tx / far) * much, z: (tz / far) * much, pace: (['walk', 'run', 'sprint'] as const)[Math.floor(random() * 3)]!, jump: random() < 0.25, crouch: random() < 0.12 };
      asked.push(input);
    }
    m = moved(m, input, ground, 1 / 120, beat < 3000 ? 1 : 0.4, 'empty');
    if (beat % 20 === 19) put({ beat, x: m.x, y: m.y, z: m.z - FAR, vx: m.vx, vy: m.vy, vz: m.vz, facing: m.facing, grounded: m.grounded, crouched: m.crouched, landed: m.landed, wind: m.wind });
  }
  out.lines('walkAsked')({ asked });
}

// A rock as whoever walks meets it (camera/rockSolids.ts, thingsGlsl.ts `laidOf`): a made-up shape (a dome on the grid, one piece of six corners)
// lying on a slope in three ways (worn, the flat slab, a stone); `rocksMet.jsonl`: how it lies, its top over some places, its outline and box.
import { rockSolids, rockTopAt, roundSolid, type RockHere } from '../../../../web/src/tuner/camera/rockSolids.ts';
import { laidOf } from '../../../../web/src/tuner/camera/thingsGlsl.ts';
import { SHAPE_SIDE, type RockShape } from '../../../../web/src/tuner/rocks/make.ts';

export function rocksMet(out: Out): void {
  const put = out.lines('rocksMet');
  const half = 0.5;
  const heights = new Float32Array(SHAPE_SIDE * SHAPE_SIDE);
  for (let j = 0; j < SHAPE_SIDE; j++)
    for (let i = 0; i < SHAPE_SIDE; i++) {
      const [x, z] = [((i + 0.5) / SHAPE_SIDE) * 2 - 1, ((j + 0.5) / SHAPE_SIDE) * 2 - 1];
      heights[j * SHAPE_SIDE + i] = x * x + z * z < 0.8 ? 0.6 * (1 - 0.7 * (x * x + z * z)) + 0.1 * x : -1;
    }
  const outline = Float32Array.from([0.45, 0, 0, 0.2, 0.1, 0.4, -0.25, 0, 0.38, -0.44, 0.05, 0, -0.2, 0, -0.4, 0.25, 0.2, -0.36]);
  const shape: RockShape = { pieces: [{ outline, peak: Float32Array.from([0.02, 0.6, 0.01]) }], heights, half };
  const random = seededRandom(31, 9);
  // (Each a little bigger than the last: today's keeps a rock's pieces by where it is and how big.)
  for (const [k, kind] of (['rock2', 'rock8', 'stone'] as const).entries()) {
    const to = laidOf(kind, 1.3, [-0.12, 1, 0.2]);
    const r: RockHere = { x: 3.5, y: 0.4, z: -2.25, size: 1.7 + 0.1 * k, to, shape };
    const tops = Array.from({ length: 60 }, () => {
      const [x, z] = [r.x + 2 * random() - 1, r.z + 2 * random() - 1];
      const top = rockTopAt(r, x, z);
      return [x, z, Number.isFinite(top) ? top : null];
    });
    const [solid] = rockSolids([r], { x: 0, z: 0 });
    put({ kind, to, tops, box: [solid!.x0, solid!.x1, solid!.z0, solid!.z1, solid!.top0], poly: solid!.poly });
  }
  const post = roundSolid(1.5, -0.5, 0.4, { x: 0, z: 0 });
  put({ post: [post.x0, post.x1, post.z0, post.z1, post.top0], poly: post.poly });
}
