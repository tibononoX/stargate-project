// The puddle jumper's nav as a picture (docs/jumper-plan/13-nav.md phase 1; glNavPane.ts shows it on its dashboard): in the HUD's style (hudPicture.ts, its
// colours and its cut panels): the system's bodies listed, each under what it goes round (navList.ts), a row lit under the mouse, the one picked outlined,
// the body whose pull holds the jumper and the target marked; and beside it the body picked, its card (lib/starMapCards.ts `bodyCard`), two icons under
// it: one setting it as the target or letting the target go, one opening the star system map on it (the owner, with a sketch: "Split the middle panel,
// move the target info panel on its right side and put two buttons under it: Set Target (Sets destination) and Map (opens the system map on that body)
// Leave them as icons"). All on one picture, laid out here, where the middle of the view finds what it is on (`navHit`). Pure but its drawing.
import type { BodyCard } from '../../lib/starMapCards.ts';
import { AMBER, BACK, BLUE, CYAN, FONT, GOLD, KHAKI, PALE_BLUE, cut, outline, say, type Box, type Ctx } from './hudPicture.ts';
import type { NavRow } from './navList.ts';

/** Its picture, px: the list on its left, the picked body's card on its right, its two icons under that. */
export const NAV_SIZE = { w: 1400, h: 520 } as const;
export const LIST: Box = { x: 16, y: 16, w: 620, h: 488 };
export const CARD: Box = { x: 668, y: 16, w: 716, h: 360 };
/** The list's rows: where the first is from the list's top, how tall each is, px; each step in so far. */
export const ROWS = { top: 66, high: 34, step: 26 } as const;
/** As many rows as the list shows at once. */
export const SHOWN = Math.floor((LIST.h - ROWS.top - 12) / ROWS.high);
/** Under the card, its two icons: the one setting the target, the one opening the map on the body. */
export const SET_ICON: Box = { x: CARD.x + CARD.w / 2 - 124, y: CARD.y + CARD.h + 22, w: 104, h: 104 };
export const MAP_ICON: Box = { x: CARD.x + CARD.w / 2 + 20, y: SET_ICON.y, w: 104, h: 104 };

/** What is on the nav: its rows, so far scrolled (rows), what the mouse is on; the body picked, the target, the body whose pull holds the jumper; the card; how far
 * each row's is, said, by its id. */
export type NavShow = { rows: readonly NavRow[]; scroll: number; hover: NavHit | null; picked: string | null; target: string | null; here: string | null; card: BodyCard | null; fars?: Readonly<Record<string, string>> };
/** What of it a point is on: a body's row, the icon setting the target, the one opening the map, else the list or the card. */
export type NavHit = { what: 'row'; id: string } | { what: 'target' } | { what: 'map' } | { what: 'list' } | { what: 'card' };

const inBox = (b: Box, x: number, y: number) => x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h;
/** Scrolled by so many rows, kept within the list. */
export const scrolled = (scroll: number, by: number, rows: number) => Math.max(0, Math.min(Math.max(0, rows - SHOWN), Math.round(scroll + by)));

/** What of the picture a point of it is on (px); none off its panels, and none on the card or its icons while there is none. */
export function navHit(show: NavShow, x: number, y: number): NavHit | null {
  if (inBox(LIST, x, y)) {
    const k = Math.floor((y - LIST.y - ROWS.top) / ROWS.high);
    const row = y >= LIST.y + ROWS.top && k < SHOWN ? show.rows[show.scroll + k] : undefined;
    return row ? { what: 'row', id: row.id } : { what: 'list' };
  }
  if (!show.card) return null;
  if (inBox(SET_ICON, x, y)) return { what: 'target' };
  if (inBox(MAP_ICON, x, y)) return { what: 'map' };
  return inBox(CARD, x, y) ? { what: 'card' } : null;
}

