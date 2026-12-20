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
