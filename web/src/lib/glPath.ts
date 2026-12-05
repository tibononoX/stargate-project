// SVG path data as the graphics card draws it (the WebGL2 land, lib/glLand.ts; the owner's spike of 2026-12-04):
// every subpath flattened into a polygon (lines kept, curves and arcs cut into short segments), filled the SVG way by
// counting windings in the stencil buffer (a fan of triangles from each polygon's first point: overlaps and holes
// come out right with the nonzero rule), strokes as quads with round joins and caps. Pure, tested.

/** A subpath, its points flat (x0, y0, x1, y1...), and whether it was closed. */
export type Poly = { points: number[]; closed: boolean };

const TOKEN = /[MmLlHhVvCcSsQqTtAaZz]|-?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?/g;

/**
 * How many segments a curve gets so that none strays more than `tolerance` px from it (Wang's formula: from its
 * control points' second differences `bend`, for a curve of `degree`), 1 to 128.
 */
const segments = (bend: number, degree: number, tolerance: number) => Math.max(1, Math.min(128, Math.ceil(Math.sqrt(((degree * (degree - 1)) / 8) * (bend / tolerance)))));

/** The path's subpaths as polygons, curves and arcs cut so that they stray at most `tolerance` px from it. */
export function flatten(d: string, tolerance = 0.2): Poly[] {
  const tokens = d.match(TOKEN) ?? [];
  const polys: Poly[] = [];
  let current: number[] = [];
  let x = 0;
  let y = 0;
  let startX = 0;
  let startY = 0;
  // The last curve's second handle, for S and T (which mirror it).
  let handleX = 0;
  let handleY = 0;
  let last = '';
  let i = 0;
  let command = '';
  const num = () => Number(tokens[i++]);
  const more = () => i < tokens.length && !/^[A-Za-z]$/.test(tokens[i]!);
  const end = (closed: boolean) => {
    if (current.length >= 4) polys.push({ points: current, closed });
    current = [];
  };
  const lineTo = (nx: number, ny: number) => {
    current.push(nx, ny);
    x = nx;
    y = ny;
  };
  const cubic = (x1: number, y1: number, x2: number, y2: number, x3: number, y3: number) => {
    const n = segments(Math.max(Math.hypot(x - 2 * x1 + x2, y - 2 * y1 + y2), Math.hypot(x1 - 2 * x2 + x3, y1 - 2 * y2 + y3)), 3, tolerance);
    const [x0, y0] = [x, y];
    for (let k = 1; k <= n; k++) {
      const t = k / n;
      const u = 1 - t;
      current.push(u * u * u * x0 + 3 * u * u * t * x1 + 3 * u * t * t * x2 + t * t * t * x3, u * u * u * y0 + 3 * u * u * t * y1 + 3 * u * t * t * y2 + t * t * t * y3);
    }
    x = x3;
    y = y3;
    handleX = x2;
    handleY = y2;
  };
  const quad = (x1: number, y1: number, x2: number, y2: number) => {
    const n = segments(Math.hypot(x - 2 * x1 + x2, y - 2 * y1 + y2), 2, tolerance);
    const [x0, y0] = [x, y];
    for (let k = 1; k <= n; k++) {
      const t = k / n;
      const u = 1 - t;
      current.push(u * u * x0 + 2 * u * t * x1 + t * t * x2, u * u * y0 + 2 * u * t * y1 + t * t * y2);
    }
    x = x2;
    y = y2;
    handleX = x1;
    handleY = y1;
  };
  // An elliptical arc, from the endpoints to the centre form (SVG 1.1, F.6.5), then cut into segments.
  const arc = (rx: number, ry: number, rotation: number, large: number, sweep: number, x2: number, y2: number) => {
    if (rx === 0 || ry === 0 || (x === x2 && y === y2)) {
      lineTo(x2, y2);
      return;
    }
    rx = Math.abs(rx);
    ry = Math.abs(ry);
    const phi = (rotation * Math.PI) / 180;
    const cos = Math.cos(phi);
    const sin = Math.sin(phi);
    const dx = (x - x2) / 2;
    const dy = (y - y2) / 2;
    const x1p = cos * dx + sin * dy;
    const y1p = -sin * dx + cos * dy;
    const scale = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if (scale > 1) {
      rx *= Math.sqrt(scale);
      ry *= Math.sqrt(scale);
    }
    const num2 = rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p;
    const den = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
    const k = (large === sweep ? -1 : 1) * Math.sqrt(Math.max(0, num2 / den));
    const cxp = (k * rx * y1p) / ry;
    const cyp = (-k * ry * x1p) / rx;
    const cx = cos * cxp - sin * cyp + (x + x2) / 2;
    const cy = sin * cxp + cos * cyp + (y + y2) / 2;
    const angle = (ux: number, uy: number, vx: number, vy: number) => {
      const a = Math.atan2(ux * vy - uy * vx, ux * vx + uy * vy);
      return a;
    };
    const theta = angle(1, 0, (x1p - cxp) / rx, (y1p - cyp) / ry);
    let delta = angle((x1p - cxp) / rx, (y1p - cyp) / ry, (-x1p - cxp) / rx, (-y1p - cyp) / ry);
    if (!sweep && delta > 0) delta -= 2 * Math.PI;
    if (sweep && delta < 0) delta += 2 * Math.PI;
    // Each segment's chord strays r(1 - cos(θ/2)) from the arc: as many as keep that under the tolerance.
    const r = Math.max(rx, ry);
    const most = r <= tolerance ? Math.PI : 2 * Math.acos(1 - tolerance / r);
    const n = Math.max(2, Math.min(128, Math.ceil(Math.abs(delta) / most)));
    for (let s = 1; s <= n; s++) {
      const t = theta + (delta * s) / n;
      current.push(cx + rx * Math.cos(t) * cos - ry * Math.sin(t) * sin, cy + rx * Math.cos(t) * sin + ry * Math.sin(t) * cos);
    }
    x = x2;
    y = y2;
  };
  while (i < tokens.length) {
    if (/^[A-Za-z]$/.test(tokens[i]!)) command = tokens[i++]!;
    const rel = command === command.toLowerCase();
    const ox = rel ? x : 0;
    const oy = rel ? y : 0;
    switch (command.toUpperCase()) {
      case 'M': {
        end(false);
        const nx = num() + ox;
        const ny = num() + oy;
        current = [nx, ny];
        x = startX = nx;
        y = startY = ny;
        // Further pairs are lines.
        command = rel ? 'l' : 'L';
        break;
      }
      case 'L':
        lineTo(num() + ox, num() + oy);
        break;
      case 'H':
        lineTo(num() + ox, y);
        break;
      case 'V':
        lineTo(x, num() + oy);
        break;
      case 'C': {
        const [x1, y1, x2, y2, x3, y3] = [num() + ox, num() + oy, num() + ox, num() + oy, num() + ox, num() + oy];
        cubic(x1, y1, x2, y2, x3, y3);
        break;
      }
      case 'S': {
        const [x1, y1] = /[CcSs]/.test(last) ? [2 * x - handleX, 2 * y - handleY] : [x, y];
        const [x2, y2, x3, y3] = [num() + ox, num() + oy, num() + ox, num() + oy];
        cubic(x1, y1, x2, y2, x3, y3);
        break;
      }
      case 'Q': {
        const [x1, y1, x2, y2] = [num() + ox, num() + oy, num() + ox, num() + oy];
        quad(x1, y1, x2, y2);
        break;
      }
      case 'T': {
        const [x1, y1] = /[QqTt]/.test(last) ? [2 * x - handleX, 2 * y - handleY] : [x, y];
        quad(x1, y1, num() + ox, num() + oy);
        break;
      }
      case 'A': {
        const [rx, ry, rot, large, sweep] = [num(), num(), num(), num(), num()];
        arc(rx, ry, rot, large, sweep, num() + ox, num() + oy);
        break;
      }
      case 'Z':
        end(true);
        x = startX;
        y = startY;
        current = [x, y];
        break;
      default:
        i++;
    }
    last = command;
    if (command.toUpperCase() === 'Z' && more()) command = 'L';
  }
  end(false);
  return polys;
}