/** A panel cut at its corners, faintly tinted, outlined pale, as the HUD's; its name on a tab over it. */
function panel(c: Ctx, b: Box, name: string) {
  cut(c, b, 22);
  c.fillStyle = BACK.panel;
  c.fill();
  c.strokeStyle = KHAKI;
  c.lineWidth = 2;
  c.stroke();
  cut(c, { x: b.x - 6, y: b.y - 6, w: b.w + 12, h: b.h + 12 }, 26);
  c.strokeStyle = BLUE;
  c.lineWidth = 3;
  c.stroke();
  const tw = 150;
  outline(c, [[b.x + 24, b.y + 8], [b.x + 24 + tw, b.y + 8], [b.x + 12 + tw, b.y + 40], [b.x + 36, b.y + 40]]);
  c.fillStyle = BACK.tab;
  c.fill();
  c.fillStyle = PALE_BLUE;
  c.font = `700 19px ${FONT}`;
  c.textAlign = 'center';
  c.textBaseline = 'middle';
  c.fillText(name, b.x + 24 + tw / 2, b.y + 25);
}
/** The target's mark: a diamond with ticks out of its corners, so big about a point; filled once set. */
export function targetMark(c: Ctx, x: number, y: number, r: number, filled: boolean, colour = AMBER) {
  outline(c, [[x, y - r], [x + r, y], [x, y + r], [x - r, y]]);
  c.strokeStyle = colour;
  c.lineWidth = Math.max(2, r / 6);
  if (filled) {
    c.fillStyle = colour;
    c.globalAlpha *= 0.45;
    c.fill();
    c.globalAlpha /= 0.45;
  }
  c.stroke();
  c.beginPath();
  for (const [dx, dy] of [[0, -1], [1, 0], [0, 1], [-1, 0]] as const) {
    c.moveTo(x + dx * r * 1.25, y + dy * r * 1.25);
    c.lineTo(x + dx * r * 1.65, y + dy * r * 1.65);
  }
  c.stroke();
}
/** A line of text cut to so wide, ending in an ellipsis. */
function fitted(c: Ctx, s: string, wide: number): string {
  if (c.measureText(s).width <= wide) return s;
  let n = s.length;
  while (n > 1 && c.measureText(`${s.slice(0, n)}…`).width > wide) n--;
  return `${s.slice(0, n)}…`;
}
/** Words laid into lines so wide, at most so many, the last cut short. */
function lines(c: Ctx, s: string, wide: number, most: number): string[] {
  const out: string[] = [];
  let line = '';
  for (const word of s.split(' ')) {
    const next = line ? `${line} ${word}` : word;
    if (c.measureText(next).width <= wide || !line) line = next;
    else {
      out.push(line);
      line = word;
    }
  }
  if (line) out.push(line);
  return out.length > most ? [...out.slice(0, most - 1), fitted(c, out.slice(most - 1).join(' '), wide)] : out;
}

/** The nav on `c` (cleared first): its list, and beside it its card and icons, empty while no body is picked. */
export function drawNav(c: Ctx, show: NavShow) {
  c.clearRect(0, 0, NAV_SIZE.w, NAV_SIZE.h);
  c.save();
  c.lineJoin = 'round';
  list(c, show);
  card(c, show);
  icons(c, show);
  c.restore();
}

/** An icon under the card: its cut frame, lit while looked at, dim while there is no body to act on. */
function button(c: Ctx, b: Box, lit: boolean, on: boolean) {
  cut(c, b, 14);
  c.fillStyle = lit ? 'rgba(255, 190, 90, 0.25)' : BACK.tab;
  c.fill();
  c.strokeStyle = lit ? AMBER : on ? KHAKI : 'rgba(160, 150, 110, 0.4)';
  c.lineWidth = 2.5;
  c.stroke();
}
/** Its two icons: a crosshair setting the picked body as the target (filled once it is), an orbit opening the star system map on it. */
function icons(c: Ctx, show: NavShow) {
  const on = !!show.card;
  c.save();
  c.globalAlpha *= on ? 1 : 0.4;
  const set = on && show.target === show.picked;
  const [sx, sy] = [SET_ICON.x + SET_ICON.w / 2, SET_ICON.y + SET_ICON.h / 2];
  button(c, SET_ICON, on && show.hover?.what === 'target', on);
  c.strokeStyle = AMBER;
  c.fillStyle = AMBER;
  c.lineWidth = 4;
  c.beginPath();
  c.arc(sx, sy, 24, 0, 2 * Math.PI);
  c.stroke();
  c.beginPath();
  for (const [dx, dy] of [[0, -1], [1, 0], [0, 1], [-1, 0]] as const) {
    c.moveTo(sx + dx * 14, sy + dy * 14);
    c.lineTo(sx + dx * 36, sy + dy * 36);
  }
  c.stroke();
  c.beginPath();
  c.arc(sx, sy, set ? 10 : 4, 0, 2 * Math.PI);
  c.fill();
  const [mx, my] = [MAP_ICON.x + MAP_ICON.w / 2, MAP_ICON.y + MAP_ICON.h / 2];
  button(c, MAP_ICON, on && show.hover?.what === 'map', on);
  c.strokeStyle = PALE_BLUE;
  c.fillStyle = PALE_BLUE;
  c.lineWidth = 3;
  c.beginPath();
  c.ellipse(mx, my, 36, 15, -0.35, 0, 2 * Math.PI);
  c.stroke();
  c.beginPath();
  c.arc(mx, my, 11, 0, 2 * Math.PI);
  c.fill();
  c.fillStyle = GOLD;
  c.beginPath();
  c.arc(mx + 36 * Math.cos(-0.35) * Math.cos(0.9) - 15 * Math.sin(-0.35) * Math.sin(0.9), my + 36 * Math.sin(-0.35) * Math.cos(0.9) + 15 * Math.cos(-0.35) * Math.sin(0.9), 6, 0, 2 * Math.PI);
  c.fill();
  c.restore();
}

