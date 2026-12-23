// Today's DHD (web/src/lib/dhd/): its keys and its mesh for some planets, and what its pure rules answer over places a seeded chance picks. `dhd.jsonl`: a line
// an answer, `what` saying of which rule, what it was asked with it. A mesh as rocks.ts tells one (how many numbers, each column's sum, eight corners whole, its
// triangles' count, a number made of all its bytes and one of its triangles'), and whole beside it (`dhd/<name>.corners.f32`, `.triangles.u16`).
import { GLYPHS, OWN_ORIGIN, seededRandom, type GateState, type Glyph } from '../../../../packages/shared/src/index.ts';
import { HEAD, MAX_KEYS, OVAL, around, dhdKeys, dialHeight, domeOutline, keyOutline, onOval } from '../../../../web/src/lib/dhd/layout.ts';
import { ARM_END, DHD_CORNER, DIAL_FOOT, DOME, LEAN, PART, SHADE, STANDS, dhdMesh, feetAt, rimAt, upright } from '../../../../web/src/lib/dhd/mesh.ts';
import { ATLAS, inkBox, solid, symbolOf } from '../../../../web/src/lib/dhd/symbols.ts';
import { domeOf, lookOf, panelLight, standingLight, type DhdLight } from '../../../../web/src/lib/dhd/look.ts';
import { STANDING_OUTLINE, atDhd, dhdBlock, dhdClear, dhdCover, dhdPlace, standingPose, toHead, toWorld } from '../../../../web/src/lib/dhd/place.ts';
import { boxOf, eyeOfPose, poseFrom, poseMatrix, posed, round, within } from '../../../../web/src/lib/dhd/pose.ts';
import { Rise, SHOWN } from '../../../../web/src/lib/dhd/rise.ts';
import { HEAD_OUTLINE } from '../../../../web/src/lib/dhd/view.ts';
import { dhdGlyphs } from '../../../../web/src/lib/state.ts';
import type { Out } from './out.ts';

type V3 = [number, number, number];

const fnv = (a: Float32Array | Uint16Array) => {
  let h = 0x811c9dc5;
  for (const b of new Uint8Array(a.buffer, a.byteOffset, a.byteLength)) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h;
};
function told(corners: Float32Array, triangles: Uint16Array, wide: number) {
  const sums = new Array<number>(wide).fill(0);
  for (let i = 0; i < corners.length; i++) sums[i % wide]! += corners[i]!;
  const n = corners.length / wide;
  const some = n ? Array.from({ length: 8 }, (_, k) => Math.floor((k * (n - 1)) / 7)).map((c) => Array.from(corners.subarray(c * wide, (c + 1) * wide))) : [];
  return { n: corners.length, sums, hash: fnv(corners), some, triangles: triangles.length, order: fnv(triangles) };
}

const LETTERS = GLYPHS.filter((g) => !g.exclusive).map((g) => g.letter);
const PHASES = ['idle', 'dialing', 'encoding', 'locking', 'sealing', 'failed', 'locked', 'opening', 'open', 'closing', 'failing', 'resetting'] as const;

/** The planets whose DHDs are made: every gate's symbols alone, Earth's, Abydos's, some gates' own points of origin, a few keys, none. */
function planets(random: () => number): { name: string; poo: number | null; address: string | null; glyphs: Glyph[] }[] {
  const address = () => Array.from({ length: 6 }, () => LETTERS[Math.floor(random() * LETTERS.length)]!).join('');
  const of = (name: string, poo: number, a?: string) => ({ name, poo, address: a ?? null, glyphs: dhdGlyphs(GLYPHS, a === undefined ? { poo } : { poo, address: a }) });
  const shared = GLYPHS.filter((g) => !g.exclusive);
  return [
    { name: 'shared', poo: null, address: null, glyphs: shared },
    of('earth', 1),
    of('earthTold', 1, address()),
    of('abydos', 40),
    of('abydosTold', 40, address()),
    ...Array.from({ length: 12 }, (_, k) => of(`own${k}`, OWN_ORIGIN, address())),
    of('ownUntold', OWN_ORIGIN),
    { name: 'few', poo: null, address: null, glyphs: shared.filter((_, k) => k % 7 === 2) },
    { name: 'none', poo: null, address: null, glyphs: [] },
  ];
}

