// The DHD used by hand in today's Play in 3D (web/src/tuner/camera/dhdUse.ts), for rust/sim/src/dhd_use.rs to be held to (rust/sim/tests/dhd_use.rs).
// `dhdUse.jsonl`, a line an answer, `f` what it is of, what it was asked written with it:
//   constants   its numbers; what becomes of the address book, every case; its hints, every case (how and what they say);
//   keys        three DHDs' keys (Earth's, Abydos's, a gate's own point of origin), each key's symbol: what the rest is asked with;
//   used        its key over forty beats, pressed, held and let go by seeded chance, near the DHD or not, through his eyes or not; with each beat's
//               opensBook and follows;
//   seen        wayAt, seenAt, asideOf, between and inTheWay at eyes, places and points by seeded chance;
//   over        overDial, bookBeside and bookAside of DHDs standing here and there, in views of many sizes, phones among them;
//   parts       partAt over a whole view: from over the dial (overDial's eye), and from eyes standing round the DHD looking at it, at points by seeded
//               chance.
import { GLYPHS, OWN_ORIGIN, seededRandom } from '../../../../packages/shared/src/index.ts';
import { dhdKeys } from '../../../../web/src/lib/dhd/layout.ts';
import { toWorld, type DhdPlace } from '../../../../web/src/lib/dhd/place.ts';
import { dhdGlyphs } from '../../../../web/src/lib/state.ts';
import * as U from '../../../../web/src/tuner/camera/dhdUse.ts';
import type { Out } from './out.ts';

type V3 = [number, number, number];
const BOOKS = ['shut', 'key', 'dial', 'dhd'] as const;
const DOES = ['key', 'over', 'left', 'dhd', 'away'] as const;
const PLANETS = [{ poo: 1 }, { poo: 40 }, { poo: OWN_ORIGIN, address: 'aGOfLd' }];

function constants(put: (v: unknown) => void): void {
  const hints = [true, false].flatMap((eyes) => [true, false].flatMap((idle) => ([null, 'dome', 0, 17] as const).map((aimed) => {
    const all = U.dhdHints({ eyes, idle, aimed, use: 'F' });
    return { eyes, idle, aimed, n: all.length, how: all[0]!.how, what: all[0]!.what, pad: all[0]!.pad };
  })));
  put({
    f: 'constants', hold: U.HOLD, sticks: [U.STICKS.share, U.STICKS.takes], dial: [U.DIAL.up, U.DIAL.far, U.DIAL.round, U.DIAL.tall, U.DIAL.under, U.DIAL.takes], unused: U.UNUSED,
    books: BOOKS.flatMap((was) => DOES.map((what) => [was, what, U.bookAfter(was, what)])), hints,
  });
}

function used(put: (v: unknown) => void): void {
  const random = seededRandom(20261220, 200);
  for (let n = 0; n < 400; n++) {
    let u: U.Use = U.UNUSED;
    let now = 1000 * random();
    let down = false;
    const [eyes, far] = [random() < 0.5, random()];
    const beats = Array.from({ length: 40 }, () => {
      now += 4 + 60 * random();
      const pressed = !down && random() < 0.25;
      down = pressed || (down && random() < 0.75);
      const near: U.Near = random() < far ? null : random() < 0.6 ? 'reach' : 'beside';
      u = U.used(u, now, { pressed, down }, near, eyes);
      const [part, idle, reached, menu] = [([null, 'dome', 3] as const)[Math.floor(random() * 3)]!, random() < 0.6, random() < 0.7, random() < 0.3];
      return { now, pressed, down, near, u, part, idle, reached, menu, opens: U.opensBook(u, part, idle, reached), follows: U.follows(u, menu) };
    });
    put({ f: 'used', n, eyes, beats });
  }
}

