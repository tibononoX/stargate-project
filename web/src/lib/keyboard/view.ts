// How the SGC's keyboard is seen as the dialling panel (features/KeyboardFace.tsx): on a desk, by someone sitting at it, the gate room before
// them; on a phone from nearly above. Which keyboard a window has (lib/keyboard/layout.ts), how big, and the address book on its left. Pure.
import { posed, poseFrom, type Pose } from '../dhd/pose.ts';
import { BESIDE, LOWER, PHONE, TAB, bookIn, sideIn, type Book, type Spot } from '../dhd/view.ts';
import type { Rect } from '../glSurface.ts';
import { KEY_M, boardOf, type Board, type BoardKind, type Cap } from './layout.ts';
import { capSpot, caseOutline } from './mesh.ts';

type V3 = readonly [number, number, number];

/** The panel: which keyboard, its height (px: the desk's), how it is seen, the drawing's box, where the desk ends (m), the address book (null: over it), the planet's panel on the other side (null: no room), and how big the SGC's display of the address is while it is up (app.css --sgc-display; 0: gone). */
export type BoardPanel = { kind: BoardKind; width: number; height: number; pose: Pose; box: Rect; deskBack: number; book: Book | null; side: Book | null; display: number };

/** The whole keyboard where its keys would be at least this wide, px, its main block where they would; never wider than that; `least`: as small as a lower drawer (lib/dhd/view.ts `LOWER`) makes them. */
const KEYS = { whole: 35, main: 34, most: 58, least: 33 } as const;
/** The address book's share of the window, at most so many px kept for it (it takes more where there is more). */
const BOOK = { share: 0.26, kept: 400 } as const;
/** The SGC's display (app.css .displayContainer): how tall it is, px, and how far from the window's top, of its height. */
const DISPLAY = { tall: 425, from: 0.015 } as const;
/** What is kept free over it (the desk behind it), under it and at its sides, px. */
const ROOM = { over: 34, under: 12, side: 12 } as const;

const boards = Object.fromEntries((['full', 'main', 'pad'] as const).map((k) => [k, boardOf(k, [])])) as Record<BoardKind, Board>;

/** The eye, `raised` over the desk (radians), `distance` from the keyboard's middle, m. */
function seenFrom(raised: number, distance: number, cx: number, cy: number, focal: number): Pose {
  const [s, c] = [Math.sin(raised), Math.cos(raised)];
  return poseFrom([0, s * distance, c * distance], [1, 0, 0], [0, c, -s], [0, -s, -c], cx, cy, focal);
}

function bounds(pose: Pose, places: readonly V3[]) {
  const on = places.map((p) => posed(pose, p));
  const [xs, ys] = [on.map((p) => p[0]), on.map((p) => p[1])];
  return { x0: Math.min(...xs), x1: Math.max(...xs), y0: Math.min(...ys), y1: Math.max(...ys) };
}

/** One keyboard laid out in a window: its focal, half its width on the screen, and what it needs. */
function fit(kind: BoardKind, wide: number, tall: number) {
  const eye = { full: [1.17, 1], main: [1.17, 0.85], pad: [1.42, 0.6] }[kind] as [number, number];
  const unit = seenFrom(eye[0], eye[1], 0, 0, 1);
  const at = bounds(unit, caseOutline(boards[kind]));
  const key = KEY_M / eye[1];
  const focal = Math.min(wide / (at.x1 - at.x0), tall / (at.y1 - at.y0), KEYS.most / key);
  return { kind, eye, at, focal, key: focal * key };
}

/** The keyboard laid out in a window of this size. */
export function boardPanel(width: number, height: number): BoardPanel {
  const phone = width < PHONE;
  const room = phone ? height : Math.round(Math.max(0.46 * height, Math.min(300, 0.66 * height)));
  // (A low window's menu comes down beside the book: lib/dhd/view.ts.)
  const nav = !phone && height - room < 150 ? 32 : 0;
  const left = phone ? 0 : Math.max(BESIDE + nav, Math.min(BOOK.kept, BOOK.share * width));
  const over = phone ? TAB + 4 : ROOM.over;
  const under = phone ? 4 : ROOM.under;
  const wide = width - left - (phone ? 4 : 2 * ROOM.side);
  const tall = (phone ? 0.62 * height : room) - over - under;
  // The whole of it, else its main block; its symbols alone where theirs would be bigger than keys that small.
  const [whole, main, pad] = [fit('full', wide, tall), fit('main', wide, tall), fit('pad', wide, tall)];
  const f = phone ? pad : whole.key >= KEYS.whole ? whole : main.key >= KEYS.main || main.key >= pad.key ? main : pad;
  // The drawer is as tall as it must be; on a computer lower, as the DHD's is, but for a low window's.
  const deep = f.at.y1 - f.at.y0;
  if (!phone) {
    const lower = Math.max(LOWER * (f.focal * deep + over + under), Math.min(290, 0.66 * height));
    f.focal = Math.min(f.focal, Math.max((lower - over - under) / deep, (f.focal * KEYS.least) / f.key));
  }
  const tallness = Math.round(f.focal * deep) + over + under;
  const half = (f.focal * (f.at.x1 - f.at.x0)) / 2;
  // In the middle, or as near to it as the address book lets it be.
  const cx = Math.max(width / 2, left + ROOM.side * (phone ? 0 : 1) + half);
  const cy = over - f.at.y0 * f.focal;
  const pose = seenFrom(f.eye[0], f.eye[1], cx, cy, f.focal);
  // Where the desk ends: at the drawer's top.
  let [a, b] = [-3, 0];
  for (let i = 0; i < 40; i++) {
    const m = (a + b) / 2;
    if (posed(pose, [0, 0, m])[1] < 0) a = m;
    else b = m;
  }
  return { kind: f.kind, width, height: tallness, pose, box: { x: 0, y: 0, w: width, h: tallness }, deskBack: b, book: phone ? null : bookIn(cx - half, nav), side: phone ? null : sideIn(width, width - cx - half, height - tallness), display: phone ? 0 : Math.min(1, (height * (1 - DISPLAY.from) - tallness - 6) / DISPLAY.tall) };
}

/** A key's button over it. */
export function capButton(pose: Pose, board: Board, cap: Cap): Spot {
  const points = capSpot(board, cap).map((p) => posed(pose, p));
  const [xs, ys] = [points.map((p) => p[0]), points.map((p) => p[1])];
  const [x0, y0] = [Math.min(...xs), Math.min(...ys)];
  const px = (v: number) => `${Math.round(v * 10) / 10}px`;
  return { left: x0, top: y0, width: Math.max(...xs) - x0, height: Math.max(...ys) - y0, shape: `polygon(${points.map(([x, y]) => `${px(x - x0)} ${px(y - y0)}`).join(', ')})` };
}
