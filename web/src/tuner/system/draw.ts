// How the star system viewer lays a planet's map on its canvas (SystemViewer.tsx): flat, its longitudes across and latitudes up (the gate's in the
// middle), or as a globe seen from far off, turned by hand; each pixel its own way on the map, coloured by the step shown (made.ts paintOf), its line
// drawn where the step's value changes sign (a coast, a crust half continental). Pure.
import type { V3 } from '../camera/globeMap.ts';
import { latOf, lonOf, wayOf, type Paint } from './made.ts';

const RAD = Math.PI / 180;
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const wrap = (deg: number) => ((((deg + 180) % 360) + 360) % 360) - 180;

/** Flat (equirectangular), its middle at a longitude; or a globe, its middle at a latitude and longitude (degrees), seen so many times nearer (1: whole). */
export type View = { kind: 'flat'; lon: number } | { kind: 'globe'; lat: number; lon: number; zoom?: number };

/** A globe's frame: towards the eye, its east and its north across the picture. */
function frameOf(view: { lat: number; lon: number }): [V3, V3, V3] {
  const out = wayOf(view.lat, view.lon);
  const east: V3 = [-Math.sin(view.lon * RAD), 0, -Math.cos(view.lon * RAD)];
  const north: V3 = [out[1] * east[2] - out[2] * east[1], out[2] * east[0] - out[0] * east[2], out[0] * east[1] - out[1] * east[0]];
  return [out, east, north];
}
/** How big the globe is in a picture of w by h, its radius (px), seen so many times nearer. */
export const globeRadius = (w: number, h: number, zoom = 1) => (Math.min(w, h) / 2) * 0.94 * zoom;

/** The way on the map at a pixel (x, y from the top left), or none (off the globe). */
export function wayAt(view: View, x: number, y: number, w: number, h: number): V3 | null {
  if (view.kind === 'flat') return wayOf(90 - (180 * y) / h, view.lon - 180 + (360 * x) / w);
  const r = globeRadius(w, h, view.zoom);
  const [u, v] = [(x - w / 2) / r, (h / 2 - y) / r];
  const far = 1 - u * u - v * v;
  if (far < 0) return null;
  const [out, east, north] = frameOf(view);
  const z = Math.sqrt(far);
  return [east[0] * u + north[0] * v + out[0] * z, east[1] * u + north[1] * v + out[1] * z, east[2] * u + north[2] * v + out[2] * z];
}

/** Where a way of the map is in the picture, or none (behind the globe). */
export function pixelOf(view: View, d: V3, w: number, h: number): [number, number] | null {
  if (view.kind === 'flat') return [((wrap(lonOf(d) - view.lon) + 180) / 360) * w, ((90 - latOf(d)) / 180) * h];
  const [out, east, north] = frameOf(view);
  if (dot(d, out) < 0) return null;
  const r = globeRadius(w, h, view.zoom);
  return [w / 2 + dot(d, east) * r, h / 2 - dot(d, north) * r];
}

/** A line along ways of the map, in pieces: broken where it goes behind the globe or across the flat map's edge. */
export function pieces(view: View, ways: readonly V3[], w: number, h: number): [number, number][][] {
  const all: [number, number][][] = [];
  let piece: [number, number][] = [];
  for (const d of ways) {
    const p = pixelOf(view, d, w, h);
    const last = piece[piece.length - 1];
    if (!p || (last && Math.abs(p[0] - last[0]) > w / 2)) {
      if (piece.length > 1) all.push(piece);
      piece = p ? [p] : [];
      continue;
    }
    piece.push(p);
  }
  if (piece.length > 1) all.push(piece);
  return all;
}

/** A latitude's circle, or a longitude's half from pole to pole, as ways of the map. */
export const parallel = (lat: number, steps = 180): V3[] => Array.from({ length: steps + 1 }, (_, i) => wayOf(lat, -180 + (360 * i) / steps));
/** The places where a sun that never moves, over the way `sunward`, stands so high (degrees, under 0 below their horizon): a ring round it. */
export function ringRound(sunward: V3, height: number, steps = 180): V3[] {
  const [up, out] = [Math.sin((height * Math.PI) / 180), Math.cos((height * Math.PI) / 180)];
  // (It stands over the equator: the pole, and the way east of it.)
  const side: V3 = [sunward[2], 0, -sunward[0]];
  return Array.from({ length: steps + 1 }, (_, i) => {
    const [c, s] = [out * Math.cos((2 * Math.PI * i) / steps), out * Math.sin((2 * Math.PI * i) / steps)];
    return [sunward[0] * up + side[0] * c, s, sunward[2] * up + side[2] * c];
  });
}
export const meridian = (lon: number, steps = 90): V3[] => Array.from({ length: steps + 1 }, (_, i) => wayOf(-90 + (180 * i) / steps, lon));