function seen(put: (v: unknown) => void): void {
  const random = seededRandom(20261220, 201);
  const eye = (): U.Eye => ({ x: 20 * random() - 10, y: 4 * random(), z: 20 * random() - 10, pitch: 2.4 * random() - 1.2, yaw: 14 * random() - 7, level: random(), roll: random() < 0.3 ? 0 : 0.8 * random() - 0.4 });
  for (let n = 0; n < 600; n++) {
    const [a, b] = [eye(), eye()];
    const [focal, size] = [300 + 2000 * random(), { w: 300 + 2400 * random(), h: 300 + 1400 * random() }];
    const [x, y, k] = [size.w * random(), size.h * random(), 1.2 * random() - 0.1];
    const at: V3 = [20 * random() - 10, 3 * random() - 1, 20 * random() - 10];
    const way = U.wayAt(a, focal, size, x, y);
    // (An eye that says nothing of its roll has none.)
    const bare = { ...a, roll: undefined };
    const place = { x: 8 * random() - 4, z: 8 * random() - 4 };
    const who = { x: place.x + 3 * random() - 1.5, z: place.z + 3 * random() - 1.5 };
    put({
      f: 'seen', n, a, b, focal, size, x, y, k, at, place, who,
      wayAt: way, seenAt: U.seenAt(a, focal, size, at), asideOf: U.asideOf(b, way), asideFar: U.asideOf(a, at), between: U.between(a, b, k),
      bare: a.roll === 0 ? [U.wayAt(bare, focal, size, x, y), U.seenAt(bare, focal, size, at), U.between(bare, bare, k).roll] : null,
      inTheWay: U.inTheWay(a, place, who),
    });
  }
}

const SIZES = [[1920, 1080], [1280, 720], [2560, 1440], [3440, 1440], [1024, 768], [800, 600], [700, 1200], [649, 900], [390, 844], [650, 400]] as const;
const placed = (random: () => number): DhdPlace => ({ x: 12 * random() - 6, y: 3 * random() - 1, z: 12 * random() - 6, turn: 7 * random() - 3.5 });

function over(put: (v: unknown) => void): void {
  const random = seededRandom(20261220, 202);
  for (let n = 0; n < 120; n++) {
    const place = n === 0 ? { x: -4.1, y: 0.37, z: 4.6, turn: 0.35 } : placed(random);
    const [w, h] = n < SIZES.length ? SIZES[n]! : [320 + Math.floor(2600 * random()), 300 + Math.floor(1300 * random())];
    const size = { w, h };
    put({ f: 'over', n, place, size, overDial: U.overDial(place, size), bookBeside: U.bookBeside(place, size), bookAside: U.bookAside(place, size) });
  }
}

function parts(put: (v: unknown) => void): void {
  const random = seededRandom(20261220, 203);
  const all = PLANETS.map((p) => dhdKeys(dhdGlyphs(GLYPHS, p)));
  for (const [k, keys] of all.entries()) put({ f: 'keys', k, planet: { poo: PLANETS[k]!.poo, address: PLANETS[k]!.address ?? null }, ids: keys.map((key) => key.glyph.id) });
  for (let n = 0; n < 90; n++) {
    const k = n % all.length;
    const keys = all[k]!;
    const place = placed(random);
    const size = { w: 640 + Math.floor(1900 * random()), h: 480 + Math.floor(1000 * random()) };
    let [eye, focal] = [U.overDial(place, size).eye, U.overDial(place, size).focal];
    if (n % 3 !== 0) {
      // (Standing round it, his eyes on its dial or about: some from too low, some looking away.)
      const [round, far, up] = [7 * random(), 0.4 + 1.6 * random(), 0.9 + 1.2 * random()];
      const [x, y, z] = [place.x + Math.sin(round) * far, place.y + up, place.z + Math.cos(round) * far];
      const to = toWorld(place, [0.5 * random() - 0.25, 0.08, 0.5 * random() - 0.25]);
      const [dx, dy, dz] = [to[0] - x, to[1] - y, to[2] - z];
      eye = { x, y, z, yaw: Math.atan2(-dx, -dz), pitch: Math.atan2(-dy, Math.hypot(dx, dz)), level: 0.4 + 0.2 * random(), roll: random() < 0.5 ? 0 : 0.3 * random() - 0.15 };
      focal = (0.5 * size.h) / Math.tan((0.5 * (40 + 60 * random()) * Math.PI) / 180);
    }
    const points = Array.from({ length: 150 }, () => [size.w * random(), size.h * random()] as const);
    // (The middle of the view too: what a tap through his eyes presses.)
    points.push([size.w / 2, eye.level * size.h]);
    put({ f: 'parts', n, k, place, size, eye, focal, points, v: points.map(([x, y]) => U.partAt(eye, focal, size, place, keys, x, y)) });
  }
}

export function dhdUse(out: Out): void {
  const put = out.lines('dhdUse');
  constants(put);
  used(put);
  seen(put);
  over(put);
  parts(put);
}
