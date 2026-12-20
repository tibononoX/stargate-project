// Today's character in motion (web/src/lib/character/anim/): his recordings as their files are read, and his body over minutes of made-up moves.
// `personMotion.jsonl`: first what the code holds of how he goes (style.ts `STYLE`, `TRAITS`; holds.ts `MANNERS`, with the owner's saved numbers); then a
// line a figure: its recordings read by today's `motionOf`, every list of them in `personMotion/<figure>.<list>.<kind>`.
// `personMoves.jsonl`: a line a figure walked (the man three minutes, the woman one, 60 moments a second): asks by a seeded chance (still, walking,
// running, sprinting, turning, jumping, crouching) over a made-up ground with no sine in it (a valley's two sides, a steeper rise past it), the last
// third under a lighter world's pull; moved as Play in 3D moves him (camera/onFoot.ts `moved` of today's `driven`, then `walked`; `JOGS` as
// CameraTrial sets it). For each moment, in `personMoves/<figure>.<list>`: `movers.f64` (him as the rules have him, 15 numbers: x y z vx vy vz facing
// landed wind goX goZ, grounded + 2 crouched, and what `driven` says his legs do next: x, z, push, or -1), `skins.f32` (the skin the card is handed),
// `poses.f64` (28 turns, 28 places), `states.f64` (the recording's moment or -1, phase, beat, pace, tired, breath, at rest); then a line each moment he
// did something: his cues.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { RECORDED, driven, walked, walkerAt, type Walker } from '../../../../web/src/lib/character/anim/body.ts';
import { MANNERS } from '../../../../web/src/lib/character/anim/holds.ts';
import { motionOf, setMotion } from '../../../../web/src/lib/character/anim/motion.ts';
import { STYLE, TRAITS } from '../../../../web/src/lib/character/anim/style.ts';
import { JOGS, standing, type Input, type Mover } from '../../../../web/src/lib/character/moves.ts';
import type { Model } from '../../../../web/src/lib/character/rig/model.ts';
import { moved, type Ground3 } from '../../../../web/src/tuner/camera/onFoot.ts';
import type { Out } from './out.ts';
import { FIGURES, fileOf } from './personDrawn.ts';

const FAR = 1000;
/** How many moments each figure is walked. */
const LONG = [10800, 3600] as const;

function walk(out: Out, figure: string, model: Model, beats: number, line: (v: unknown) => void): void {
  const earth = (x: number, z: number) => 0.1 * Math.abs(x - 3) + 0.04 * (z - FAR) + (z - FAR > 8 ? 0.3 * (z - FAR - 8) : 0);
  const ground: Ground3 = {
    eye: { cx: 1e6, horizon: -1e9, focal: 1e6, eye: 1.7, distance: 1e6 }, footing: 'buried', raised: 0, view: { width: 2e6, height: 1e3 }, free: false,
    solids: [], blocks: [], cover: null, earth, back: () => 1, line: 0, drawn: () => -4, round: false, step: 0.3,
  };
  const random = seededRandom(41, figure.length);
  let m: Mover = standing({ x: 0, y: earth(0, FAR), z: FAR });
  let w: Walker = walkerAt(m, ground, model, figure);
  let input: Input = { x: 0, z: 0, pace: 'run', jump: false, crouch: false };
  const dt = 1 / 60;
  const joints = w.skin.length;
  const [movers, skins, poses, states] = [new Float64Array(beats * 15), new Float32Array(beats * joints), new Float64Array(beats * 196), new Float64Array(beats * 7)];
  const cues: unknown[] = [];
  for (let beat = 0; beat < beats; beat++) {
    if (beat % 75 === 0) {
      const [tx, tz] = [10 * random() - 5 + 3 - m.x, FAR + 14 * random() - 3 - m.z];
      const far = Math.hypot(tx, tz) || 1;
      const much = random() < 0.2 ? 0 : 0.3 + 0.7 * random();
      input = { x: (tx / far) * much, z: (tz / far) * much, pace: (['walk', 'run', 'sprint'] as const)[Math.floor(random() * 3)]!, jump: random() < 0.12, crouch: random() < 0.1 };
    }
    // (A jump asked for is one press, not a key held.)
    const now = { ...input, jump: input.jump && beat % 75 < 2 };
    m = moved(driven(m, w), now, ground, dt, beat < (beats * 2) / 3 ? 1 : 0.4, 'empty');
    w = walked(w, m, ground, dt);
    const legs = driven(m, w).legs;
    movers.set([m.x, m.y, m.z, m.vx, m.vy, m.vz, m.facing, m.landed, m.wind, m.goX, m.goZ, (m.grounded ? 1 : 0) + (m.crouched ? 2 : 0), legs?.x ?? 0, legs?.z ?? 0, legs ? (legs.push ? 1 : 0) : -1], beat * 15);
    skins.set(w.skin, beat * joints);
    poses.set([...w.pose.turns.flat(), ...w.pose.at.flat()], beat * 196);
    states.set([w.recorded ? w.recorded.at : -1, w.phase, w.beat, w.pace, w.tired, w.breath, w.atRest ? 1 : 0], beat * 7);
    if (w.did.length) cues.push({ figure, beat, did: w.did.map((d) => ({ kind: d.kind, at: d.at, force: d.force, side: d.side, part: d.part ?? null, seconds: d.seconds ?? null })) });
  }
  out.raw(`personMoves/${figure}.movers`, movers);
  out.raw(`personMoves/${figure}.skins`, skins);
  out.raw(`personMoves/${figure}.poses`, poses);
  out.raw(`personMoves/${figure}.states`, states);
  line({ figure, beats, joints: joints / 12, dt, cues: cues.length });
  cues.forEach(line);
}

export async function personMoved(out: Out, top: string, all: readonly Model[]): Promise<void> {
  const told = out.lines('personMotion');
  told({ style: STYLE, traits: TRAITS, manners: MANNERS });
  Object.assign(JOGS, { from: 2.2, above: true });
  RECORDED.on = true;
  for (const [i, [figure, , file]] of FIGURES.entries()) {
    const motion = motionOf(await fileOf(top, file));
    setMotion(motion, figure);
    for (const k of ['loop', 'period', 'numbers', 'last', 'from', 'runs', 'launches', 'traits', 'means', 'weigh'] as const) out.raw(`personMotion/${figure}.${k}`, motion[k]);
    told({ figure, rate: motion.rate, count: motion.count, speeds: motion.speeds });
  }
  const line = out.lines('personMoves');
  FIGURES.forEach(([figure], i) => walk(out, figure, all[i]!, LONG[i]!, line));
}
