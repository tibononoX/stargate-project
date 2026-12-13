// The DHD used by hand in Play in 3D (the owner's request, 2026-12-12; docs/DHD_PLAN.md, "Used by hand in Play in 3D"). Its key (F) tapped beside it: the camera goes over its
// dial, as the 2D game's panel has it (lib/dhd/view.ts), the mouse free to press its symbols one by one; but through his eyes, the symbol in the middle of
// the view is pressed, the camera where it is. Held, as in Star Citizen: the mouse appears and the view only follows it a little, to press them from where
// one is; let go, the mouse turns the view again. What the key asks, where the camera goes, which of its keys is under the mouse. In metres, y up, z
// towards the viewer from the gate's plane, as rig.ts. Pure, tested (test/cameraDhd.test.ts).
import { HEAD, KEY_HEIGHT, around, dialHeight, type DhdKey } from '../../lib/dhd/layout.ts';
import { DIAL_FOOT, DOME, STANDS } from '../../lib/dhd/mesh.ts';
import { toHead, toWorld, type DhdPlace } from '../../lib/dhd/place.ts';
import { BESIDE, HEAD_OUTLINE, PHONE, bookIn } from '../../lib/dhd/view.ts';

type V3 = readonly [number, number, number];
export type Size = { w: number; h: number };
/** The eye as the camera has it (rig.ts eyeFor): `level`, how far down the view what it looks straight at is (0 its top, 1 its foot); `roll`, its up leaning to its right (bob.ts; none: 0). */
export type Eye = { x: number; y: number; z: number; pitch: number; yaw: number; level: number; roll?: number };
/** A part of it one presses: a key (its place in the layout's order), or the dome, its red button. */
export type Part = number | 'dome';

// ------------------------------------------------------------------------------------------------ its key

/** Held longer than this, it asks for the mouse where one is; let go sooner, it is tapped: for the camera over the dial, or through his eyes for the symbol one looks at, ms. */
export const HOLD = 220;
/** How the DHD is used: not; the mouse there while its key is held; the camera over its dial, until one leaves it. */
export type Using = 'no' | 'held' | 'dial';
/** `since`: when its key went down (ms), null: it isn't, or that press is spent; `there`: the DHD was within reach as it did; `taps`: tapped this very beat through his eyes, to press what is in the middle of the view. */
export type Use = { using: Using; since: number | null; there: boolean; taps: boolean };
export const UNUSED: Use = { using: 'no', since: null, there: false, taps: false };
/** How far from it one is, beside it: within reach, or near enough to stay over its dial (come to it running, one stops a little past it). */
export type Near = 'reach' | 'beside' | null;

/** Its key, each beat: `pressed` since the last one, `down` now; how near the DHD is; `eyes`: one sees through his eyes, and the camera never goes over the dial (the owner's request, 2026-12-12). */
export function used(u: Use, now: number, key: { pressed: boolean; down: boolean }, near: Near, eyes: boolean): Use {
  // Over the dial, its key takes the camera back at once.
  if (u.using === 'dial') return near && !key.pressed ? u : UNUSED;
  const { since, there } = key.pressed ? { since: now, there: near === 'reach' } : u;
  if (since === null) return UNUSED;
  if (key.down) return { using: u.using === 'held' || now - since >= HOLD ? 'held' : 'no', since, there, taps: false };
  if (u.using === 'held') return UNUSED;
  if (eyes) return near || there ? { ...UNUSED, there, taps: true } : UNUSED;
  return there ? { ...UNUSED, using: 'dial' } : UNUSED;
}

/**
 * Its key tapped through his eyes, within reach, on its red button: the DHD wholly idle (the gate shut, nothing pressed on it), the address book opens, the
 * mouse there to pick an address or press its symbols (the owner's request, 2026-12-13); else what is looked at is pressed.
 */
export const opensBook = (u: Use, part: Part | null, idle: boolean, reached: boolean): boolean => u.taps && part === 'dome' && idle && reached;
/**
 * Whether the view turns a little after the mouse, as in Star Citizen: only while its key is held with nothing open over the view; a menu open (the address
 * book), the mouse its key brings moves alone, the camera held as it is (the owner's rule, 2026-12-13).
 */
export const follows = (u: Use, menu: boolean): boolean => u.using === 'held' && !menu;

