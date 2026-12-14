// The puddle jumper's HUD as a picture (glHudPane.ts shows it on its dashboard, before each pilot's seat; the owner, 2026-12-14: "Rework the Hud to be in this
// style" with a still of the show's, "It shouldn't obscure the view tho", "the hud should be physicalized and "mounted"/"displayed" on the dashboard's
// itself"): a thin blue frame notched above and below; its panels cut at the corners, faintly tinted, outlined pale, each named on a small tab under it;
// figures gold, graphics cyan. Its artificial horizon, its 3D diagram of where it goes and what pushes it, its speed's recent plot, its throttle's level,
// its numbers. Drawn here, not copied. Its coming on as the show's (the owner's clip): a shimmer across it, the panel snapping in streaked, then what is
// in it filling in, its plot's bars growing one by one, its lines typed in; going off, it fades. Drawn with canvas 2D onto its picture's canvas (the scene
// draws it with WebGL: glHudPane.ts). Pure but its drawing.
import type { Hud } from './jumperHud.ts';
import { LIGHT } from './space.ts';

/** Its picture, px. */
export const HUD_SIZE = { w: 1024, h: 352 } as const;
/** How long each step of its coming on lasts, s: the shimmer across, the snapping in, the filling in; going off. */
export const COMING = { shimmer: 0.25, snap: 0.15, fill: 0.7, off: 0.25 } as const;
/** How many of its speed's last moments its plot shows, and how often one is taken, s. */
export const PLOT = { bars: 24, every: 0.25 } as const;

export const BLUE = 'rgb(80, 175, 255)';
export const PALE_BLUE = 'rgba(140, 205, 255, 0.95)';
export const GOLD = 'rgb(236, 212, 122)';
export const CYAN = 'rgb(70, 225, 240)';
export const KHAKI = 'rgba(205, 200, 140, 0.7)';
/** What it is busy with that one should know, its own mark. */
export const AMBER = 'rgb(255, 190, 90)';
/** What is behind its panels and its frame, dark enough to read it over a bright day (the owner: "make the hud more readable (more background maybe?)"). */
export const BACK = { panel: 'rgba(30, 30, 12, 0.62)', frame: 'rgba(6, 16, 30, 0.5)', tab: 'rgba(14, 42, 80, 0.75)' } as const;
export const FONT = "'Exo 2', sans-serif";

export type Ctx = OffscreenCanvasRenderingContext2D | CanvasRenderingContext2D;
export type Box = { x: number; y: number; w: number; h: number };
/** The panels: the horizon, the diagram, the plot, the throttle's level, the numbers. */
const PANELS = {
  attitude: { x: 36, y: 46, w: 206, h: 206 },
  vector: { x: 258, y: 46, w: 206, h: 206 },
  plot: { x: 480, y: 46, w: 196, h: 206 },
  throttle: { x: 692, y: 46, w: 34, h: 206 },
  data: { x: 742, y: 46, w: 246, h: 206 },
} as const satisfies Record<string, Box>;
const TABS: readonly [keyof typeof PANELS, string][] = [['attitude', 'ATTITUDE'], ['vector', 'VECTOR'], ['plot', 'PLOT'], ['throttle', 'THR'], ['data', 'FLIGHT DATA']];

/** Its state as it is shown: how long since it came on (s), how long since it went off (none: on). */
export type Showing = { since: number; off: number | null };

export const clamp = (v: number) => Math.min(1, Math.max(0, v));

/** A closed outline through `points`. */
export function outline(c: Ctx, points: readonly (readonly [number, number])[]) {
  c.beginPath();
  points.forEach(([x, y], i) => (i ? c.lineTo(x, y) : c.moveTo(x, y)));
  c.closePath();
}
/** A box with its corners cut so much. */
export const cut = (c: Ctx, b: Box, k: number) =>
  outline(c, [[b.x + k, b.y], [b.x + b.w - k, b.y], [b.x + b.w, b.y + k], [b.x + b.w, b.y + b.h - k], [b.x + b.w - k, b.y + b.h], [b.x + k, b.y + b.h], [b.x, b.y + b.h - k], [b.x, b.y + k]]);
