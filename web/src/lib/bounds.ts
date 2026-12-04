// The boxes drawings fit in, to make each layer of the landscape no bigger than what it holds. A layer the size
// of the scene, even with little in it, costs a full screen each time the browser draws it again (an animation
// on it, or anything moving under it: a firefly, the event horizon): boxed, only its own area. Generous (curves
// are bounded by their handles, arcs by their whole ellipse): a box may be larger than its drawing, never
// smaller. Pure, tested.

export type Box = { x: number; y: number; w: number; h: number };

/** Whole pixels, outward: a layer placed at whole pixels draws exactly as it did at the scene's origin. */
function outward(minX: number, minY: number, maxX: number, maxY: number): Box {
  const x = Math.floor(minX);
  const y = Math.floor(minY);
  return { x, y, w: Math.ceil(maxX) - x, h: Math.ceil(maxY) - y };
}

/** A box grown by `by` on every side (outward to whole pixels). */
export function grow(b: Box, by: number): Box {
  return outward(b.x - by, b.y - by, b.x + b.w + by, b.y + b.h + by);
}

/** The smallest box holding all of them (null for none). */
export function union(boxes: (Box | null)[]): Box | null {
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const b of boxes) {
    if (!b) continue;
    minX = Math.min(minX, b.x);
    minY = Math.min(minY, b.y);
    maxX = Math.max(maxX, b.x + b.w);
    maxY = Math.max(maxY, b.y + b.h);
  }
  return minX <= maxX ? outward(minX, minY, maxX, maxY) : null;
}

/** The part of a box inside another (the scene), or null if none. */
export function within(b: Box, frame: Box): Box | null {
  const x = Math.max(b.x, frame.x);
  const y = Math.max(b.y, frame.y);
  const r = Math.min(b.x + b.w, frame.x + frame.w);
  const bottom = Math.min(b.y + b.h, frame.y + frame.h);
  return r > x && bottom > y ? { x, y, w: r - x, h: bottom - y } : null;
}

/** A circle's (or a square around a point's) box. */
export const around = (x: number, y: number, rx: number, ry = rx): Box => outward(x - rx, y - ry, x + rx, y + ry);

const ARGS: Record<string, number> = { m: 2, l: 2, h: 1, v: 1, c: 6, s: 4, q: 4, t: 2, a: 7, z: 0 };
const isCommand = (c: number) => (c >= 65 && c <= 90) || (c >= 97 && c <= 122);

/**
 * The box an SVG path's points fit in (every command, absolute and relative; a curve within its handles, an arc
 * within its whole ellipse). Null for an empty path. Without the stroke: add half its width.
 */
