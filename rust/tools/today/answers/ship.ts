// Today's puddle jumper as a body (camera/jumperFly.ts `flown`), over a made-up land of hills: parked, powered, lifted, flown about by asks that
// change every sixty beats by a seeded chance, put in flight mode, back to hover, powered off in the air (it falls and lands), powered again.
// `shipFlown.jsonl`: it every twenty beats, twice: in a plain world with a sea and an air that limits it; then by Newton's on the chart
// (`chartField`), with another body about, carried, held against a speed.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { chartField, flightMode, flown, powered, roundUp, type Body, type World } from '../../../../web/src/tuner/camera/jumperFly.ts';
import { JUMPER } from '../../../../web/src/tuner/ships/shape.ts';
import type { Out } from './out.ts';

/** The made-up flight (`run` 0 the plain world, 1 Newton's on the chart), so many beats: `each` told it after every one. */
function fly(run: number, beats: number, each: (beat: number, b: Body, gravity: number) => void): void {
  // (Hills by sums and shares alone: nothing in them that two libraries could round apart.)
  const hill = (u: number) => u / (1 + u * u);
  const ground = (x: number, z: number) => 6 * hill(x * 0.02) + 4 * hill(z * 0.03 - 1) + 0.05 * x;
  const plain: World = { gravity: 9.81, ground, sea: -5, air: (altitude) => 300 + altitude * 0.5, top: 100000, fastest: 5000 };
  const newton: World = {
    gravity: 3.7, ground, radio: (x, z) => ground(x, z) + 1, field: chartField(3.7, 3.4e6, [0, 7e-5, 1e-5]),
    bodies: [{ way: [0, 0.6, 0.8], height: 3000, goes: 2 }], drift: [1, 0.5, 0], closes: 40, still: [0.5, 0, 0.2],
  };
  {
    const world = [plain, newton][run]!;
    const random = seededRandom(5, 3 + run);
    let b: Body = { at: [0, ground(0, 0) + JUMPER.hang + 0.03, 0], v: [0, 0, 0], q: roundUp(0.4), w: [0, 0, 0], on: false, drive: 0, asleep: true, touching: true, flies: false, pods: { at: 0, speed: 0 } };
    let ask = { throttle: 0, strafe: 0, lift: 0, yaw: 0, pitch: 0, roll: 0 };
    for (let beat = 0; beat < beats; beat++) {
      if (beat === 60 || beat === 6500) b = powered(b, true);
      if (beat === 5000) b = powered(b, false);
      if (beat === 1200 || beat === 7400) b = flightMode(b, true, world.ground);
      if (beat === 4000) b = flightMode(b, false, world.ground);
      if (beat % 60 === 0) {
        const r = () => random() * 2 - 1;
        ask = { throttle: r(), strafe: r() * 0.5, lift: beat < 900 || (beat > 6500 && beat < 7200) ? 1 : r() + 0.2, yaw: r() * 0.6, pitch: r() * 0.6, roll: r() * 0.6 };
      }
      b = flown(b, ask, world, 1 / 120);
      each(beat, b, world.gravity);
    }
  }
}
export function ship(out: Out): void {
  const put = out.lines('shipFlown');
  for (const run of [0, 1])
    fly(run, 9000, (beat, b) => {
      if (beat % 20 === 19) put({ run, beat, at: b.at, v: b.v, q: b.q, w: b.w, drive: b.drive, asleep: b.asleep, touching: b.touching, ahead: b.ahead ?? 0, flies: b.flies, pods: b.pods.at, felt: b.felt ?? [0, 0, 0], drove: b.drove ?? [0, 0, 0] });
    });
}

// The views from it (jumperFly.ts `followed`, `orbitBack`, `eyeTurn`; lookRound.ts), over the first 3600 beats of the plain flight: the view from
// outside and the one from the seat following it, the one from outside coming back behind it, free view held, tapped and moved by a seeded chance.
// `shipViews.jsonl`: every tenth beat.
import { FOLLOWS, eyeTurn, followed, orbitBack, roundAndDown, waysIn, type Follow } from '../../../../web/src/tuner/camera/jumperFly.ts';
import { LOOK_AHEAD, lookFree, lookMoved, lookStep, zoomBy, zoomStep } from '../../../../web/src/tuner/camera/lookRound.ts';