/** Its frame: notched in the middle above and below, `inset` px in. */
function frame(c: Ctx, inset: number) {
  const [w, h, i] = [HUD_SIZE.w, HUD_SIZE.h, inset];
  const [l, r] = [w * 0.33, w * 0.67];
  outline(c, [[10 + i, 18 + i], [l + i * 0.5, 18 + i], [l + 14, 4 + i], [r - 14, 4 + i], [r - i * 0.5, 18 + i], [w - 10 - i, 18 + i], [w - 4 - i, 26 + i], [w - 4 - i, h - 26 - i], [w - 10 - i, h - 18 - i], [r - i * 0.5, h - 18 - i], [r - 14, h - 4 - i], [l + 14, h - 4 - i], [l + i * 0.5, h - 18 - i], [10 + i, h - 18 - i], [4 + i, h - 26 - i], [4 + i, 26 + i]]);
}

/** Its text, typed in as far as `shown` (0 to 1). */
export const typed = (s: string, shown: number) => s.slice(0, Math.ceil(s.length * clamp(shown)));
/** Text, edged dark to stand out from whatever is behind. */
export function say(c: Ctx, s: string, x: number, y: number) {
  c.save();
  c.strokeStyle = 'rgba(0, 0, 0, 0.75)';
  c.lineWidth = 4;
  c.lineJoin = 'round';
  c.strokeText(s, x, y);
  c.restore();
  c.fillText(s, x, y);
}

/**
 * The HUD now on `c` (cleared first): `hud` its numbers, `plot` its speed's last moments (m/s, oldest first), `show` how far it has come on or gone off.
 * Nothing drawn (cleared) once it has gone off.
 */
export function drawHud(c: Ctx, hud: Hud, plot: readonly number[], show: Showing) {
  const { w, h } = HUD_SIZE;
  c.clearRect(0, 0, w, h);
  const t = show.since;
  const fading = show.off === null ? 1 : clamp(1 - show.off / COMING.off);
  if (fading <= 0) return;
  c.save();
  c.globalAlpha = fading;
  c.lineJoin = 'round';
  // (Coming on: a shimmer across the glass first.)
  if (t < COMING.shimmer) {
    const x = (t / COMING.shimmer) * w;
    const g = c.createLinearGradient(x - 90, 0, x + 90, 0);
    g.addColorStop(0, 'rgba(150, 210, 255, 0)');
    g.addColorStop(0.5, 'rgba(190, 230, 255, 0.45)');
    g.addColorStop(1, 'rgba(150, 210, 255, 0)');
    c.fillStyle = g;
    c.fillRect(0, 0, w, h);
    c.restore();
    return;
  }
  // (Then the panel snapping in, streaked across; then what is in it filling in.)
  const snap = t < COMING.shimmer + COMING.snap ? (t - COMING.shimmer) / COMING.snap : 1;
  const fill = clamp((t - COMING.shimmer - COMING.snap) / COMING.fill);
  const ghosts = snap < 1 ? [-46, -22, 22, 46].map((dx) => [dx, 0.22 * (1 - snap)] as const) : [];
  for (const [dx, a] of [...ghosts, [0, snap < 1 ? 0.6 + 0.4 * snap : 1] as const]) {
    c.save();
    c.globalAlpha = fading * a;
    c.translate(dx, 0);
    shell(c);
    c.restore();
  }
  if (snap >= 1) inside(c, hud, plot, fill, t);
  c.restore();
}

/** Its frame, its panels and their tabs. */
function shell(c: Ctx) {
  frame(c, 0);
  c.fillStyle = BACK.frame;
  c.fill();
  c.strokeStyle = BLUE;
  c.lineWidth = 3;
  c.stroke();
  frame(c, 7);
  c.strokeStyle = 'rgba(120, 200, 255, 0.45)';
  c.lineWidth = 1.5;
  c.stroke();
  for (const [key, name] of TABS) {
    const b = PANELS[key];
    cut(c, b, key === 'throttle' ? 6 : 18);
    c.fillStyle = BACK.panel;
    c.fill();
    c.strokeStyle = KHAKI;
    c.lineWidth = 2;
    c.stroke();
    // (Its tab under it, saying what it is.)
    const tw = Math.max(b.w * 0.72, 44);
    const [tx, ty] = [b.x + (b.w - tw) / 2, b.y + b.h + 6];
    outline(c, [[tx, ty], [tx + tw, ty], [tx + tw - 12, ty + 24], [tx + 12, ty + 24]]);
    c.fillStyle = BACK.tab;
    c.fill();
    c.fillStyle = PALE_BLUE;
    c.font = `700 16px ${FONT}`;
    c.textAlign = 'center';
    c.textBaseline = 'middle';
    c.fillText(name, b.x + b.w / 2, ty + 12.5);
  }
}

