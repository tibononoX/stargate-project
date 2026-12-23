// Today's cameras on foot (camera/rig.ts) and the eye's bob (camera/bob.ts) over a made-up walk: someone going here and there on a sloping ground with
// a step in it, the view moved by hand now and then, each way of seeing in turn, the map for a while, something behind for the second half.
// `rigged.jsonl`: the rig, its eye and the eye moved with his head, every fifth moment; `rigSpeeds.jsonl`: the speeds asked for over a grid.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { bobEye, bobbed, headFrom, type Bob } from '../../../../web/src/tuner/camera/bob.ts';
import { RIG_DEFAULTS, VIEWS, eyeFor, onSlope, rigAt, rigged, shifted, speedFor, tooSteep, wheeled, widened, type Ask, type Sprung, type Stops, type Who } from '../../../../web/src/tuner/camera/rig.ts';
import type { Out } from './out.ts';

const WAYS = [[0, -1], [1, 0], [0, 1], [-1, 0], [0.6, -0.8], [-0.8, 0.6]] as const;
export function rig(out: Out): void {
  const put = out.lines('rigged');
  const s = RIG_DEFAULTS;
  const land = (x: number, z: number) => 0.05 * x + 0.03 * z + (x > 4 ? 1.5 : 0) + 0.002 * x * z;
  const wall: Stops = (from, way, far) => (from.z + way[2] * far > 12 ? Math.max(0.1, Math.min(far, (12 - from.z) / way[2])) : far);
  const random = seededRandom(99, 8);
  let who: Who = { x: 0, y: land(0, 0), z: 0, vx: 0, vz: 0, facing: 0, sprints: false, crouches: false };
  let r = rigAt(who, 0.3);
  let ask: Ask = { turn: 0, way: 0, drag: { x: 0, y: 0 }, view: 'middle', map: false };
  let b: Bob | null = null;
  for (let i = 0; i < 3600; i++) {
    const dt = (0.5 + random()) / 60;
    if (i % 60 === 0) {
      const speed = [0, 1.5, 3.8, 6.7][Math.floor(random() * 4)]!;
      const way = WAYS[Math.floor(random() * 6)]!;
      who = { ...who, vx: way[0] * speed, vz: way[1] * speed, facing: 6.28 * random() - 3.14, sprints: speed > 6, crouches: random() < 0.15 };
    }
    const hand = random() < 0.2;
    ask = { turn: hand && random() < 0.3 ? 2 * random() - 1 : 0, way: hand && random() < 0.3 ? 2 * random() - 1 : 0, drag: hand ? { x: Math.round(40 * random() - 20), y: Math.round(20 * random() - 10) } : { x: 0, y: 0 }, view: VIEWS[Math.floor(i / 450) % 4]!, map: i >= 2600 && i < 2800 };
    const [x, z] = [who.x + who.vx * dt, who.z + who.vz * dt];
    who = { ...who, x, z, y: land(x, z) };
    const stops = i >= 1800 ? wall : undefined;
    r = rigged(r, s, who, ask, land, dt, stops);
    const eye = eyeFor(r, s, land, i % 50 < 5, stops);
    const head = [0.09 + 0.04 * random(), 0.02 * random() - 0.01, 1.68 + 0.3 * random() * random()] as const;
    b = bobbed(b, head, who.vx !== 0 || who.vz !== 0, dt);
    const moved = bobEye(eye, b, who.facing, 0.8);
    if (i % 5 === 4) put({ i, r, eye, wider: widened(r, s), b, moved: { ...moved, roll: moved.roll ?? 0 }, head: headFrom([eye.x, eye.y, eye.z], who) });
  }
  const speeds: unknown[] = [];
  for (let k = 0; k <= 40; k++) {
    const [tilt, keys, grade] = [k / 32, 0.5 + k * 0.1, (k - 20) / 22];
    let now: Sprung = [k * 0.1, 0.2];
    for (let n = 0; n < 5; n++) now = shifted(now, keys, s, 1 / 60);
    speeds.push({
      stick: [speedFor(s, tilt, null), speedFor(s, tilt, null, 1.5), speedFor(s, tilt, null, Infinity, true)], keys: [speedFor(s, 0, keys), speedFor(s, 0, keys, 2.5)],
      slope: [onSlope(s, 1.5, grade), onSlope(s, 3.8, grade), onSlope(s, 6.7, grade)], steep: [tooSteep(s, grade, false), tooSteep(s, grade, true)],
      wheel: [wheeled(s, keys, 0.25), wheeled(s, keys, -0.25)], now,
    });
  }
  out.lines('rigSpeeds')({ speeds });
}