/**
 * Triangles that cover a fill once per winding (a fan from each polygon's first point): drawn into the stencil
 * buffer, counting up for one turning and down for the other, they leave its nonzero rule's coverage. Flat x, y.
 */
export function fans(polys: Poly[]): number[] {
  const out: number[] = [];
  for (const { points: p } of polys) {
    for (let k = 2; k + 3 < p.length; k += 2) out.push(p[0]!, p[1]!, p[k]!, p[k + 1]!, p[k + 2]!, p[k + 3]!);
  }
  return out;
}

/** Triangles covering a stroke `width` wide along the polygons, with round joins and caps. Flat x, y. */
export function strokes(polys: Poly[], width: number): number[] {
  const out: number[] = [];
  const r = width / 2;
  // As many sides as keep the dot within 0.2 px of round, a multiple of four (it reaches as far as the line's sides).
  const sides = 4 * Math.ceil((r <= 0.2 ? 8 : Math.max(8, Math.min(32, Math.ceil((2 * Math.PI) / (2 * Math.acos(1 - 0.2 / r)))))) / 4);
  const dot = (x: number, y: number) => {
    for (let k = 0; k < sides; k++) {
      const a0 = (k / sides) * Math.PI * 2;
      const a1 = ((k + 1) / sides) * Math.PI * 2;
      out.push(x, y, x + Math.cos(a0) * r, y + Math.sin(a0) * r, x + Math.cos(a1) * r, y + Math.sin(a1) * r);
    }
  };
  for (const { points: p, closed } of polys) {
    const pts = closed ? [...p, p[0]!, p[1]!] : p;
    for (let k = 0; k + 3 < pts.length; k += 2) {
      const [x0, y0, x1, y1] = [pts[k]!, pts[k + 1]!, pts[k + 2]!, pts[k + 3]!];
      const len = Math.hypot(x1 - x0, y1 - y0);
      if (len === 0) continue;
      const nx = (-(y1 - y0) / len) * r;
      const ny = ((x1 - x0) / len) * r;
      out.push(x0 + nx, y0 + ny, x1 + nx, y1 + ny, x1 - nx, y1 - ny, x0 + nx, y0 + ny, x1 - nx, y1 - ny, x0 - nx, y0 - ny);
    }
    // Round caps at an open line's ends, round joins where it bends (a smooth curve's small turns need none).
    const n = pts.length / 2;
    for (let k = 0; k < n; k++) {
      const end = !closed && (k === 0 || k === n - 1);
      if (!end) {
        const i = k === 0 ? n - 2 : k - 1;
        const j = k === n - 1 ? 1 : k + 1;
        const ax = pts[2 * k]! - pts[2 * i]!;
        const ay = pts[2 * k + 1]! - pts[2 * i + 1]!;
        const bx = pts[2 * j]! - pts[2 * k]!;
        const by = pts[2 * j + 1]! - pts[2 * k + 1]!;
        const turn = Math.abs(Math.atan2(ax * by - ay * bx, ax * bx + ay * by));
        // The gap a turn leaves at the outside of the join: r·turn; under a tenth of a pixel, none shows.
        if (r * turn < 0.1) continue;
      }
      dot(pts[2 * k]!, pts[2 * k + 1]!);
    }
  }
  return out;
}