/** What is in its panels, as far as it has filled in (0 to 1). */
function inside(c: Ctx, hud: Hud, plot: readonly number[], fill: number, t: number) {
  c.save();
  c.globalAlpha *= 0.35 + 0.65 * fill;
  horizon(c, hud, PANELS.attitude);
  diagram(c, hud, PANELS.vector);
  c.restore();
  plotOf(c, plot, PANELS.plot, fill);
  level(c, hud, PANELS.throttle, fill);
  numbers(c, hud, PANELS.data, fill, t);
  notice(c, hud, fill);
  heading(c, hud, fill);
}

/**
 * Its target (the jumper's nav: docs/jumper-plan/13-nav.md phase 3), in the raised middle of its frame over its panels, amber as its mark on the windshield:
 * a small diamond, its name, how far it is, and as one closes on it how long; made smaller as it must to fit.
 */
function heading(c: Ctx, hud: Hud, fill: number) {
  const t = hud.target;
  if (!t) return;
  const line = `${t[0]} · ${t[1]}`;
  const [l, r] = [HUD_SIZE.w * 0.33 + 24, HUD_SIZE.w * 0.67 - 24];
  const room = r - l - 26;
  c.textBaseline = 'alphabetic';
  c.textAlign = 'center';
  c.font = `700 18px ${FONT}`;
  const wide = c.measureText(line).width;
  if (wide > room) c.font = `700 ${Math.max(11, Math.floor((18 * room) / wide))}px ${FONT}`;
  const [x, y] = [(l + r) / 2 + 13, 38];
  const d = x - Math.min(wide, room) / 2 - 14;
  outline(c, [[d, y - 14], [d + 7, y - 7], [d, y], [d - 7, y - 7]]);
  c.strokeStyle = AMBER;
  c.lineWidth = 2;
  c.stroke();
  c.fillStyle = AMBER;
  say(c, typed(line, fill * 2), x, y);
}

/**
 * What it is busy with that one should know, across the frame under its panels' tabs (the owner, of coming down from space onto a planet whose short day
 * turns its ground fast: "Make sure the HUD notifies you when that happens"): matching the ground's turning, or a moon's motion as it comes to it, what
 * is left of it and how long, when it closes on it (jumperHud.ts matchingOf, jumperSpace.ts moonMatching).
 */
function notice(c: Ctx, hud: Hud, fill: number) {
  const m = hud.matching;
  if (!m) return;
  const s = m.seconds === null ? null : Math.ceil(m.seconds);
  const left = `${m.speed < 1000 ? `${Math.round(m.speed)} m/s` : `${(m.speed / 1000).toFixed(1)} km/s`}${s === null ? '' : ` · ${s < 60 ? `${s} s` : `${Math.floor(s / 60)} min ${s % 60} s`}`}`;
  c.textBaseline = 'alphabetic';
  c.textAlign = 'center';
  c.font = `700 20px ${FONT}`;
  c.fillStyle = AMBER;
  say(c, typed(`MATCHING ${m.what} · ${left}`, fill * 2), HUD_SIZE.w / 2, 314);
}