function list(c: Ctx, show: NavShow) {
  const b = LIST;
  panel(c, b, 'NAV');
  c.save();
  c.beginPath();
  c.rect(b.x, b.y + ROWS.top - 4, b.w, SHOWN * ROWS.high + 8);
  c.clip();
  c.textBaseline = 'middle';
  for (let k = 0; k < SHOWN; k++) {
    const row = show.rows[show.scroll + k];
    if (!row) break;
    const y = b.y + ROWS.top + k * ROWS.high;
    const lit = show.hover?.what === 'row' && show.hover.id === row.id;
    const picked = show.picked === row.id;
    if (lit || picked) {
      cut(c, { x: b.x + 14, y: y + 2, w: b.w - 52, h: ROWS.high - 4 }, 8);
      if (lit) {
        c.fillStyle = 'rgba(80, 175, 255, 0.2)';
        c.fill();
      }
      if (picked) {
        c.strokeStyle = BLUE;
        c.lineWidth = 2;
        c.stroke();
      }
    }
    const x = b.x + 30 + row.depth * ROWS.step;
    // (What it goes round joined to it by a short line in.)
    if (row.depth > 1) {
      c.strokeStyle = 'rgba(140, 205, 255, 0.35)';
      c.lineWidth = 1.5;
      c.beginPath();
      c.moveTo(x - ROWS.step + 8, y + 4);
      c.lineTo(x - ROWS.step + 8, y + ROWS.high / 2);
      c.lineTo(x - 6, y + ROWS.high / 2);
      c.stroke();
    }
    c.textAlign = 'left';
    c.font = `700 ${row.depth > 1 ? 19 : 22}px ${FONT}`;
    c.fillStyle = row.star ? 'rgb(255, 214, 150)' : row.gate || row.place ? CYAN : row.depth > 1 ? PALE_BLUE : GOLD;
    const name = fitted(c, row.name, 330);
    say(c, name, x, y + ROWS.high / 2);
    const nameWide = c.measureText(name).width;
    // (How far it is, on the right, before its marks.)
    const farAt = b.x + b.w - 122;
    const far = show.fars?.[row.id];
    let room = farAt - (x + nameWide + 14);
    if (far) {
      c.font = `700 17px ${FONT}`;
      c.fillStyle = row.depth > 1 ? PALE_BLUE : GOLD;
      c.textAlign = 'right';
      c.fillText(far, farAt, y + ROWS.high / 2 + 1);
      c.textAlign = 'left';
      room -= c.measureText(far).width + 14;
    }
    if (row.kind && room > 60) {
      c.font = `500 16px ${FONT}`;
      c.fillStyle = KHAKI;
      c.fillText(fitted(c, row.kind, room), x + nameWide + 14, y + ROWS.high / 2 + 1);
    }
    // (Its marks on the right: where the jumper is, the target.)
    const right = b.x + b.w - 70;
    if (show.here === row.id) {
      c.strokeStyle = CYAN;
      c.lineWidth = 2.5;
      c.beginPath();
      c.arc(right, y + ROWS.high / 2, 8, 0, 2 * Math.PI);
      c.stroke();
      c.fillStyle = CYAN;
      c.beginPath();
      c.arc(right, y + ROWS.high / 2, 3, 0, 2 * Math.PI);
      c.fill();
    }
    if (show.target === row.id) targetMark(c, right - 30, y + ROWS.high / 2, 9, true);
  }
  c.restore();
  // (Its scroll bar, where there are more than it shows.)
  if (show.rows.length > SHOWN) {
    const [top, tall] = [b.y + ROWS.top, SHOWN * ROWS.high];
    c.fillStyle = 'rgba(140, 205, 255, 0.15)';
    c.fillRect(b.x + b.w - 26, top, 6, tall);
    c.fillStyle = PALE_BLUE;
    c.fillRect(b.x + b.w - 26, top + (tall * show.scroll) / show.rows.length, 6, Math.max(18, (tall * SHOWN) / show.rows.length));
  }
}

function card(c: Ctx, show: NavShow) {
  const b = CARD;
  panel(c, b, 'INFO');
  c.textBaseline = 'alphabetic';
  c.textAlign = 'left';
  const info = show.card;
  if (!info) {
    c.font = `500 18px ${FONT}`;
    c.fillStyle = KHAKI;
    c.fillText('NO BODY PICKED', b.x + 28, b.y + 80);
    return;
  }
  const wide = b.w - 56;
  c.font = `700 28px ${FONT}`;
  c.fillStyle = PALE_BLUE;
  say(c, fitted(c, info.title.toUpperCase(), wide), b.x + 28, b.y + 76);
  c.font = `500 18px ${FONT}`;
  c.fillStyle = KHAKI;
  c.fillText(fitted(c, info.kind, wide), b.x + 28, b.y + 102);
  // (Its figures, each by its name, as many as fit.)
  c.textAlign = 'left';
  let y = b.y + 134;
  for (const row of info.rows) {
    c.fillStyle = PALE_BLUE;
    const label = row.label.toUpperCase();
    c.font = `500 17px ${FONT}`;
    const said = lines(c, row.value, wide - 190, 2);
    if (y + 22 * said.length > b.y + b.h - 14) break;
    c.font = `700 14px ${FONT}`;
    c.fillText(fitted(c, label, 176), b.x + 28, y);
    c.font = `500 17px ${FONT}`;
    c.fillStyle = GOLD;
    said.forEach((s, i) => say(c, s, b.x + 214, y + i * 22));
    y += 22 * said.length + 6;
  }
}