/** A control hint: how its key is used, the key (as the keyboard names it; on a controller, its button), what it does. Shown in the view's bottom right corner. */
export type Hint = { how: 'Press' | 'Hold'; key: string; pad: string; what: string };
/**
 * What its key (`use`) would do beside the DHD now, and only that (the owner's rule, 2026-12-13: a hint shows as its key is ready, not all at once): from behind
 * him, the DHD used; through his eyes, what is `aimed` at (a symbol that can be pressed, or the red button: the address book while the DHD is wholly idle), else
 * the mouse, its key held.
 */
export function dhdHints({ eyes, idle, aimed, use }: { eyes: boolean; idle: boolean; aimed: Part | null; use: string }): Hint[] {
  const press = (what: string): Hint => ({ how: 'Press', key: use, pad: 'X', what });
  if (!eyes) return [press('to use the DHD')];
  if (aimed === 'dome') return [press(idle ? 'for the address book' : 'to press the red button')];
  if (aimed !== null) return [press('to press the symbol')];
  return [{ how: 'Hold', key: use, pad: 'X', what: 'for the mouse' }];
}

// ------------------------------------------------------------------------------------------------ what is under the mouse

/** The way seen at a point of the view (px from its top left corner), one metre ahead; `focal`: px a metre, a metre off. */
export function wayAt(eye: Eye, focal: number, { w, h }: Size, x: number, y: number): V3 {
  const [cr, sr] = [Math.cos(eye.roll ?? 0), Math.sin(eye.roll ?? 0)];
  const [across, up] = [(x - w / 2) / focal, (eye.level * h - y) / focal];
  const [a, b] = [across * cr + up * sr, up * cr - across * sr];
  const [c, s] = [Math.cos(eye.pitch), Math.sin(eye.pitch)];
  const [ca, sa] = [Math.cos(eye.yaw), Math.sin(eye.yaw)];
  // (Its right, its up, what is behind it: glTrial.ts's axes.)
  return [ca * a - sa * s * b - sa * c, c * b - s, -sa * a - ca * s * b - ca * c];
}

const TURN = 2 * Math.PI;
/** The dome's round top as a ball: how much taller it is made. */
const ROUND = HEAD.dome / DOME.rise;
/** Over the dome's collar, as the 2D panel's red button goes (layout.ts domeOutline). */
const COLLAR = HEAD.inner.y0 + 0.02;

/** Which part of the DHD standing there is at a point of the view; none: null. No press falls between two keys of a ring: each takes its whole share. */
export function partAt(eye: Eye, focal: number, size: Size, place: DhdPlace, keys: readonly DhdKey[], x: number, y: number): Part | null {
  const from = toHead(place, [eye.x - place.x, eye.y - place.y - STANDS, eye.z - place.z]);
  const way = toHead(place, wayAt(eye, focal, size, x, y));
  // (Only from above its dial.)
  if (way[1] > -1e-4 || from[1] < HEAD.inner.y0) return null;
  const at = (t: number): V3 => [from[0] + t * way[0], from[1] + t * way[1], from[2] + t * way[2]];
  let [found, near]: [Part | null, number] = [null, Infinity];
  const over = (COLLAR - from[1]) / way[1];
  const [cx, , cz] = at(over);
  if (Math.hypot(cx, cz) <= HEAD.collar) [found, near] = ['dome', over];
  // The dome, over its collar: where the way goes into it.
  const [oy, wy] = [(from[1] - DOME.base) * ROUND, way[1] * ROUND];
  const a = way[0] ** 2 + wy ** 2 + way[2] ** 2;
  const b = from[0] * way[0] + oy * wy + from[2] * way[2];
  const d = b * b - a * (from[0] ** 2 + oy ** 2 + from[2] ** 2 - HEAD.dome ** 2);
  if (d >= 0) {
    const t = (-b - Math.sqrt(d)) / a;
    if (t > 0 && t < near && at(t)[1] >= DOME.base) [found, near] = ['dome', t];
  }
  for (const ring of ['inner', 'outer'] as const) {
    const { r0, r1 } = HEAD[ring];
    // (The rings slope a little: the height looked for again where the way comes to it, four times over.)
    let t = 0;
    let r = (r0 + r1) / 2;
    for (let i = 0; i < 4; i++) {
      t = (dialHeight(ring, Math.min(r1, Math.max(r0, r))) + KEY_HEIGHT - from[1]) / way[1];
      const [px, , pz] = at(t);
      r = Math.hypot(px, pz);
    }
    if (t <= 0 || t >= near || r < r0 || r > r1) continue;
    const [px, , pz] = at(t);
    const angle = Math.atan2(-px, pz);
    const k = keys.findIndex((key) => key.ring === ring && Math.abs((((angle - key.angle) % TURN) + 1.5 * TURN) % TURN - TURN / 2) <= key.half + 1e-9);
    if (k >= 0) [found, near] = [k, t];
  }
  return found;
}