const R = 88;
function horizon(c: Ctx, hud: Hud, b: Box) {
  const [cx, cy] = [b.x + b.w / 2, b.y + b.h / 2];
  c.save();
  c.beginPath();
  c.arc(cx, cy, R, 0, Math.PI * 2);
  c.clip();
  c.translate(cx, cy);
  // (The horizon turned against its roll, moved down as its nose goes up: 45 degrees to the edge.)
  c.rotate((-hud.roll * Math.PI) / 180);
  c.translate(0, (hud.pitch * R) / 45);
  c.fillStyle = 'rgba(150, 140, 60, 0.3)';
  c.fillRect(-400, 0, 800, 400);
  c.strokeStyle = CYAN;
  c.lineWidth = 2.5;
  c.beginPath();
  c.moveTo(-400, 0);
  c.lineTo(400, 0);
  c.stroke();
  c.lineWidth = 1.6;
  for (const d of [-60, -45, -30, -15, 15, 30, 45, 60]) {
    c.setLineDash(d > 0 ? [] : [6, 4]);
    c.beginPath();
    c.moveTo(-20, (-d * R) / 45);
    c.lineTo(20, (-d * R) / 45);
    c.stroke();
  }
  c.setLineDash([]);
  c.restore();
  c.strokeStyle = 'rgba(70, 225, 240, 0.6)';
  c.lineWidth = 1.6;
  c.beginPath();
  c.arc(cx, cy, R, 0, Math.PI * 2);
  c.stroke();
  // (Its own mark, fixed: its wings and its nose.)
  c.strokeStyle = GOLD;
  c.lineWidth = 4;
  c.beginPath();
  for (const [i, [x, y]] of ([[-44, 0], [-16, 0], [-7, 9], [0, 0], [7, 9], [16, 0], [44, 0]] as const).entries()) (i ? c.lineTo(cx + x, cy + y) : c.moveTo(cx + x, cy + y));
  c.stroke();
}

function diagram(c: Ctx, hud: Hud, b: Box) {
  const [cx, cy] = [b.x + b.w / 2, b.y + b.h / 2];
  const at = ([x, y]: readonly [number, number]) => [cx + x * R, cy - y * R] as const;
  c.strokeStyle = 'rgba(70, 225, 240, 0.6)';
  c.lineWidth = 1.6;
  c.beginPath();
  c.arc(cx, cy, R, 0, Math.PI * 2);
  c.stroke();
  c.strokeStyle = 'rgba(70, 225, 240, 0.3)';
  c.lineWidth = 1.5;
  for (const a of hud.axes) {
    const [[x0, y0], [x1, y1]] = [at([-a[0], -a[1]]), at(a)];
    c.beginPath();
    c.moveTo(x0, y0);
    c.lineTo(x1, y1);
    c.stroke();
  }
  c.lineCap = 'round';
  for (const [way, colour] of [[hud.going, CYAN], [hud.pushed, 'rgb(255, 160, 70)']] as const) {
    const [x, y] = at(way);
    c.strokeStyle = colour;
    c.lineWidth = 5;
    c.beginPath();
    c.moveTo(cx, cy);
    c.lineTo(x, y);
    c.stroke();
  }
  c.lineCap = 'butt';
  c.fillStyle = CYAN;
  c.beginPath();
  c.arc(cx, cy, 4, 0, Math.PI * 2);
  c.fill();
}

/** Its speed's last moments as bars, growing in one by one as it fills in. */
function plotOf(c: Ctx, plot: readonly number[], b: Box, fill: number) {
  const most = Math.max(1, ...plot);
  const n = PLOT.bars;
  const [x0, y0, ww, hh] = [b.x + 16, b.y + b.h - 18, b.w - 32, b.h - 64];
  const step = ww / n;
  c.fillStyle = GOLD;
  c.font = `700 19px ${FONT}`;
  c.textAlign = 'left';
  c.textBaseline = 'top';
  say(c, typed(`MAX ${most < 1000 ? Math.round(most) : (most / 1000).toFixed(1) + 'k'}`, fill * 2), b.x + 16, b.y + 14);
  c.fillStyle = CYAN;
  for (let i = 0; i < n; i++) {
    const v = plot[plot.length - n + i] ?? 0;
    const grown = clamp(fill * n * 1.3 - i);
    const tall = Math.max(2, (v / most) * hh) * grown;
    c.fillRect(x0 + i * step + 1, y0 - tall, step - 3, tall);
  }
}