function meshes(out: Out, put: (v: unknown) => void, random: () => number): void {
  for (const { name, poo, address, glyphs } of planets(random)) {
    const keys = dhdKeys(glyphs);
    const mesh = dhdMesh(keys);
    out.raw(`dhd/${name}.corners`, mesh.corners);
    out.raw(`dhd/${name}.triangles`, mesh.triangles);
    put({
      what: 'planet', name, poo, address,
      glyphs: glyphs.map((g) => ({ id: g.id, letter: g.letter, exclusive: g.exclusive, origin: g.origin ?? null })),
      keys: keys.map((k) => ({ id: k.glyph.id, ring: k.ring, angle: k.angle, half: k.half, turn: k.turn, own: k.own })),
      symbols: keys.map((k) => {
        const s = symbolOf(k);
        return 'path' in s ? { address: k.glyph.origin } : s;
      }),
      mesh: told(mesh.corners, mesh.triangles, DHD_CORNER), dial: mesh.dial, solid: mesh.solid,
    });
  }
}

function measures(put: (v: unknown) => void, random: () => number): void {
  const keys = dhdKeys(GLYPHS.filter((g) => !g.exclusive));
  put({
    what: 'measures', DIAL_FOOT: [DIAL_FOOT.r, DIAL_FOOT.y], DOME: [DOME.rise, DOME.base], ARM_END, LEAN, STANDS, SHADE, MAX_KEYS, SHOWN, PART, DHD_CORNER,
    ATLAS: [ATLAS.across, ATLAS.down, ATLAS.cell], headOutline: HEAD_OUTLINE, standingOutline: STANDING_OUTLINE, HEAD: [HEAD.collar, HEAD.dome], domeOutline: domeOutline(),
  });
  const turn = () => 16 * random() - 8;
  for (let k = 0; k < 48; k++) {
    const [which, t, r] = [random() < 0.5 ? 'dish' : 'rim', k < 4 ? [0, Math.PI / 2, -Math.PI / 2, Math.PI][k]! : turn(), 0.05 + 0.5 * random()] as const;
    const ring = random() < 0.5 ? 'outer' : 'inner';
    const v: V3 = [2 * random() - 1, 2 * random() - 1, 2 * random() - 1];
    const [index, inset, segments, up] = [Math.floor(random() * keys.length), 0.01 * random(), 1 + Math.floor(random() * 9), random() < 0.3 ? 0 : 0.02 * random()];
    const rim = (2 * random() - 1) * (Math.PI - ARM_END);
    put({
      what: 'layout', which, turn: t, r, ring, v, index, inset, segments, up, rim,
      onOval: onOval(OVAL[which], t), around: around(r, t), dialHeight: dialHeight(ring, r), upright: upright(v), feetAt: feetAt(t), rimAt: rimAt(rim), rimFar: rimAt(t),
      keyOutline: keyOutline(keys[index]!, inset, segments, up), keyPlain: keyOutline(keys[index]!), domeOutline: domeOutline(3 + segments),
    });
  }
}

/** Three ways at right angles, turned any way (so that every case of `facing` is met), or not quite. */
function frame(random: () => number): [V3, V3, V3] {
  const any = (): V3 => [2 * random() - 1, 2 * random() - 1, 2 * random() - 1];
  const unit = (a: V3): V3 => a.map((v) => v / Math.hypot(...a)) as V3;
  const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const right = unit(any());
  const up = unit(cross(right, any()));
  const back = cross(right, up);
  return [right, up, [-back[0], -back[1], -back[2]]];
}