// ------------------------------------------------------------------------------------------------ the view following the mouse, its key held

/**
 * Its key held, the view follows the mouse a little (the owner's request, 2026-12-12: not rigid, "more of a sticky feel"): this much of the way from where
 * it looks to what the mouse is on, softly, in so many seconds; the mouse stuck meanwhile to what it is on.
 */
export const STICKS = { share: 0.28, takes: 0.5 };
/** How far round (to the left) and down a way goes, from where an eye looks, radians. */
export function asideOf(eye: Pick<Eye, 'yaw' | 'pitch'>, way: V3): [round: number, down: number] {
  const round = Math.atan2(-way[0], -way[2]) - eye.yaw;
  return [Math.atan2(Math.sin(round), Math.cos(round)), Math.atan2(-way[1], Math.hypot(way[0], way[2])) - eye.pitch];
}

// ------------------------------------------------------------------------------------------------ the camera over its dial

/**
 * Where the camera goes: about as the 2D game's panel sees the dial on a computer (lib/dhd/view.ts: 0.84 radians over it, and it leans 0.54), no key
 * smaller than there, but from a little to its side and a little nearer, so that the gate is seen beyond it, four of its chevrons lighting as one dials.
 * So far over the level from its middle, so far from it (m), so far round from its front (radians, to its right); how much of the view's height the dial
 * takes, how much is left under it; how long it takes to go there, s.
 */
export const DIAL = { up: 0.35, far: 1.35, round: -0.6, tall: 0.46, under: 0.05, takes: 0.75 };
/** The dial's middle, a little over the dish: what it looks at. */
const MIDDLE: V3 = [0, 0.06, 0];
/** Its outline: its foot, its keys' outer edge, its dome's top. */
const OUTLINE: readonly V3[] = [...Array.from({ length: 48 }, (_, i) => [DIAL_FOOT, { r: HEAD.outer.r1, y: HEAD.outer.y1 + KEY_HEIGHT }].map(({ r, y }): V3 => {
  const [x, z] = around(r, (i / 48) * TURN);
  return [x, y, z];
})).flat(), [0, DOME.base + DOME.rise, 0]];

/** Where a place of the world is on the view, px. */
export function seenAt(eye: Eye, focal: number, { w, h }: Size, [x, y, z]: V3): [number, number] {
  const [dx, dy, dz] = [x - eye.x, y - eye.y, z - eye.z];
  const [c, s] = [Math.cos(eye.pitch), Math.sin(eye.pitch)];
  const [ca, sa] = [Math.cos(eye.yaw), Math.sin(eye.yaw)];
  const far = -(sa * c * dx + s * dy + ca * c * dz);
  const [a, b] = [(ca * dx - sa * dz) / far, (-sa * s * dx + c * dy - ca * s * dz) / far];
  const [cr, sr] = [Math.cos(eye.roll ?? 0), Math.sin(eye.roll ?? 0)];
  return [w / 2 + focal * (a * cr - b * sr), eye.level * h - focal * (b * cr + a * sr)];
}

/** The box on the view that some places of the DHD's take, px. */
type Box = { x0: number; x1: number; y0: number; y1: number };
function boxOf(eye: Eye, focal: number, size: Size, place: DhdPlace, points: readonly V3[]): Box {
  const at = points.map((p) => seenAt(eye, focal, size, toWorld(place, p)));
  const [xs, ys] = [at.map((p) => p[0]), at.map((p) => p[1])];
  return { x0: Math.min(...xs), x1: Math.max(...xs), y0: Math.min(...ys), y1: Math.max(...ys) };
}

/**
 * The eye over the dial of the DHD standing there, its `focal` (px a metre, a metre off), in a view so big, room left on its left for the address book
 * (but on a phone); and the box the dial takes there, px.
 */