/** The picture of a step's map: every pixel's colour (none off the globe), darkened along its line. */
export function paint(data: Uint8ClampedArray, w: number, h: number, view: View, paint: Paint): void {
  new Painter(data, w, h, view, paint).rows(Infinity);
}

/**
 * The same picture made a few rows at a time (`rows`), so that the page never waits for it (the owner's request, 2026-12-09: the viewer "optimized
 * as much as you can"): each pixel's way worked out from the view's frame, found once; its line darkened once all its rows are there.
 */
export class Painter {
  private y = 0;
  private readonly line: Float32Array | null;
  private readonly frame: [V3, V3, V3] | null;
  private readonly r: number;
  constructor(
    readonly data: Uint8ClampedArray,
    readonly w: number,
    readonly h: number,
    readonly view: View,
    private readonly paint: Paint,
  ) {
    this.line = paint.line ? new Float32Array(w * h) : null;
    this.frame = view.kind === 'globe' ? frameOf(view) : null;
    this.r = view.kind === 'globe' ? globeRadius(w, h, view.zoom) : 0;
    // (How big a pixel is at its middle, in radii: what a step paints finer as it is zoomed needs it.)
    paint.look?.(view.kind === 'globe' ? 1 / this.r : (2 * Math.PI) / w);
  }
  /** Whether all of it is made. */
  get done(): boolean {
    return this.y > this.h;
  }
  /** Its next rows, until `until` (performance.now(); Infinity: all of them): true once it is all made. */
  rows(until: number): boolean {
    const { data, w, h, view, paint, line, frame, r } = this;
    const d: [number, number, number] = [0, 0, 0];
    while (this.y < h) {
      const y = this.y++;
      for (let x = 0; x < w; x++) {
        const o = (y * w + x) * 4;
        if (frame) {
          const [u, v] = [(x + 0.5 - w / 2) / r, (h / 2 - y - 0.5) / r];
          const far = 1 - u * u - v * v;
          if (far < 0) {
            data[o + 3] = 0;
            if (line) line[y * w + x] = NaN;
            continue;
          }
          const [out, east, north] = frame;
          const z = Math.sqrt(far);
          d[0] = east[0] * u + north[0] * v + out[0] * z;
          d[1] = east[1] * u + north[1] * v + out[1] * z;
          d[2] = east[2] * u + north[2] * v + out[2] * z;
          // (Towards its edge a pixel covers more of the ground: across the way it is seen, so much more.)
          paint.colour(d, data, o, 1 / Math.max(0.05, z));
          data[o + 3] = 255;
          if (line) line[y * w + x] = paint.line!(d);
          continue;
        } else {
          const w2 = wayOf(90 - (180 * (y + 0.5)) / h, (view as { lon: number }).lon - 180 + (360 * (x + 0.5)) / w);
          [d[0], d[1], d[2]] = w2;
        }
        paint.colour(d, data, o);
        data[o + 3] = 255;
        if (line) line[y * w + x] = paint.line!(d);
      }
      if ((y & 7) === 7 && performance.now() >= until) return false;
    }
    if (this.y === h) {
      this.y++;
      if (line)
        for (let y = 0; y < h; y++)
          for (let x = 0; x < w; x++) {
            const v = line[y * w + x]!;
            const left = x > 0 ? line[y * w + x - 1]! : v;
            const up = y > 0 ? line[(y - 1) * w + x]! : v;
            if (Number.isNaN(v) || (((left > 0) === (v > 0) || Number.isNaN(left)) && ((up > 0) === (v > 0) || Number.isNaN(up)))) continue;
            const o = (y * w + x) * 4;
            for (let k = 0; k < 3; k++) data[o + k] = data[o + k]! * 0.25;
          }
    }
    return true;
  }
}