function poses(put: (v: unknown) => void, random: () => number): void {
  for (let k = 0; k < 48; k++) {
    const [right, up, ahead] = frame(random);
    const eye: V3 = [4 * random() - 2, 3 * random(), 1 + 5 * random()].map((v, i) => v - 3 * ahead[i]!) as V3;
    const [cx, cy, focal] = [1600 * random(), 900 * random(), 500 + 1200 * random()];
    const pose = poseFrom(eye, right, up, ahead, cx, cy, focal);
    const places = Array.from({ length: 6 }, (): V3 => [1.4 * random() - 0.7, 0.6 * random() - 0.3, 1.2 * random() - 0.6]);
    const box = { x: 900 * random() - 100, y: 500 * random() - 100, w: 50 + 900 * random(), h: 50 + 700 * random() };
    const other = { x: 900 * random() - 100, y: 500 * random() - 100, w: 50 + 900 * random(), h: 50 + 700 * random() };
    const view = { width: 300 + Math.floor(1700 * random()), height: 300 + Math.floor(900 * random()) };
    const room = random() < 0.5 ? 2 : 10 * random();
    put({
      what: 'pose', eye, right, up, ahead, cx, cy, focal, places, box, other, view, room,
      pose, posed: places.map((p) => posed(pose, p)), eyeOf: eyeOfPose(pose), matrix: poseMatrix(pose, box), boxOf: boxOf(pose, places, view, room), within: within(box, view), round: round(box, other),
    });
  }
}

/** The ground both sides have. */
export const earth = (x: number, z: number) => 0.03 * x + 0.02 * z - 0.1;

function places(out: Out, put: (v: unknown) => void, random: () => number): DhdLight[] {
  const keys = dhdKeys(GLYPHS.filter((g) => !g.exclusive));
  const lights: DhdLight[] = [];
  const any = (): V3 => [2 * random() - 1, 2 * random() - 1, 2 * random() - 1];
  const colour = (): V3 => [1.2 * random(), 1.2 * random(), 1.2 * random()];
  for (let k = 0; k < 40; k++) {
    const eye = { cx: 150 + 1300 * random(), horizon: 200 + 400 * random(), focal: 600 + 800 * random(), eye: 1.5 + 0.4 * random(), distance: 9 + 5 * random() };
    const place = dhdPlace(eye, earth);
    // (Any place and turn besides: the rest is not only for where it stands.)
    const other = { x: 8 * random() - 4, y: random() - 0.5, z: 8 * random(), turn: 7 * random() - 3.5 };
    const [v, h] = [any(), any()];
    const near = Array.from({ length: 6 }, (): V3 => [place.x + 4 * random() - 2, 1.2 * random(), place.z + 4 * random() - 2]);
    const lit = {
      light: colour(), from: any(), shade: colour(), veil: random() < 0.5 ? null : { color: colour(), amount: random() },
      glows: [{ from: any(), color: colour().map((c) => c * random() * random()) as V3, round: random() }, { from: any(), color: colour(), round: random() }] as const, under: random(),
    };
    const sun = random() < 0.4 ? null : { from: any(), strength: random(), color: colour(), spread: random() };
    const gate = random() < 0.4 ? null : { centre: 2 + 2 * random(), filled: random() < 0.5 };
    const standing = standingLight(other, lit, sun, gate);
    lights.push(standing);
    const stone = random() < 0.2 ? null : { r: 300 * random(), g: 255 * random(), b: 255 * random() };
    const open = random() < 0.6;
    const by = random() < 0.5 ? null : lights[Math.floor(random() * lights.length)]!;
    put({
      what: 'place', eye, other, v, h, near, lit, sun, gate, stone, open, by,
      place, pose: standingPose(eye, place), clear: dhdClear(eye, place), block: dhdBlock(place), toHead: toHead(other, v), toWorld: toWorld(other, h), poseOther: standingPose(eye, other),
      atDhd: near.map(([x, y, z]) => atDhd(place, { x, y, z })), standing, panel: panelLight(stone, open, by),
    });
    if (k < 3) {
      const cover = dhdCover(other, keys);
      out.raw(`dhd/cover${k}.corners`, cover.corners);
      out.raw(`dhd/cover${k}.triangles`, cover.triangles as Uint16Array);
      put({ what: 'cover', name: `cover${k}`, other, mesh: told(cover.corners, cover.triangles as Uint16Array, 4) });
    }
  }
  return lights;
}