export function overDial(place: DhdPlace, size: Size): { eye: Eye; focal: number; box: Box } {
  const [x, y, z] = toWorld(place, MIDDLE);
  const yaw = place.turn + DIAL.round;
  const c = Math.cos(DIAL.up) * DIAL.far;
  const eye: Eye = { x: x + Math.sin(yaw) * c, y: y + Math.sin(DIAL.up) * DIAL.far, z: z + Math.cos(yaw) * c, pitch: DIAL.up, yaw, level: 0 };
  const unit = boxOf(eye, 1, { w: 0, h: 0 }, place, OUTLINE);
  const focal = Math.min((DIAL.tall * size.h) / (unit.y1 - unit.y0), (size.w / 2 - (size.w < PHONE ? 4 : BESIDE)) / Math.max(-unit.x0, unit.x1));
  const there = { ...eye, level: 1 - DIAL.under - (unit.y1 * focal) / size.h };
  return { eye: there, focal, box: boxOf(there, focal, size, place, OUTLINE) };
}

/** How far down the view the address book begins, beside the dial and down to its foot. */
const BOOK = 0.3;
type Place = { left: number; width: number; top: number; height: number };
/** Where the address book goes, px: on the DHD's left, clear of its rim where there is room, else of its dial; null: a phone, none. */
export function bookBeside(place: DhdPlace, size: Size): Place | null {
  if (size.w < PHONE) return null;
  const { eye, focal, box } = overDial(place, size);
  const { left, width } = bookIn(Math.max(BESIDE, Math.min(box.x0, boxOf(eye, focal, size, place, HEAD_OUTLINE).x0)));
  const top = Math.round(Math.min(box.y0, BOOK * size.h));
  return { left, width, top, height: Math.round(box.y1) - top };
}
/** Where it goes opened by its key, wherever one is: the same place, so that it stays there as the camera goes over the dial; on a phone, over the view. */
export const bookAside = (place: DhdPlace, size: Size): Place =>
  bookBeside(place, size) ?? { left: 8, width: Math.min(300, size.w - 16), top: Math.round(BOOK * size.h), height: Math.round(0.6 * size.h) };

/**
 * The address book: shut; open by its key, anywhere, until that is pressed again (the owner's request, 2026-12-12); or by itself over the dial, until one
 * leaves it (as the 2D game has it there whenever its DHD is up); or by the interaction key at a DHD wholly idle, through his eyes, the mouse there to use it, until
 * one goes out of its reach (the owner's request, 2026-12-13). Opened by its own key it is only seen: the view and his going as ever, no mouse.
 */
export type Book = 'shut' | 'key' | 'dial' | 'dhd';
/** What becomes of it as its key is pressed, as the camera goes over the dial, and as it leaves it; as the DHD's key opens it, and as one goes out of its reach. */
export function bookAfter(was: Book, what: 'key' | 'over' | 'left' | 'dhd' | 'away'): Book {
  if (what === 'key') return was === 'shut' ? 'key' : 'shut';
  if (what === 'over') return was === 'shut' ? 'dial' : was;
  if (what === 'dhd') return was === 'shut' ? 'dhd' : was;
  if (what === 'away') return was === 'dhd' ? 'shut' : was;
  return was === 'dial' ? 'shut' : was;
}

/** The eye on its way from one place to another (0 the first, 1 the second), turning the short way round. */
export function between(a: Eye, b: Eye, k: number): Eye {
  const go = (from: number, to: number) => from + (to - from) * k;
  const turn = Math.atan2(Math.sin(b.yaw - a.yaw), Math.cos(b.yaw - a.yaw));
  return { x: go(a.x, b.x), y: go(a.y, b.y), z: go(a.z, b.z), pitch: go(a.pitch, b.pitch), yaw: a.yaw + turn * k, level: go(a.level, b.level), roll: go(a.roll ?? 0, b.roll ?? 0) };
}

/** Whether whoever stands beside the DHD is on that eye's side of it: in the way of its dial, or too big beside it. */
export const inTheWay = (eye: Pick<Eye, 'x' | 'z'>, place: Pick<DhdPlace, 'x' | 'z'>, who: { x: number; z: number }): boolean =>
  (who.x - place.x) * (eye.x - place.x) + (who.z - place.z) * (eye.z - place.z) > 0;