export function pathBounds(d: string): Box | null {
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  const add = (x: number, y: number) => {
    if (x < minX) minX = x;
    if (x > maxX) maxX = x;
    if (y < minY) minY = y;
    if (y > maxY) maxY = y;
  };
  // The pen, where the subpath started, and the last curve's second handle (for S and T, which mirror it).
  let x = 0;
  let y = 0;
  let startX = 0;
  let startY = 0;
  let handleX = 0;
  let handleY = 0;
  let last = '';
  const n: number[] = [];
  let i = 0;
  const len = d.length;
  // Numbers as SVG writes them: signs, decimals, exponents, run together ("1-2", ".5.5"); arc flags as single digits.
  const number = (flag: boolean): number | null => {
    while (i < len) {
      const c = d.charCodeAt(i);
      if (c === 32 || c === 44 || c === 9 || c === 10 || c === 13) i++;
      else break;
    }
    if (i >= len || isCommand(d.charCodeAt(i))) return null;
    if (flag) {
      const c = d[i];
      if (c === '0' || c === '1') {
        i++;
        return Number(c);
      }
    }
    const from = i;
    if (d[i] === '-' || d[i] === '+') i++;
    let dot = false;
    while (i < len) {
      const c = d[i]!;
      if (c >= '0' && c <= '9') i++;
      else if (c === '.' && !dot) {
        dot = true;
        i++;
      } else break;
    }
    if ((d[i] === 'e' || d[i] === 'E') && i > from) {
      const back = i;
      i++;
      if (d[i] === '-' || d[i] === '+') i++;
      const digits = i;
      while (i < len && d[i]! >= '0' && d[i]! <= '9') i++;
      if (i === digits) i = back;
    }
    if (i === from) {
      i++;
      return null;
    }
    return Number(d.slice(from, i));
  };
  while (i < len) {
    const c = d[i]!;
    if (!isCommand(d.charCodeAt(i)) || !(c.toLowerCase() in ARGS)) {
      i++;
      continue;
    }
    i++;
    const lower = c.toLowerCase();
    const relative = c === lower;
    const count = ARGS[lower]!;
    if (lower === 'z') {
      x = startX;
      y = startY;
      last = 'z';
      continue;
    }
    // Every set of arguments after the command (a command may repeat; after M, as L).
    let first = true;
    for (;;) {
      n.length = 0;
      for (let k = 0; k < count; k++) {
        const v = number(lower === 'a' && (k === 3 || k === 4));
        if (v === null) break;
        n.push(v);
      }
      if (n.length < count) break;
      const ox = relative ? x : 0;
      const oy = relative ? y : 0;
      const kind = lower === 'm' && !first ? 'l' : lower;
      first = false;
      switch (kind) {
        case 'm':
        case 'l':
        case 't': {
          const ex = ox + n[0]!;
          const ey = oy + n[1]!;
          if (kind === 't') {
            const hx = last === 'q' || last === 't' ? 2 * x - handleX : x;
            const hy = last === 'q' || last === 't' ? 2 * y - handleY : y;
            add(hx, hy);
            handleX = hx;
            handleY = hy;
          }
          x = ex;
          y = ey;
          if (kind === 'm') {
            startX = x;
            startY = y;
          }
          add(x, y);
          break;
        }
        case 'h':
          x = ox + n[0]!;
          add(x, y);
          break;
        case 'v':
          y = oy + n[0]!;
          add(x, y);
          break;
        case 'c':
          add(ox + n[0]!, oy + n[1]!);
          handleX = ox + n[2]!;
          handleY = oy + n[3]!;
          add(handleX, handleY);
          x = ox + n[4]!;
          y = oy + n[5]!;
          add(x, y);
          break;
        case 's': {
          add(last === 'c' || last === 's' ? 2 * x - handleX : x, last === 'c' || last === 's' ? 2 * y - handleY : y);
          handleX = ox + n[0]!;
          handleY = oy + n[1]!;
          add(handleX, handleY);
          x = ox + n[2]!;
          y = oy + n[3]!;
          add(x, y);
          break;
        }
        case 'q':
          handleX = ox + n[0]!;
          handleY = oy + n[1]!;
          add(handleX, handleY);
          x = ox + n[2]!;
          y = oy + n[3]!;
          add(x, y);
          break;
        case 'a': {
          const ex = ox + n[5]!;
          const ey = oy + n[6]!;
          arcBounds(x, y, n[0]!, n[1]!, n[2]!, n[3]!, n[4]!, ex, ey, add);
          x = ex;
          y = ey;
          break;
        }
      }
      last = kind;
    }
  }
  return minX <= maxX ? outward(minX, minY, maxX, maxY) : null;
}

/** An arc's ends and its whole ellipse (centre found as the SVG specification does, F.6.5; radii scaled up if too small). */
function arcBounds(x1: number, y1: number, rx: number, ry: number, angle: number, large: number, sweep: number, x2: number, y2: number, add: (x: number, y: number) => void) {
  add(x1, y1);
  add(x2, y2);
  rx = Math.abs(rx);
  ry = Math.abs(ry);
  if (rx === 0 || ry === 0 || (x1 === x2 && y1 === y2)) return;
  const phi = (angle * Math.PI) / 180;
  const cos = Math.cos(phi);
  const sin = Math.sin(phi);
  const dx = (x1 - x2) / 2;
  const dy = (y1 - y2) / 2;
  const px = cos * dx + sin * dy;
  const py = -sin * dx + cos * dy;
  const scale = (px * px) / (rx * rx) + (py * py) / (ry * ry);
  if (scale > 1) {
    rx *= Math.sqrt(scale);
    ry *= Math.sqrt(scale);
  }
  const num = rx * rx * ry * ry - rx * rx * py * py - ry * ry * px * px;
  const den = rx * rx * py * py + ry * ry * px * px;
  const k = (large === sweep ? -1 : 1) * Math.sqrt(Math.max(0, num / den));
  const cxp = (k * rx * py) / ry;
  const cyp = (-k * ry * px) / rx;
  const cx = cos * cxp - sin * cyp + (x1 + x2) / 2;
  const cy = sin * cxp + cos * cyp + (y1 + y2) / 2;
  // The turned ellipse's half extents.
  const hx = Math.sqrt(rx * rx * cos * cos + ry * ry * sin * sin);
  const hy = Math.sqrt(rx * rx * sin * sin + ry * ry * cos * cos);
  add(cx - hx, cy - hy);
  add(cx + hx, cy + hy);
}