export function views(out: Out): void {
  const put = out.lines('shipViews');
  const random = seededRandom(13, 2);
  const dt = 1 / 120;
  let [chase, cockpit]: (Follow | null)[] = [null, null];
  let orbit = { yaw: 0.9, pitch: 0.4 };
  let [look, zoom, idle, down, right] = [LOOK_AHEAD, 0, 0, false, false];
  fly(0, 3600, (beat, b, gravity) => {
    if (beat % 45 === 0) [down, right] = [random() < 0.35, random() < 0.3];
    if (beat % 400 === 0) [orbit, idle] = [{ yaw: random() * 6 - 3, pitch: random() - 0.3 }, 0];
    idle += dt;
    look = lookStep(look, down && beat % 900 > 60, dt, beat % 1000 === 500);
    if (lookFree(look)) look = lookMoved(look, random() * 30 - 15, random() * 30 - 15, 0.004 / zoomBy(zoom));
    zoom = zoomStep(zoom, lookFree(look) && right, dt);
    const ways = waysIn(b.q);
    orbit = orbitBack(orbit, b.v[0] * ways.nose[0] + b.v[1] * ways.nose[1] + b.v[2] * ways.nose[2], idle, dt);
    chase = followed(chase, b, roundAndDown(orbit.yaw, orbit.pitch), gravity, dt, FOLLOWS.chase, 0.8);
    cockpit = followed(cockpit, b, [1, 0, 0, 0], gravity, dt, FOLLOWS.cockpit, 1);
    const v = waysIn(cockpit.q);
    const along = ([x, y, z]: number[]): [number, number, number] => [v.port[0] * x! + v.up[0] * y! + v.nose[0] * z!, v.port[1] * x! + v.up[1] * y! + v.nose[1] * z!, v.port[2] * x! + v.up[2] * y! + v.nose[2] * z!];
    const [hy, hp] = [look.yaw, look.pitch];
    const turn = eyeTurn(along([-Math.sin(hy) * Math.cos(hp), -Math.sin(hp), Math.cos(hy) * Math.cos(hp)]), along([-Math.cos(hy), 0, -Math.sin(hy)]));
    if (beat % 10 === 9) put({ beat, chase: [...chase.q, ...chase.shove], cockpit: [...cockpit.q, ...cockpit.shove], orbit: [orbit.yaw, orbit.pitch], look: [look.yaw, look.pitch, look.on ? 1 : 0, look.back ? 1 : 0, zoom], turn: [turn.yaw, turn.pitch, turn.roll] });
  });
}

// It kept from its planet's middle (`flownAloft`), 3000 beats twice: high over a world that turns, with an air, a moon about that pulls and is
// guarded against, carried and held against a speed; then over a small rock of a moon with its own shape, come down on and landed. A level frame
// of sums and roots alone. `shipAloft.jsonl`: it every twenty beats, with its orbit; at each run's end, back on the chart, then carried.
import { aloftOf, apsesOf, carried, chartOf, flownAloft } from '../../../../web/src/tuner/camera/jumperFly.ts';

type V3 = [number, number, number];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 => {
  const n = Math.hypot(...a);
  return [a[0] / n, a[1] / n, a[2] / n];
};
const frame = (up: V3): V3[] => {
  const x = unit(cross([0, 0, 1], up));
  return [x, up, cross(x, up)];
};
export function aloft(out: Out): void {
  const put = out.lines('shipAloft');
  const high = {
    gravity: 3.7, radius: 3.4e6, spin: [0, 7e-5, 0] as V3, sea: 0, air: (altitude: number) => 2000 + altitude * 0.01, top: 80000, fastest: 9000, closes: 300, still: [3, 0, 1] as V3,
    bodies: [{ at: [1e6, 4e6, 2e6] as V3, radius: 2e5, v: [10, 0, -5] as V3 }], drift: [20, 5, 0] as V3, own: 0.9, pulls: [{ at: [1e6, 4e6, 2e6] as V3, mu: 1e12 }],
  };
  const rock = { gravity: 0.05, radius: 5000, spin: [0, 0, 0] as V3, top: 0, shape: (way: V3) => 5000 * (1 + (0.02 * way[0] * way[1]) / (way[0] * way[0] + way[1] * way[1] + way[2] * way[2])) };
  for (const [run, world] of [high, rock].entries()) {
    const random = seededRandom(8, 11 + run);
    const up = unit([0.3, 0.8, 0.52]);
    let b: Body = { at: [0, run === 0 ? 120000 : 40, 0], v: run === 0 ? [200, 0, 900] : [0.5, 0, 1], q: roundUp(0.3), w: [0, 0, 0], on: true, drive: 1, asleep: false, touching: false, flies: run === 0, pods: { at: run === 0 ? 1 : 0, speed: 0 } };
    let a = aloftOf(b, up, frame(up), world.radius);
    let ask = { throttle: 0, strafe: 0, lift: 0, yaw: 0, pitch: 0, roll: 0 };
    for (let beat = 0; beat < 3000; beat++) {
      if (beat % 60 === 0) {
        const r = () => random() * 2 - 1;
        ask = { throttle: r(), strafe: r() * 0.5, lift: run === 1 && beat > 300 ? -0.6 : r(), yaw: r() * 0.6, pitch: r() * 0.6, roll: r() * 0.6 };
      }
      ({ body: b, aloft: a } = flownAloft(b, a, ask, world, frame, 1 / 120));
      if (beat % 20 === 19) {
        const apses = apsesOf(a.p, a.v, world.gravity, world.radius);
        put({ run, beat, p: a.p, v: a.v, q: a.q, w: a.w, asleep: b.asleep, touching: b.touching, ahead: b.ahead ?? 0, apses: [Number.isFinite(apses.apo) ? apses.apo : -1, apses.peri] });
      }
    }
    const there = unit(a.p);
    const back = chartOf(b, a, 12, -7, frame(there), world.radius);
    const moved = carried(back, 3, 4, 0.7);
    put({ run, beat: -1, p: back.at, v: back.v, q: back.q, w: moved.v, asleep: false, touching: false, ahead: 0, apses: [moved.q[0], moved.q[2]] });
  }
}