/** The box round flat x, y points, grown by `pad`: [x0, y0, x1, y1], or null with none. */
export function boundsOf(xy: number[], pad = 0): [number, number, number, number] | null {
  if (xy.length < 2) return null;
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (let k = 0; k + 1 < xy.length; k += 2) {
    const x = xy[k]!;
    const y = xy[k + 1]!;
    if (x < x0) x0 = x;
    if (x > x1) x1 = x;
    if (y < y0) y0 = y;
    if (y > y1) y1 = y;
  }
  return [x0 - pad, y0 - pad, x1 + pad, y1 + pad];
}

/** A CSS colour the scene uses (rgb(), rgba(), #rrggbb) as 0-1 channels and alpha. */
export function parseColor(css: string | undefined): [number, number, number, number] {
  if (!css) return [0, 0, 0, 0];
  if (css.startsWith('#')) {
    const n = parseInt(css.slice(1, 7), 16);
    return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255, 1];
  }
  const v = css.match(/-?[\d.]+/g)?.map(Number) ?? [];
  return [(v[0] ?? 0) / 255, (v[1] ?? 0) / 255, (v[2] ?? 0) / 255, v[3] ?? 1];
}

/** The night level each glowing plant lights up at (app.css .scene-lum-N), and its opacity at a night level. */
const LUM_ON = [0.18, 0.27, 0.35, 0.43, 0.5, 0.58, 0.66, 0.75];
export function lumOpacity(className: string, night: number): number {
  const step = /scene-lum-(\d)/.exec(className);
  const on = step ? (LUM_ON[Number(step[1])] ?? 0.5) : 0.5;
  return Math.min(1, Math.max(0.03, (night - on) * 30 + 0.03));
}