function looks(put: (v: unknown) => void, random: () => number): void {
  const pick = <T>(of: readonly T[]) => of[Math.floor(random() * of.length)]!;
  const sets = [dhdKeys(dhdGlyphs(GLYPHS, { poo: 1 })), dhdKeys(dhdGlyphs(GLYPHS, { poo: OWN_ORIGIN, address: 'BCDEFG' }))];
  put({ what: 'look', set: 0, gate: null, cameFrom: null, selected: 'BCDEFGA', look: lookOf(sets[0]!, null, null, 'BCDEFGA'), dome: domeOf(null) });
  for (let k = 0; k < 160; k++) {
    const set = k % 2;
    const ids = () => Array.from({ length: pick([0, 0, 1, 3, 6, 7]) }, () => pick(sets[set]!).glyph.id);
    const gate: GateState = {
      planetId: 3, phase: pick(PHASES), direction: pick([null, 'outbound', 'outbound', 'inbound'] as const), since: 1000, until: null, timeoutAt: null, dialed: ids(), chevrons: 0, litAt: null,
      peer: pick([null, 5, 9]), ring: { from: 0, to: 0, startedAt: 0, durationMs: 0 }, iris: null, queued: random() < 0.6 ? [] : ids(), auto: random() < 0.15, autoAt: null, aborting: false,
    };
    const selected = random() < 0.3 ? '' : Array.from({ length: 7 }, () => pick(sets[set]!).glyph.letter).join('');
    const cameFrom = pick([null, 5, 9]);
    put({ what: 'look', set, gate, cameFrom, selected, look: lookOf(sets[set]!, gate, cameFrom, selected), dome: domeOf(gate) });
  }
}

function rises(put: (v: unknown) => void, random: () => number): void {
  for (let k = 0; k < 12; k++) {
    const open = random() < 0.5;
    const rise = new Rise(open);
    let [now, wants] = [1000 * random(), open];
    const steps = Array.from({ length: 60 }, () => {
      now += 90 * random();
      if (random() < 0.12) wants = !wants;
      const still = random() < 0.1;
      return [wants, now, still, rise.step(wants, now, still)];
    });
    put({ what: 'rise', open, steps });
  }
}

/** Symbols as the font draws them, more or less: rings in outline, one in another, some open, with soft edges. */
function inks(put: (v: unknown) => void, random: () => number): void {
  for (let k = 0; k < 24; k++) {
    const size = 16 + Math.floor(random() * 28);
    const ink = new Uint8ClampedArray(size * size);
    const rings = Array.from({ length: 1 + Math.floor(random() * 4) }, () => ({ x: size * (0.25 + 0.5 * random()), y: size * (0.25 + 0.5 * random()), r: size * (0.08 + 0.34 * random()), thick: 0.8 + 1.6 * random(), gap: random() < 0.3 ? 6.3 * random() : 99 }));
    for (let i = 0; i < ink.length; i++) {
      const [x, y] = [(i % size) + 0.5, Math.floor(i / size) + 0.5];
      let cover = 0;
      for (const c of rings) {
        if (Math.abs(Math.atan2(y - c.y, x - c.x) + Math.PI - c.gap) < 0.5) continue;
        cover = Math.max(cover, 1 - Math.abs(Math.hypot(x - c.x, y - c.y) - c.r) / c.thick);
      }
      ink[i] = 255 * Math.min(1, 1.6 * cover);
    }
    const before = Array.from(ink);
    solid(ink, size);
    const data = new Uint8ClampedArray(4 * size * size).map((_, i) => (i % 4 === 3 ? (k % 6 === 5 ? 0 : before[i >> 2]!) : 255 * random()));
    put({ what: 'ink', size, before, solid: Array.from(ink), data: Array.from(data), box: inkBox(data, size) });
  }
}

export function dhd(out: Out): void {
  const put = out.lines('dhd');
  const random = seededRandom(20261220, 41);
  meshes(out, put, random);
  measures(put, random);
  poses(put, random);
  places(out, put, random);
  looks(put, random);
  rises(put, random);
  inks(put, random);
}