/** Its throttle's level, in segments, orange low to yellow high: in flight and in space from the bottom, its setting; in hover from the middle, ahead up and back down. */
function level(c: Ctx, hud: Hud, b: Box, fill: number) {
  const [x, y0, y1] = [b.x + 9, b.y + 12, b.y + b.h - 12];
  const n = 20;
  const seg = (y1 - y0) / n;
  const [from, to] = hud.mode !== 'HOVER' ? [0, hud.throttle] : [0.5, 0.5 + hud.throttle / 2];
  const [lo, hi] = [Math.min(from, to), Math.max(from, to)];
  for (let i = 0; i < n; i++) {
    const up = (i + 0.5) / n;
    const lit = up >= lo && up <= hi && Math.abs(hi - lo) > 0.001;
    const y = y1 - (i + 1) * seg;
    c.fillStyle = lit ? `rgb(${230 + 10 * up}, ${110 + 105 * up}, ${40 + 50 * up})` : 'rgba(205, 200, 140, 0.16)';
    c.globalAlpha *= i / n <= fill * 1.2 ? 1 : 0.3;
    c.fillRect(x, y + 1.5, b.w - 18, seg - 3);
    c.globalAlpha /= i / n <= fill * 1.2 ? 1 : 0.3;
  }
}

/** A speed as the HUD tells it: m/s, km/s, and as light's speed goes once it is a hundredth of it (docs/jumper-plan/12 phase 2). */
export const speedWords = (v: number) =>
  v < 1000 ? `${v.toFixed(1)} m/s` : v < 0.01 * LIGHT ? `${(v / 1000).toLocaleString('en', { maximumFractionDigits: v < 100_000 ? 2 : 0 })} km/s` : `${(v / LIGHT).toFixed(v < LIGHT ? 3 : v < 100 * LIGHT ? 1 : 0)} c`;

/**
 * Its numbers: what it is doing in blue capitals, each figure gold by its pale blue name, typed in as it fills in; six rows, as many as its panel holds.
 * Out of the air its orbit in the air's place (ORB: how high it goes and how low, km; never leaving, none high), in space mode the most it may go and what
 * holds it back in the place of its height over what is under it (MAX: docs/jumper-plan/12); a figure too long for its row drawn smaller.
 */
function numbers(c: Ctx, hud: Hud, b: Box, fill: number, t: number) {
  const fast = speedWords(hud.speed);
  const high = (m: number) => (m < 100 ? `${m.toFixed(1)} m` : m < 10_000 ? `${Math.round(m)} m` : `${(m / 1000).toFixed(1)} km`);
  const air = hud.pressure === null ? 'none' : hud.pressure >= 10 ? `${Math.round(hud.pressure)} hPa` : `${hud.pressure.toFixed(hud.pressure >= 1 ? 1 : 3)} hPa`;
  const km = (m: number) => Math.round(m / 1000).toLocaleString('en');
  const orbit = hud.orbit && `${Number.isFinite(hud.orbit.apo) ? km(hud.orbit.apo) : '∞'} / ${km(hud.orbit.peri)} km`;
  const most = hud.space && `${speedWords(hud.space.most)}${hud.space.by ? `, ${hud.space.by}` : ''}`;
  const rows: [string, string][] = [['SPD', fast], ['ALT', high(hud.altitude)], most ? ['MAX', most] : ['RAD', high(hud.radio)], orbit ? ['ORB', orbit] : ['AIR', air], ['G', hud.g.toFixed(1)], ['THR', `${Math.round(hud.throttle * 100)} %`]];
  c.textBaseline = 'alphabetic';
  c.textAlign = 'left';
  c.fillStyle = PALE_BLUE;
  c.font = `700 19px ${FONT}`;
  say(c, typed(`${hud.mode} MODE${hud.reversed ? ' · REV' : ''}`, fill * 3), b.x + 16, b.y + 30);
  // (Its cursor, blinking, while it types.)
  if (fill < 1 && Math.floor(t * 6) % 2 === 0) c.fillRect(b.x + 16, b.y + 36, 12, 3);
  rows.forEach(([name, value], i) => {
    const shown = fill * (rows.length + 2) - i - 1;
    if (shown <= 0) return;
    const y = b.y + 66 + i * 27;
    c.fillStyle = PALE_BLUE;
    c.font = `700 17px ${FONT}`;
    c.textAlign = 'left';
    say(c, typed(name, shown * 2), b.x + 16, y);
    c.fillStyle = GOLD;
    // (Its figure as big as its row lets it be, past its name.)
    c.font = `700 24px ${FONT}`;
    const room = b.w - 14 - 16 - 52;
    const wide = c.measureText(value).width;
    if (wide > room) c.font = `700 ${Math.max(13, Math.floor((24 * room) / wide))}px ${FONT}`;
    c.textAlign = 'right';
    say(c, typed(value, shown), b.x + b.w - 14, y);
  });
}
