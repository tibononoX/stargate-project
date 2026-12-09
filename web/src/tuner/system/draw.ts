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
export const meridian = (lon: number, steps = 90): V3[] => Array.from({ length: steps + 1 }, (_, i) => wayOf(-90 + (180 * i) / steps, lon));

/** The picture of a step's map: every pixel's colour (none off the globe), darkened along its line. */
export function paint(data: Uint8ClampedArray, w: number, h: number, view: View, paint: Paint): void {
  const line = paint.line ? new Float32Array(w * h) : null;
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const o = (y * w + x) * 4;
      const d = wayAt(view, x + 0.5, y + 0.5, w, h);
      if (!d) {
        data[o + 3] = 0;
        if (line) line[y * w + x] = NaN;
        continue;
      }
      paint.colour(d, data, o);
      data[o + 3] = 255;
      if (line) line[y * w + x] = paint.line!(d);
    }
  if (!line) return;
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const v = line[y * w + x]!;
      const left = x > 0 ? line[y * w + x - 1]! : v;
      const up = y > 0 ? line[(y - 1) * w + x]! : v;
      if (Number.isNaN(v) || ((left > 0) === (v > 0) || Number.isNaN(left)) && ((up > 0) === (v > 0) || Number.isNaN(up))) continue;
      const o = (y * w + x) * 4;
      for (let k = 0; k < 3; k++) data[o + k] = data[o + k]! * 0.25;
    }
}
