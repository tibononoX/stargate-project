// The ground and the weather on the graphics card (docs/GL_PLAN.md phase 2): what PlanetScene drew with CSS and SVG
// between and over the land's layers, now passes drawn in the land's own canvas (lib/glLand.ts LandRenderer), in the
// scene's order: the sea, the near ground's fill and its light, snow on it, the wet sheen, puddles and the rain's rings
// on them, the gate's light on the land (screen, flickering with the event horizon), the fog (veils by distance,
// drifting banks), rain, snow, dust and ash (their tiles, turned for the wind), the lightning's flash and bolt, and over
// the gate the glows of its lights in thick air. The same numbers as the CSS and SVG twins (which stay for the
// browser until phase 4): the fills are the same CSS gradients read once, the tiles the same SVG images, the light
// pools the same falloff (lib/gateLight.ts). And what has no twin (WebGL only): the smoke and steam rising from the
// land (lib/plumes.ts), each after its range; hot springs on the near ground (lib/springs.ts).
//
// A pass is plain data (pure helpers below build it, tested); `PassDrawer` draws it: a clip is drawn once into a mask
// (its windings counted in a stencil, multisampled, as the land's are), a gradient once into a ramp, a tile once into a
// texture (the browser rasterises the SVG, as it did for CSS); a frame is a few quads.
import { fans, flatten } from './glPath.ts';
import { linearGradientOf, rgbaOf, type Rgba } from './glSky.ts';
import { PLUME_POINTS, plumeBox, type PlumeLook } from './plumes.ts';
import { springBox, type SpringLook } from './springs.ts';
import type { Tint } from './tint.ts';
import type { FallLayer } from './weather.ts';
import { requestProgram, resolveAll, ZERO_GLSL, type Program, type ProgramRef } from './glProgram.ts';
import { maxSamples } from './glLimits.ts';

export type Rect = { x: number; y: number; w: number; h: number };
/** A light's pool on the ground (lib/gateLight.ts `pool`): its ellipse, and its strength at the centre. */
export type Pool = { x: number; y: number; rx: number; ry: number; peak: number };
/** A radial gradient's stop: where (a share of the radius), and its CSS colour. */
export type RadialStop = { at: number; color: string };

export type Paint =
  /** A plain CSS colour. */
  | { color: string }
  /** One of the scene's colours (its CSS variable `--<slot>`). */
  | { slot: string }
  /** A CSS linear-gradient over the whole scene, as a `.scene-layer`'s background (or a plain colour). */
  | { css: string }
  /** A circle's radial gradient: centre and radius (px), its stops. */
  | { radial: { x: number; y: number; r: number; stops: RadialStop[] } };

/** A fill: a paint (lit by a tint), cut by a clip, masked by a tile or by light pools. */
export type Fill = {
  kind: 'fill';
  paint: Paint;
  /** The light of the hour on it (lib/tint.ts): out = in × k + o, per channel. */
  tint?: Tint | null;
  opacity: number;
  /** Where it is cut: a CSS `polygon()` (px, or % of the scene) or an SVG path; `evenodd` its rule (else nonzero). */
  clip?: string | null;
  evenodd?: boolean;
  /** A mask: a tile's alpha repeated from the scene's corner (CSS mask-image), or light pools (their union). */
  tile?: { url: string; size: [number, number] } | null;
  pools?: Pool[] | null;
  /** Only within this box (px): what it covers, and no more. */
  rect?: Rect | null;
  /** Added as light (CSS mix-blend-mode: screen), else laid over. */
  blend?: 'screen';
  /** Its opacity times the event horizon's flicker now. */
  flicker?: boolean;
};

/** A tiled layer of rain, snow, dust, ash or fog (lib/weather.ts FallLayer), over the view. */
export type Fall = { kind: 'fall'; layer: FallLayer; view: { width: number; height: number } };

/** Rain drops ringing a puddle: each ring's ellipse (px), its colour (what it reflects) and its delay (s). */
export type Ripples = { kind: 'ripples'; rings: { x: number; y: number; rx: number; ry: number; color: Rgba; delay: number }[]; opacity: number };

/** The lightning's bolt: its segments (x0, y0, x1, y1 in turn), its width (px), how bright. */
export type Bolt = { kind: 'bolt'; segments: number[]; width: number; opacity: number };

/** The lit chevrons' glow in thick air (lib/gateLight.ts chevronBloom): their shapes blurred twice, a colour. */
export type Bloom = { kind: 'bloom'; d: string; near: number; far: number; alpha: number; color: Rgba; opacity: number; box: Rect };

/** Smoke or steam rising from the land (lib/plumes.ts): its billows rise along it as time goes. */
export type Plume = { kind: 'plume' } & PlumeLook;

/** A hot spring on the near ground (lib/springs.ts). */
export type Spring = { kind: 'spring' } & SpringLook;

export type Pass = Fill | Fall | Ripples | Bolt | Bloom | Plume | Spring;

/**
 * Where a plume's billows are at each point of its centre line (lib/plumes.ts points): how many of its half widths
 * along it, so that they grow as it widens, and slide along it without shearing as time goes.
 */
export function billowsAlong(points: readonly number[]): number[] {
  const out = [0];
  for (let i = 4; i + 3 < points.length; i += 4) {
    const len = Math.hypot(points[i]! - points[i - 4]!, points[i + 1]! - points[i - 3]!);
    out.push(out[out.length - 1]! + len / Math.max(0.5, (points[i + 2]! + points[i - 2]!) / 2));
  }
  return out;
}

// ------------------------------------------------------------------------------------------ building the passes

/** Fog thickest far away: transparent down to `from`, the fog's colour from `to` down (PlanetScene's fogLayer). */
export function fogVeil(color: string, opacity: number, from: number, to: number, height: number): Fill | null {
  if (opacity <= 0.01) return null;
  return { kind: 'fill', paint: { css: `linear-gradient(to bottom, transparent ${from}px, ${color} ${to}px, ${color} 100%)` }, opacity, rect: { x: 0, y: Math.max(0, Math.floor(from)), w: Infinity, h: height } };
}

/** The ground's fill under the light of the hour: `tint` null under a white light (no filter: the fill as it is). */
export function groundFill(clip: string, fill: string, tint: Tint | null): Fill {
  return { kind: 'fill', paint: { css: fill }, tint, opacity: 1, clip };
}

/** Snow on a layer of land: patches first (the snow patches' tile as a mask), then all of it (PlanetScene's snowOn). */
export function snowFills(clip: string, color: string, snow: number, veil: number, patches: string): Fill[] {
  if (snow <= 0.02) return [];
  const out: Fill[] = [{ kind: 'fill', paint: { color }, opacity: Math.min(1, snow * 1.8) * (1 - veil * 0.5), clip, tile: { url: patches, size: [600, 300] } }];
  const all = Math.min(1, Math.max(0, (snow - 0.35) * 1.6)) * (1 - veil * 0.5);
  if (all > 0) out.push({ kind: 'fill', paint: { color }, opacity: all, clip });
  return out;
}

/** The light pools of a CSS mask of radial gradients (lib/gateLight.ts `pool`): read back from its numbers. */
export function poolsOf(mask: string): Pool[] {
  const out: Pool[] = [];
  const re = /radial-gradient\(ellipse\s+(-?[\d.]+)px\s+(-?[\d.]+)px\s+at\s+(-?[\d.]+)px\s+(-?[\d.]+)px,\s*rgba\(0,\s*0,\s*0,\s*([\d.]+)\)/g;
  for (const m of mask.matchAll(re)) out.push({ rx: Number(m[1]), ry: Number(m[2]), x: Number(m[3]), y: Number(m[4]), peak: Number(m[5]) });
  return out;
}

/** The segments of a path of straight lines (the lightning's bolt): x0, y0, x1, y1 in turn. */
export function segmentsOf(d: string): number[] {
  const out: number[] = [];
  for (const poly of flatten(d)) {
    const p = poly.points;
    for (let i = 0; i + 3 < p.length; i += 2) out.push(p[i]!, p[i + 1]!, p[i + 2]!, p[i + 3]!);
  }
  return out;
}

/** A CSS `polygon()` (px, or % of a `width` × `height` box) or an SVG path, as polygons (x, y in turn). */
export function clipPolygons(clip: string, width: number, height: number): number[][] {
  const m = /^\s*polygon\(([\s\S]*)\)\s*$/i.exec(clip);
  if (!m) return flatten(clip).map((p) => p.points);
  const points: number[] = [];
  for (const pair of m[1]!.split(',')) {
    const [x, y] = pair.trim().split(/\s+/);
    const at = (v: string | undefined, size: number) => (v?.endsWith('%') ? (parseFloat(v) / 100) * size : parseFloat(v ?? '0'));
    points.push(at(x, width), at(y, height));
  }
  return [points];
}

/** The box a pass covers in a `width` × `height` scene (px), or null when it draws nothing. */
export function passBox(pass: Pass, width: number, height: number): Rect | null {
  const scene: Rect = { x: 0, y: 0, w: width, h: height };
  const cut = (r: Rect | null): Rect | null => {
    if (!r) return null;
    const x0 = Math.max(0, r.x);
    const y0 = Math.max(0, r.y);
    const x1 = Math.min(width, r.x + r.w);
    const y1 = Math.min(height, r.y + r.h);
    return x1 > x0 && y1 > y0 ? { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } : null;
  };
  const ofPoints = (xy: number[], pad: number): Rect | null => {
    if (xy.length < 2) return null;
    let x0 = Infinity;
    let y0 = Infinity;
    let x1 = -Infinity;
    let y1 = -Infinity;
    for (let i = 0; i + 1 < xy.length; i += 2) {
      x0 = Math.min(x0, xy[i]!);
      x1 = Math.max(x1, xy[i]!);
      y0 = Math.min(y0, xy[i + 1]!);
      y1 = Math.max(y1, xy[i + 1]!);
    }
    return { x: x0 - pad, y: y0 - pad, w: x1 - x0 + 2 * pad, h: y1 - y0 + 2 * pad };
  };
  switch (pass.kind) {
    case 'fill': {
      if (pass.opacity <= 0) return null;
      let r: Rect | null = pass.rect ? { ...pass.rect, w: Math.min(pass.rect.w, width - pass.rect.x) } : scene;
      if (pass.clip) {
        const key = `${width}x${height}|${pass.clip}`;
        let b = clipBoxes.get(key);
        if (b === undefined) {
          if (clipBoxes.size > 64) clipBoxes.clear();
          b = ofPoints(clipPolygons(pass.clip, width, height).flat(), 1);
          clipBoxes.set(key, b);
        }
        r = intersect(r, b);
      }
      if (pass.pools?.length) r = intersect(r, unionOf(pass.pools.map((p) => ({ x: p.x - p.rx - 1, y: p.y - p.ry - 1, w: 2 * p.rx + 2, h: 2 * p.ry + 2 }))));
      return cut(r);
    }
    case 'fall':
      return pass.layer.opacity > 0 ? cut({ x: 0, y: 0, w: pass.view.width, h: pass.view.height }) : null;
    case 'ripples':
      return pass.rings.length ? cut(unionOf(pass.rings.map((r) => ({ x: r.x - 1, y: r.y - 1, w: 2 * r.rx + 4, h: 2 * r.ry + 4 })))) : null;
    case 'bolt':
      return pass.opacity > 0 ? cut(ofPoints(pass.segments, pass.width + 30)) : null;
    case 'bloom':
      return cut(pass.box);
    case 'plume':
      return pass.opacity > 0.003 ? cut(plumeBox(pass.points)) : null;
    case 'spring':
      return cut(springBox(pass));
  }
}

function intersect(a: Rect | null, b: Rect | null): Rect | null {
  if (!a || !b) return null;
  const x0 = Math.max(a.x, b.x);
  const y0 = Math.max(a.y, b.y);
  const x1 = Math.min(a.x + a.w, b.x + b.w);
  const y1 = Math.min(a.y + a.h, b.y + b.h);
  return x1 > x0 && y1 > y0 ? { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } : null;
}

export function unionOf(rects: (Rect | null)[]): Rect | null {
  let out: Rect | null = null;
  for (const r of rects) {
    if (!r) continue;
    if (!out) out = { ...r };
    else {
      const x0 = Math.min(out.x, r.x);
      const y0 = Math.min(out.y, r.y);
      out = { x: x0, y: y0, w: Math.max(out.x + out.w, r.x + r.w) - x0, h: Math.max(out.y + out.h, r.y + r.h) - y0 };
    }
  }
  return out;
}

/** CSS's `ease-out` (cubic-bezier(0, 0, 0.58, 1)) at x. */
export function easeOut(x: number): number {
  const bez = (s: number, p1: number, p2: number) => 3 * (1 - s) * (1 - s) * s * p1 + 3 * (1 - s) * s * s * p2 + s * s * s;
  let lo = 0;
  let hi = 1;
  for (let i = 0; i < 20; i++) {
    const mid = (lo + hi) / 2;
    if (bez(mid, 0, 0.58) < x) lo = mid;
    else hi = mid;
  }
  return bez((lo + hi) / 2, 0, 1);
}

/** A rain ring `t` s into its 1.4 s (app.css scene-ripple): its scale and its opacity from `base` (the ring's own). */
export function rippleAt(t: number, base: number): { scale: number; opacity: number } {
  const u = ((t / 1.4) % 1 + 1) % 1;
  const scale = 0.15 + 0.85 * easeOut(u);
  const opacity = u < 0.7 ? base + (0.6 - base) * easeOut(u / 0.7) : 0.6 * (1 - easeOut((u - 0.7) / 0.3));
  return { scale, opacity };
}

/** Where a tiled layer's tile is at `t` s (app.css scene-weather-move), stepped by half a pixel, as CSS steps it. */
export function fallShift(layer: FallLayer, t: number): [number, number] {
  const [dx, dy] = layer.move;
  const u = ((t / layer.duration) % 1 + 1) % 1;
  const steps = Math.max(1, Math.ceil(Math.hypot(dx, dy) / 0.5 - 1e-6));
  const s = Math.floor(u * steps) / steps;
  return [dx * s, dy * s];
}

/** A gradient's colour at t (0-1) from its stops, premultiplied (CSS interpolates premultiplied colours). */
function rampAt(stops: { at: number; color: Rgba }[], t: number): Rgba {
  const pre = (c: Rgba): Rgba => [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]];
  if (stops.length === 0) return [0, 0, 0, 0];
  if (t <= stops[0]!.at) return pre(stops[0]!.color);
  for (let i = 1; i < stops.length; i++) {
    const b = stops[i]!;
    if (t <= b.at) {
      const a = stops[i - 1]!;
      const f = b.at - a.at < 1e-9 ? 1 : (t - a.at) / (b.at - a.at);
      const pa = pre(a.color);
      const pb = pre(b.color);
      return [pa[0] + (pb[0] - pa[0]) * f, pa[1] + (pb[1] - pa[1]) * f, pa[2] + (pb[2] - pa[2]) * f, pa[3] + (pb[3] - pa[3]) * f];
    }
  }
  return pre(stops[stops.length - 1]!.color);
}

/** `transparent` as a colour the gradient reader knows. */
const readable = (css: string) => css.replace(/\btransparent\b/gi, 'rgba(0, 0, 0, 0)');

/** A paint's gradient on the scene: its ramp's stops and how t is found (linear: start and direction per px). */
export function paintGradient(paint: Paint, width: number, height: number): { stops: { at: number; color: Rgba }[]; linear: [number, number, number, number] | null; radial: [number, number, number] | null } | null {
  if ('css' in paint) {
    const g = linearGradientOf(readable(paint.css), width, height);
    if (!g) return null;
    return { stops: g.stops, linear: [g.x, g.y, g.dx, g.dy], radial: null };
  }
  if ('radial' in paint) {
    const r = paint.radial;
    const stops = r.stops.map((s) => ({ at: s.at, color: rgbaOf(readable(s.color)) ?? ([0, 0, 0, 0] as Rgba) }));
    return { stops, linear: null, radial: [r.x, r.y, r.r] };
  }
  return null;
}

// ------------------------------------------------------------------------------------------ the WebGL2 part

const RAMP = 512;
const MAX_POOLS = 8;
const MAX_SEGMENTS = 32;
const SAMPLES = 4;

const VS_QUAD = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
uniform vec4 u_rect;
out vec2 v_pos;
void main() {
  v_pos = u_rect.xy + a_unit * u_rect.zw;
  vec2 p = (v_pos - u_box.xy) / u_box.zw * 2.0 - 1.0;
  gl_Position = vec4(p.x, -p.y, 0.0, 1.0);
}`;

/** The falloff of a light's pool (lib/gateLight.ts POOL_STOPS), and the union of up to eight. */
const POOLS_GLSL = `
uniform int u_pools;
uniform vec4 u_pool[${MAX_POOLS}];
uniform float u_peak[${MAX_POOLS}];
float poolAt(vec2 p, vec4 q) {
  float d = length((p - q.xy) / max(q.zw, vec2(0.001)));
  if (d >= 1.0) return 0.0;
  if (d < 0.12) return mix(1.0, 0.62, d / 0.12);
  if (d < 0.28) return mix(0.62, 0.34, (d - 0.12) / 0.16);
  if (d < 0.48) return mix(0.34, 0.16, (d - 0.28) / 0.2);
  if (d < 0.72) return mix(0.16, 0.05, (d - 0.48) / 0.24);
  return mix(0.05, 0.0, (d - 0.72) / 0.28);
}
float poolsAt(vec2 p) {
  if (u_pools <= 0) return 1.0;
  float keep = 1.0;
  for (int i = 0; i < ${MAX_POOLS}; i++) {
    if (i >= u_pools) break;
    keep *= 1.0 - clamp(poolAt(p, u_pool[i]) * u_peak[i], 0.0, 1.0);
  }
  return 1.0 - keep;
}`;

const FS_FILL = `#version 300 es
precision highp float;
in vec2 v_pos;
uniform int u_paint;
uniform vec4 u_color;
uniform sampler2D u_ramp;
uniform vec4 u_lin;
uniform vec3 u_rad;
uniform vec4 u_k;
uniform vec3 u_o;
uniform float u_opacity;
uniform int u_clip;
uniform sampler2D u_clipTex;
uniform vec4 u_clipBox;
uniform int u_tile;
uniform sampler2D u_tileTex;
uniform vec2 u_tileSize;
${POOLS_GLSL}
out vec4 o;
void main() {
  vec4 c = u_color;
  if (u_paint > 0) {
    float t = u_paint == 1 ? dot(v_pos - u_lin.xy, u_lin.zw) : length(v_pos - u_rad.xy) / max(u_rad.z, 0.001);
    c = texture(u_ramp, vec2((clamp(t, 0.0, 1.0) * ${RAMP - 1}.0 + 0.5) / ${RAMP}.0, 0.5));
  }
  if (u_k.w > 0.5 && c.a > 0.0) {
    vec3 s = clamp(c.rgb / c.a * u_k.rgb + u_o, 0.0, 1.0);
    c = vec4(s * c.a, c.a);
  }
  float m = u_opacity;
  if (u_clip == 1) {
    vec2 uv = vec2((v_pos.x - u_clipBox.x) / u_clipBox.z, 1.0 - (v_pos.y - u_clipBox.y) / u_clipBox.w);
    m *= (uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0) ? 0.0 : texture(u_clipTex, uv).r;
  }
  if (u_tile == 1) m *= texture(u_tileTex, v_pos / u_tileSize).a;
  m *= poolsAt(v_pos);
  o = c * m;
}`;

// A tiled layer turned about the view's centre (CSS rotate on the outer box), its tile slid by the shift.
const FS_FALL = `#version 300 es
precision highp float;
in vec2 v_pos;
uniform sampler2D u_tex;
uniform vec4 u_color;
uniform vec2 u_size;
uniform vec2 u_shift;
uniform vec2 u_center;
uniform vec2 u_rot;
uniform vec2 u_outer;
out vec4 o;
void main() {
  vec2 d = v_pos - u_center;
  vec2 q = vec2(d.x * u_rot.x + d.y * u_rot.y, -d.x * u_rot.y + d.y * u_rot.x) + u_outer * 0.5;
  if (q.x < 0.0 || q.y < 0.0 || q.x > u_outer.x || q.y > u_outer.y) discard;
  float a = texture(u_tex, (q - u_shift) / u_size).a;
  o = u_color * a;
}`;

// Rings of rain drops (app.css scene-ripple): each grows from 0.15 to 1 over 1.4 s, eased out, its opacity from its
// own to 0.6 at 70 %, then to none; a 1 px ring (scaled with it), centred on its box as the HTML ring was.
const VS_RIPPLE = `#version 300 es
layout(location = 0) in vec2 a_corner;
layout(location = 1) in vec4 i_ring;
layout(location = 2) in vec4 i_color;
layout(location = 3) in float i_delay;
uniform vec4 u_box;
uniform float u_time;
uniform float u_base;
uniform int u_still;
out vec2 v_local;
flat out vec4 v_radii;
flat out vec4 v_color;
float bez(float s, float p1, float p2) { return 3.0 * (1.0 - s) * (1.0 - s) * s * p1 + 3.0 * (1.0 - s) * s * s * p2 + s * s * s; }
float easeOut(float x) {
  float lo = 0.0;
  float hi = 1.0;
  for (int i = 0; i < 16; i++) {
    float mid = 0.5 * (lo + hi);
    if (bez(mid, 0.0, 0.58) < x) lo = mid; else hi = mid;
  }
  return bez(0.5 * (lo + hi), 0.0, 1.0);
}
void main() {
  float u = fract((u_time + i_delay) / 1.4);
  float scale = 0.15 + 0.85 * easeOut(u);
  float opacity = u < 0.7 ? mix(u_base, 0.6, easeOut(u / 0.7)) : 0.6 * (1.0 - easeOut((u - 0.7) / 0.3));
  // Less motion asked for: the ring as it stands without its animation (whole, at its own opacity).
  if (u_still == 1) {
    scale = 1.0;
    opacity = u_base;
  }
  vec2 outer = (i_ring.zw + 1.0) * scale;
  vec2 inner = i_ring.zw * scale;
  v_radii = vec4(outer, inner);
  v_color = vec4(i_color.rgb, i_color.a * opacity);
  v_local = a_corner * (outer + 1.0);
  vec2 c = (i_ring.xy + 1.0 + v_local - u_box.xy) / u_box.zw * 2.0 - 1.0;
  gl_Position = vec4(c.x, -c.y, 0.0, 1.0);
}`;
const FS_RIPPLE = `#version 300 es
precision highp float;
in vec2 v_local;
flat in vec4 v_radii;
flat in vec4 v_color;
uniform float u_dpr;
out vec4 o;
float inside(vec2 p, vec2 r) {
  float k = length(p / max(r, vec2(0.001)));
  float px = (k - 1.0) * min(r.x, r.y);
  return clamp(0.5 - px * u_dpr, 0.0, 1.0);
}
void main() {
  float a = max(0.0, inside(v_local, v_radii.xy) - inside(v_local, v_radii.zw)) * v_color.a;
  o = vec4(v_color.rgb * a, a);
}`;

// The bolt (app.css .scene-bolt): a round-joined stroke, its two drop-shadows' glows (σ 3 and 9 px), from each pixel's
// distance to its segments.
const FS_BOLT = `#version 300 es
precision highp float;
in vec2 v_pos;
uniform vec4 u_seg[${MAX_SEGMENTS}];
uniform int u_count;
uniform float u_width;
uniform float u_opacity;
uniform float u_dpr;
out vec4 o;
float erf1(float x) {
  float x2 = x * x;
  return sign(x) * sqrt(1.0 - exp(-x2 * (1.27324 + 0.147 * x2) / (1.0 + 0.147 * x2)));
}
float line(float d, float w, float s) { return 0.5 * (erf1((d + w * 0.5) / (s * 1.41421356)) - erf1((d - w * 0.5) / (s * 1.41421356))); }
void main() {
  float d = 1e9;
  for (int i = 0; i < ${MAX_SEGMENTS}; i++) {
    if (i >= u_count) break;
    vec4 s = u_seg[i];
    vec2 ab = s.zw - s.xy;
    float h = clamp(dot(v_pos - s.xy, ab) / max(dot(ab, ab), 0.0001), 0.0, 1.0);
    d = min(d, length(v_pos - s.xy - ab * h));
  }
  float core = clamp((u_width * 0.5 - d) * u_dpr + 0.5, 0.0, 1.0);
  float near = line(d, u_width, 3.0);
  // The second shadow is of the stroke with its first glow: a little wider.
  float far = line(d, u_width + 6.0, 9.5);
  vec3 col = vec3(0.957, 0.965, 1.0);
  vec3 glow1 = vec3(0.722, 0.784, 1.0);
  vec3 glow2 = vec3(0.561, 0.659, 1.0);
  // The stroke over its first glow, both over the second (CSS applies the second shadow to the first's result).
  vec4 a = vec4(glow1 * near, near);
  a = vec4(col, 1.0) * core + a * (1.0 - core);
  vec4 b = vec4(glow2 * far, far);
  vec4 r = a + b * (1.0 - a.a);
  o = r * u_opacity;
}`;

// Smoke or steam rising (lib/plumes.ts): each pixel's nearest place on its centre line, how far across it (in its half
// widths there) and how far along; its edge ragged and its inside patchy with billows that rise along it (a noise
// read along it in its own half widths, slid as time goes, a finer one churning faster); thinning out towards its end.
// Lit as one mass, a column rounding off at its sides, roughened by the billows: its sunlit side, its body, its shade;
// a sun behind it lights its thin edges; the crater's light on its underside, flickering.
const FS_PLUME = `#version 300 es
precision highp float;
in vec2 v_pos;
// Its centre line: x, y, half width, how far along (0 its foot, 1 its end); the billows' place at each point.
uniform vec4 u_pt[${PLUME_POINTS}];
uniform float u_bil[${PLUME_POINTS}];
uniform vec3 u_lit;
uniform vec3 u_body;
uniform vec3 u_shade;
uniform vec4 u_glow;
// The sun (right, up, ahead) and how much of it shows.
uniform vec4 u_sun;
uniform float u_opacity;
// How far its billows have risen (in its foot's half widths), the time (s), its own number, whether it is steam.
uniform float u_rise;
uniform float u_t;
uniform float u_seed;
uniform int u_steam;
${ZERO_GLSL}
out vec4 o;

float hash2(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}
float vnoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), f.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
  float s = 0.0;
  float a = 0.5;
  for (int i = 0; i < 4 + u_zero; i++) {
    s += a * vnoise(p);
    p = p * 2.07 + vec2(13.7, 7.1);
    a *= 0.5;
  }
  return s;
}

void main() {
  float best = 1e9;
  float along = 0.0;
  float bil = 0.0;
  float across = 0.0;
  float r = 1.0;
  vec2 c = vec2(0.0);
  vec2 dir = vec2(0.0, -1.0);
  for (int i = 0; i < ${PLUME_POINTS - 1}; i++) {
    vec4 a = u_pt[i];
    vec4 b = u_pt[i + 1];
    vec2 ab = b.xy - a.xy;
    float h = clamp(dot(v_pos - a.xy, ab) / max(dot(ab, ab), 1e-4), 0.0, 1.0);
    vec2 p = a.xy + ab * h;
    float w = mix(a.z, b.z, h);
    float d = length(v_pos - p) / w;
    if (d < best) {
      best = d;
      along = mix(a.w, b.w, h);
      bil = mix(u_bil[i], u_bil[i + 1], h);
      r = w;
      c = p;
      dir = normalize(ab + 1e-5);
    }
  }
  vec2 perp = vec2(-dir.y, dir.x);
  across = dot(v_pos - c, perp) / r;
  // Its billows: read along it in its half widths, rising as time goes; a finer churn rising faster.
  vec2 at = vec2(mod(u_seed, 31.0), mod(u_seed * 7.0, 37.0)) * 1.7;
  vec2 uv = vec2(bil * 0.55 - u_rise, across * 0.7) + at;
  float n1 = fbm(uv);
  float n2 = fbm(uv * 2.3 + vec2(-u_rise * 0.8, 3.1));
  // (Eaten away as it goes, steam the faster: it breaks into wisps.)
  float edge = best + (n1 - 0.5) * 1.1 + (n2 - 0.5) * 0.4 + along * (u_steam == 1 ? 0.6 : 0.25);
  // Its billows' edges sharp near the vent (ash bursting out), softer as it spreads and thins.
  float soft = mix(0.18, 0.7, along) + (u_steam == 1 ? 0.15 : 0.0);
  float dens = smoothstep(1.0, 1.0 - soft, edge);
  // (Within its box: its ragged edge reaches no farther than 1.8 of its half widths.)
  dens *= smoothstep(1.75, 1.45, best);
  // Thinning out as it goes (steam sooner: it evaporates), patchy inside.
  float end = u_steam == 1 ? 0.5 : 0.72;
  dens *= 1.0 - smoothstep(end, 1.0, along + (n1 - 0.5) * 0.3);
  dens *= mix(1.0, 0.5, along);
  dens *= 0.65 + 0.7 * n2;
  // Nothing below its vent.
  vec4 foot = u_pt[0];
  dens *= smoothstep(foot.y + foot.z * 0.4, foot.y - foot.z * 0.3, v_pos.y);
  dens = clamp(dens, 0.0, 1.0);
  float alpha = dens * u_opacity;
  if (alpha < 0.002) discard;
  // Its facing: a column rounding off at its sides, roughened by its billows (towards the eye: +z; y up).
  float e = 0.06;
  vec2 g = vec2(fbm(uv + vec2(e, 0.0)) - n1, fbm(uv + vec2(0.0, e)) - n1) / e;
  vec2 gs = dir * g.x + perp * g.y;
  vec2 q = (v_pos - c) / r;
  vec3 nrm = normalize(vec3(q.x - gs.x * 0.45, -(q.y - gs.y * 0.45), sqrt(max(0.05, 1.0 - min(1.0, dot(q, q))))));
  vec3 sun = normalize(vec3(u_sun.x, u_sun.y, -u_sun.z) + 1e-5);
  float lam = dot(nrm, sun);
  float shows = u_sun.w * smoothstep(-0.12, 0.05, u_sun.y);
  vec3 col = mix(u_body, u_lit, smoothstep(0.0, 0.45, lam) * shows);
  col = mix(col, u_shade, smoothstep(0.0, -0.45, lam) * mix(0.35, 0.9, shows));
  // Thick smoke darker inside (it takes in the light).
  if (u_steam == 0) col *= mix(1.0, 0.8, dens * dens);
  // A sun behind it: its thin edges shining.
  float behind = smoothstep(0.0, 0.7, u_sun.z) * shows;
  col = mix(col, u_lit * 1.1, behind * (1.0 - dens) * 0.6);
  // The crater's light on the smoke over it: on its mass alone (no light in the air round it), patchy with its
  // billows, on their undersides most, fading up the plume, flickering.
  float glow = 1.4 * u_glow.a * exp(-along / 0.18) * smoothstep(0.15, 0.75, dens) * (0.35 + 0.9 * n2);
  glow *= (0.85 + 0.15 * sin(u_t * 2.3 + u_seed)) * (0.5 + 0.5 * max(0.0, -nrm.y));
  col += u_glow.rgb * glow;
  o = vec4(col * alpha, alpha);
}`;

// A hot spring (lib/springs.ts), on the ground's plane (its circle foreshortened into the ellipse it is given): its rim
// in lobes and wiggles, never round; its water deep in the middle, shallow to its edge, the sky in it; the bands of
// what grows round it (or the minerals it leaves), each edge wandering on its own; its runoff in channels out across
// its crust of sinter, which fades into the ground. Still: drawn once.
const FS_SPRING = `#version 300 es
precision highp float;
in vec2 v_pos;
// Its middle and half axes (px), its own number.
uniform vec4 u_ell;
uniform float u_seed;
uniform vec3 u_deep;
uniform vec3 u_shallow;
uniform vec3 u_b0;
uniform vec3 u_b1;
uniform vec3 u_b2;
uniform vec3 u_run;
uniform vec3 u_sinter;
uniform vec3 u_sky;
${ZERO_GLSL}
out vec4 o;

float hash2(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}
float vnoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), f.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
  float s = 0.0;
  float a = 0.5;
  for (int i = 0; i < 4 + u_zero; i++) {
    s += a * vnoise(p);
    p = p * 2.07 + vec2(13.7, 7.1);
    a *= 0.5;
  }
  return s;
}

void main() {
  vec2 q = (v_pos - u_ell.xy) / u_ell.zw;
  vec2 at = vec2(mod(u_seed, 31.0), mod(u_seed * 7.0, 37.0)) * 1.7;
  float r = length(q);
  vec2 dq = q / max(r, 1e-4);
  // Its shape: lobes round it (a noise read round the circle: no seam), finer wiggles on its edges.
  float lobes = fbm(dq * 1.4 + at) - 0.5;
  float fine = fbm(q * 3.5 + at * 1.3) - 0.5;
  float rr = r * (1.0 + 0.45 * lobes) + 0.14 * fine;
  // Each band's edge wanders on its own, wider here, narrower there.
  float wob = (fbm(q * 1.6 + at + 4.0) - 0.5) * 0.3;
  float aa = max(fwidth(rr), 1e-3);
  float s = rr + wob;
  // Its water: deep, shallow to its edge, the sky in it (seen this flat, the water shows mostly the sky).
  vec3 water = mix(u_deep, u_shallow, smoothstep(0.2, 0.62, s));
  water = mix(water, u_sky, 0.4 + 0.2 * smoothstep(0.25, 0.62, s));
  // The mats run out from it in fingers, each as far as its runoff goes (a noise read round it and outwards).
  float fingers = fbm(dq * 6.0 + at * 2.0 + vec2(rr * 0.7, 0.0));
  float reach = 0.9 + 0.45 * smoothstep(0.38, 0.75, fingers);
  vec3 band = mix(u_b0, u_b1, smoothstep(0.64, 0.74, s));
  band = mix(band, u_b2, smoothstep(0.76, 0.88, s));
  band = mix(band, u_run, 0.75 * smoothstep(reach - 0.3, reach, s));
  vec3 col = mix(water, band, smoothstep(0.6 - aa, 0.6 + aa, s));
  // Beyond them its crust of sinter, fading into the ground.
  col = mix(col, u_sinter, smoothstep(reach - aa, reach + aa + 0.05, s));
  // Its lip: a thin pale line of sinter where the water meets the mats.
  col = mix(col, u_sinter, 0.5 * (1.0 - smoothstep(0.0, 0.025 + aa, abs(s - 0.6))));
  float alpha = 1.0 - smoothstep(reach + 0.05, reach + 0.35, s + 0.2 * fine);
  if (alpha < 0.003) discard;
  o = vec4(col * alpha, alpha);
}`;

// A texture over a box: the land's layers laid on the canvas, the glows; masked by light pools.
const FS_TEX = `#version 300 es
precision highp float;
in vec2 v_pos;
uniform sampler2D u_tex;
uniform vec4 u_texBox;
uniform vec4 u_tint;
uniform int u_red;
uniform float u_opacity;
${POOLS_GLSL}
out vec4 o;
void main() {
  vec2 uv = vec2((v_pos.x - u_texBox.x) / u_texBox.z, 1.0 - (v_pos.y - u_texBox.y) / u_texBox.w);
  vec4 s = texture(u_tex, uv);
  // A mask (its red) as white light of that alpha.
  if (u_red == 1) s = vec4(s.r);
  o = s * u_tint * u_opacity * poolsAt(v_pos);
}`;

// A clip's windings into the stencil, then white where they don't cancel.
const VS_CLIP = `#version 300 es
layout(location = 0) in vec2 a_pos;
uniform vec4 u_box;
void main() {
  vec2 p = (a_pos - u_box.xy) / u_box.zw * 2.0 - 1.0;
  gl_Position = vec4(p.x, -p.y, 0.0, 1.0);
}`;
const FS_WHITE = `#version 300 es
precision mediump float;
out vec4 o;
void main() { o = vec4(1.0); }`;

// A Gaussian blur of a mask's red channel, along one axis.
const VS_FULL = `#version 300 es
layout(location = 0) in vec2 a_unit;
out vec2 v_uv;
void main() {
  v_uv = a_unit;
  gl_Position = vec4(a_unit * 2.0 - 1.0, 0.0, 1.0);
}`;
const FS_BLUR = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_step;
uniform float u_sigma;
out vec4 o;
void main() {
  int r = int(ceil(u_sigma * 3.0));
  float sum = 0.0;
  float total = 0.0;
  for (int i = -48; i <= 48; i++) {
    if (i < -r || i > r) continue;
    float w = exp(-float(i * i) / (2.0 * u_sigma * u_sigma));
    vec2 uv = v_uv + u_step * float(i);
    float inside = step(0.0, uv.x) * step(uv.x, 1.0) * step(0.0, uv.y) * step(uv.y, 1.0);
    sum += texture(u_tex, uv).r * w * inside;
    total += w;
  }
  o = vec4(sum / total);
}`;


const bloomKey = (pass: Bloom) => JSON.stringify([pass.d, pass.near, pass.far, pass.alpha, pass.color, pass.box]);

/** The clips' boxes, as `passBox` finds them (a clip is the same for many frames). */
const clipBoxes = new Map<string, Rect | null>();

/** What a frame needs to draw the passes: the canvas's box (px in the scene), the time, the scene's colours. */
/** `gust`: the wind's gusts now (shared weather.ts `gustFactor`, 1 the mean wind), slanting the rain and the snow more or less. */
export type PassFrame = { box: Rect; dpr: number; t: number; vars: Record<string, string>; flicker: number; still: boolean; gust?: number };

/**
 * A falling layer's slant (degrees) in a gust: what falls is blown sideways as fast as the wind blows, so the slant's
 * tangent goes with the wind's speed (`gust` times the mean); none without wind (dust and fog drift level).
 */
export function slantIn(angle: number, gust = 1): number {
  if (!angle || gust === 1) return angle;
  return (Math.atan(Math.tan((angle * Math.PI) / 180) * Math.max(0, gust)) * 180) / Math.PI;
}

/** The pass drawer's programs (lib/glProgram.ts: compiled aside, shared by every drawer of the context). */
type PassPrograms = 'fill' | 'fall' | 'ripple' | 'bolt' | 'tex' | 'white' | 'blur';
/** Those asked for when a planet first shows some (most have neither plumes nor hot springs). */
type LatePrograms = 'plume' | 'spring';

/** Draws passes in a WebGL2 context it shares (the land's): its programs, and what it made once for them. */
export class PassDrawer {
  private gl: WebGL2RenderingContext;
  private refs!: Record<PassPrograms, ProgramRef>;
  private compiledAll = false;
  private late: Partial<Record<LatePrograms, ProgramRef>> = {};
  /** A plume or a spring left out while its program compiles: drawn once it is ready (`lateReady`). */
  private awaiting = false;
  private broken = false;
  private fill!: Program;
  private fall!: Program;
  private ripple!: Program;
  private bolt!: Program;
  private tex!: Program;
  private white!: Program;
  private blur!: Program;
  private quad!: WebGLVertexArrayObject;
  private ringVao!: WebGLVertexArrayObject;
  private ringBuffer!: WebGLBuffer;
  private ramps = new Map<string, { tex: WebGLTexture; used: boolean }>();
  private clips = new Map<string, { tex: WebGLTexture | null; box: Rect; used: boolean }>();
  private tiles = new Map<string, { tex: WebGLTexture | null; used: boolean; failed: boolean }>();
  private blooms = new Map<string, { tex: WebGLTexture; box: Rect; used: boolean }>();
  private size = { width: 0, height: 0, dpr: 1 };
  /** A tile has loaded since: the frame is drawn again. */
  ready = false;
  disposed = false;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.init();
  }

  /**
   * Programs and buffers (again after a context is restored: everything else is made again as it is needed). The
   * programs are compiled aside (lib/glProgram.ts): nothing is drawn until `compiled` says they all are.
   */
  init() {
    const gl = this.gl;
    // Their samplers' units, once each is ready.
    const textures = (p: Program) => {
      if (p.u.u_ramp) gl.uniform1i(p.u.u_ramp, 0);
      if (p.u.u_clipTex) gl.uniform1i(p.u.u_clipTex, 1);
      if (p.u.u_tileTex) gl.uniform1i(p.u.u_tileTex, 2);
      if (p.u.u_tex) gl.uniform1i(p.u.u_tex, 0);
    };
    const tex0 = (p: Program) => gl.uniform1i(p.u.u_tex!, 0);
    this.compiledAll = false;
    this.broken = false;
    this.late = {};
    this.awaiting = false;
    // Asked now, before the programs go (asked later, it would wait for them).
    maxSamples(gl);
    this.refs = {
      fill: requestProgram(gl, VS_QUAD, FS_FILL, textures),
      fall: requestProgram(gl, VS_QUAD, FS_FALL, tex0),
      ripple: requestProgram(gl, VS_RIPPLE, FS_RIPPLE),
      bolt: requestProgram(gl, VS_QUAD, FS_BOLT),
      tex: requestProgram(gl, VS_QUAD, FS_TEX, textures),
      white: requestProgram(gl, VS_CLIP, FS_WHITE),
      blur: requestProgram(gl, VS_FULL, FS_BLUR, tex0),
    };
    this.quad = gl.createVertexArray()!;
    gl.bindVertexArray(this.quad);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    this.ringVao = gl.createVertexArray()!;
    gl.bindVertexArray(this.ringVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    this.ringBuffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.ringBuffer);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 36, 0);
    gl.vertexAttribDivisor(1, 1);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 4, gl.FLOAT, false, 36, 16);
    gl.vertexAttribDivisor(2, 1);
    gl.enableVertexAttribArray(3);
    gl.vertexAttribPointer(3, 1, gl.FLOAT, false, 36, 32);
    gl.vertexAttribDivisor(3, 1);
    gl.bindVertexArray(null);
  }

  /** Whether all its programs are ready to draw with (asked each frame until they are; `failed` if one never will be). */
  compiled(): boolean {
    if (this.compiledAll) return true;
    const { programs, failed } = resolveAll(this.refs);
    this.broken = failed;
    if (!programs) return false;
    Object.assign(this, programs);
    this.compiledAll = true;
    return true;
  }

  /** One of its programs will never be ready (lib/glProgram.ts said why in the console). */
  get failed(): boolean {
    return this.broken || Object.values(this.late).some((r) => r.failed);
  }

  /** The plume's or the spring's program, asked for when one is first drawn; null until it is ready. */
  private lateProgram(name: LatePrograms): Program | null {
    const ref = (this.late[name] ??= requestProgram(this.gl, VS_QUAD, name === 'plume' ? FS_PLUME : FS_SPRING));
    const p = ref.get();
    if (!p && !ref.failed) this.awaiting = true;
    return p;
  }

  /** Whether what was left out for want of its program can be drawn now: the frame is drawn again (asked each frame). */
  lateReady(): boolean {
    if (!this.awaiting || Object.values(this.late).some((r) => !r.get() && !r.failed)) return false;
    this.awaiting = false;
    return true;
  }

  /** Forgets what the context held (it was lost): made again as needed once it is back. */
  forget() {
    this.ramps.clear();
    this.clips.clear();
    this.tiles.clear();
    this.blooms.clear();
  }

  /** Makes what the passes need (masks, ramps, tiles, glows) and frees what they no longer do. */
  prepare(passes: Pass[], width: number, height: number, dpr: number) {
    if (this.size.width !== width || this.size.height !== height || this.size.dpr !== dpr) {
      this.freeAll();
      this.size = { width, height, dpr };
    }
    for (const m of [this.ramps, this.clips, this.tiles, this.blooms]) for (const v of m.values()) v.used = false;
    for (const pass of passes) {
      if (pass.kind === 'fill') {
        if (pass.clip) this.clipOf(pass.clip, !!pass.evenodd);
        const g = paintGradient(pass.paint, width, height);
        if (g) this.rampOf(pass.paint, g.stops);
        if (pass.tile) this.tileOf(pass.tile.url, pass.tile.size);
      } else if (pass.kind === 'fall') this.tileOf(pass.layer.tile, pass.layer.size);
      else if (pass.kind === 'bloom') this.bloomOf(pass);
    }
    const gl = this.gl;
    for (const [k, v] of this.ramps) if (!v.used) (gl.deleteTexture(v.tex), this.ramps.delete(k));
    for (const [k, v] of this.clips) if (!v.used) (v.tex && gl.deleteTexture(v.tex), this.clips.delete(k));
    for (const [k, v] of this.tiles) if (!v.used) (v.tex && gl.deleteTexture(v.tex), this.tiles.delete(k));
    for (const [k, v] of this.blooms) if (!v.used) (gl.deleteTexture(v.tex), this.blooms.delete(k));
  }

  /** Whether the passes move by themselves (falling tiles, rain rings, rising smoke): drawn again every frame. */
  moving(passes: Pass[], still: boolean): boolean {
    return !still && passes.some((p) => (p.kind === 'fall' && p.layer.opacity > 0) || (p.kind === 'ripples' && p.rings.length > 0) || (p.kind === 'plume' && p.opacity > 0.003));
  }

  private paintKey(paint: Paint) {
    return JSON.stringify(paint);
  }

  private rampOf(paint: Paint, stops: { at: number; color: Rgba }[]) {
    const key = this.paintKey(paint);
    const had = this.ramps.get(key);
    if (had) {
      had.used = true;
      return had.tex;
    }
    const gl = this.gl;
    const data = new Float32Array(RAMP * 4);
    for (let i = 0; i < RAMP; i++) data.set(rampAt(stops, i / (RAMP - 1)), i * 4);
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, RAMP, 1, 0, gl.RGBA, gl.FLOAT, data);
    this.ramps.set(key, { tex, used: true });
    return tex;
  }

  /** A clip drawn into a mask over its box, multisampled (its windings counted in the stencil, SVG's way). */
  private clipOf(clip: string, evenodd: boolean) {
    const key = `${evenodd ? 'e' : 'n'}|${clip}`;
    const had = this.clips.get(key);
    if (had) {
      had.used = true;
      return had;
    }
    const gl = this.gl;
    const { width, height, dpr } = this.size;
    const polys = clipPolygons(clip, width, height).filter((p) => p.length >= 6);
    const xy = polys.flat();
    let x0 = Infinity;
    let y0 = Infinity;
    let x1 = -Infinity;
    let y1 = -Infinity;
    for (let i = 0; i + 1 < xy.length; i += 2) {
      x0 = Math.min(x0, xy[i]!);
      x1 = Math.max(x1, xy[i]!);
      y0 = Math.min(y0, xy[i + 1]!);
      y1 = Math.max(y1, xy[i + 1]!);
    }
    // Whole device pixels, within the scene.
    const bx0 = Math.max(0, Math.floor(x0 * dpr) / dpr);
    const by0 = Math.max(0, Math.floor(y0 * dpr) / dpr);
    const bx1 = Math.min(width, Math.ceil(x1 * dpr) / dpr);
    const by1 = Math.min(height, Math.ceil(y1 * dpr) / dpr);
    const box = { x: bx0, y: by0, w: Math.max(0, bx1 - bx0), h: Math.max(0, by1 - by0) };
    const w = Math.round(box.w * dpr);
    const h = Math.round(box.h * dpr);
    if (!(w > 0 && h > 0)) {
      const entry = { tex: null, box, used: true };
      this.clips.set(key, entry);
      return entry;
    }
    const fan = new Float32Array(fans(polys.map((points) => ({ points, closed: true }))));
    const cover = new Float32Array([box.x, box.y, box.x + box.w, box.y, box.x + box.w, box.y + box.h, box.x, box.y, box.x + box.w, box.y + box.h, box.x, box.y + box.h]);
    const tex = this.target(w, h, gl.R8);
    this.drawWhite(w, h, box, fan, cover, evenodd, tex);
    const entry = { tex, box, used: true };
    this.clips.set(key, entry);
    return entry;
  }

  /** A texture to draw into (`format` R8 or RGBA8), linear, clamped. */
  private target(w: number, h: number, format: number) {
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, format, w, h);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return tex;
  }

  /** Fills `fan`'s nonzero (or even-odd) coverage white into `tex` (w × h px over `box`), multisampled. */
  private drawWhite(w: number, h: number, box: Rect, fan: Float32Array, cover: Float32Array, evenodd: boolean, tex: WebGLTexture) {
    const gl = this.gl;
    const samples = Math.min(SAMPLES, maxSamples(gl));
    const color = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, color);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.R8, w, h);
    const stencil = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, stencil);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.DEPTH24_STENCIL8, w, h);
    const ms = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, ms);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, color);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_STENCIL_ATTACHMENT, gl.RENDERBUFFER, stencil);
    gl.viewport(0, 0, w, h);
    gl.disable(gl.BLEND);
    gl.disable(gl.DEPTH_TEST);
    gl.colorMask(true, true, true, true);
    gl.clearColor(0, 0, 0, 0);
    gl.clearStencil(0);
    gl.stencilMask(0xff);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.STENCIL_BUFFER_BIT);
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    const buffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    const all = new Float32Array(fan.length + cover.length);
    all.set(fan, 0);
    all.set(cover, fan.length);
    gl.bufferData(gl.ARRAY_BUFFER, all, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.useProgram(this.white.program);
    gl.uniform4f(this.white.u.u_box!, box.x, box.y, box.w, box.h);
    gl.enable(gl.STENCIL_TEST);
    gl.colorMask(false, false, false, false);
    gl.stencilFunc(gl.ALWAYS, 0, 0xff);
    if (evenodd) gl.stencilOp(gl.KEEP, gl.KEEP, gl.INVERT);
    else {
      gl.stencilOpSeparate(gl.FRONT, gl.KEEP, gl.KEEP, gl.INCR_WRAP);
      gl.stencilOpSeparate(gl.BACK, gl.KEEP, gl.KEEP, gl.DECR_WRAP);
    }
    if (fan.length) gl.drawArrays(gl.TRIANGLES, 0, fan.length / 2);
    gl.colorMask(true, true, true, true);
    gl.stencilFunc(gl.NOTEQUAL, 0, evenodd ? 0x01 : 0xff);
    gl.stencilOp(gl.ZERO, gl.ZERO, gl.ZERO);
    gl.drawArrays(gl.TRIANGLES, fan.length / 2, 6);
    gl.disable(gl.STENCIL_TEST);
    const out = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, out);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, ms);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, out);
    gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindVertexArray(null);
    gl.deleteVertexArray(vao);
    gl.deleteBuffer(buffer);
    gl.deleteFramebuffer(ms);
    gl.deleteFramebuffer(out);
    gl.deleteRenderbuffer(color);
    gl.deleteRenderbuffer(stencil);
  }

  /** A tile's texture: its SVG image rasterised by the browser at its size on the screen (white, its alpha). */
  private tileOf(url: string, size: [number, number]) {
    const key = `${size[0]}x${size[1]}|${url}`;
    const had = this.tiles.get(key);
    if (had) {
      had.used = true;
      return had;
    }
    const entry: { tex: WebGLTexture | null; used: boolean; failed: boolean } = { tex: null, used: true, failed: false };
    this.tiles.set(key, entry);
    const src = /^url\("(.*)"\)$/.exec(url)?.[1] ?? url;
    const img = new Image();
    img.src = src;
    img
      .decode()
      .then(() => {
        if (this.disposed || this.tiles.get(key) !== entry || this.gl.isContextLost()) return;
        // Soft tiles (the fog's banks) at half the screen's resolution: they are blurred 40 px.
        const blurred = size[0] >= 1000;
        const scale = Math.min(2, this.size.dpr) * (blurred ? 0.5 : 1);
        const w = Math.max(1, Math.round(size[0] * scale));
        const h = Math.max(1, Math.round((blurred ? Math.min(size[1], 1080) : size[1]) * scale));
        const c = document.createElement('canvas');
        c.width = w;
        c.height = h;
        c.getContext('2d')!.drawImage(img, 0, 0, w, h);
        const gl = this.gl;
        const tex = gl.createTexture()!;
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, tex);
        gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, c);
        gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.REPEAT);
        entry.tex = tex;
        this.ready = true;
      })
      .catch(() => {
        entry.failed = true;
      });
    return entry;
  }

  /** The chevrons' glow: their shapes, blurred twice at a resolution that keeps each blur within reach, laid together. */
  private bloomOf(pass: Bloom) {
    const key = bloomKey(pass);
    const had = this.blooms.get(key);
    if (had) {
      had.used = true;
      return had;
    }
    const gl = this.gl;
    const { dpr } = this.size;
    const box = pass.box;
    const polys = flatten(pass.d).map((p) => ({ points: p.points, closed: true }));
    const fan = new Float32Array(fans(polys));
    const cover = new Float32Array([box.x, box.y, box.x + box.w, box.y, box.x + box.w, box.y + box.h, box.x, box.y, box.x + box.w, box.y + box.h, box.x, box.y + box.h]);
    // Each blur at a scale where its σ is at most 12 texels; the result at the near one's scale.
    const blurred = (sigma: number) => {
      const scale = Math.min(dpr, 12 / Math.max(0.5, sigma));
      const w = Math.max(1, Math.round(box.w * scale));
      const h = Math.max(1, Math.round(box.h * scale));
      const shape = this.target(w, h, gl.R8);
      this.drawWhite(w, h, box, fan, cover, false, shape);
      const a = this.target(w, h, gl.R8);
      const b = this.target(w, h, gl.R8);
      const fa = gl.createFramebuffer()!;
      const fb = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fa);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, a, 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, b, 0);
      gl.useProgram(this.blur.program);
      gl.uniform1f(this.blur.u.u_sigma!, sigma * scale);
      gl.viewport(0, 0, w, h);
      gl.disable(gl.BLEND);
      gl.bindVertexArray(this.quad);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, fa);
      gl.bindTexture(gl.TEXTURE_2D, shape);
      gl.uniform2f(this.blur.u.u_step!, 1 / w, 0);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
      gl.bindTexture(gl.TEXTURE_2D, a);
      gl.uniform2f(this.blur.u.u_step!, 0, 1 / h);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.deleteFramebuffer(fa);
      gl.deleteFramebuffer(fb);
      gl.deleteTexture(shape);
      gl.deleteTexture(a);
      return { tex: b, w, h };
    };
    const far = blurred(pass.far);
    const near = blurred(pass.near);
    // Laid together as the SVG group was (the far glow, the near one over it), in the glow's colour.
    const group = this.target(near.w, near.h, gl.RGBA8);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, group, 0);
    gl.viewport(0, 0, near.w, near.h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(this.tex.program);
    gl.uniform4f(this.tex.u.u_box!, box.x, box.y, box.w, box.h);
    gl.uniform4f(this.tex.u.u_rect!, box.x, box.y, box.w, box.h);
    gl.uniform4f(this.tex.u.u_texBox!, box.x, box.y, box.w, box.h);
    gl.uniform1i(this.tex.u.u_pools!, 0);
    gl.uniform1f(this.tex.u.u_opacity!, 1);
    gl.bindVertexArray(this.quad);
    gl.activeTexture(gl.TEXTURE0);
    const [r, g, b] = pass.color;
    // A red mask times a colour: (r, g, b, 1) × alpha per channel, from the mask's red.
    for (const [layer, alpha] of [[far, pass.alpha * 0.55], [near, pass.alpha]] as const) {
      gl.bindTexture(gl.TEXTURE_2D, layer.tex);
      gl.uniform4f(this.tex.u.u_tint!, r * alpha, g * alpha, b * alpha, alpha);
      gl.uniform1i(this.tex.u.u_red!, 1);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    gl.uniform1i(this.tex.u.u_red!, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.deleteFramebuffer(fbo);
    gl.deleteTexture(far.tex);
    gl.deleteTexture(near.tex);
    const entry = { tex: group, box, used: true };
    this.blooms.set(key, entry);
    return entry;
  }

  /** Lays a texture (premultiplied, drawn the GL way up) over `rect`, masked by pools, at an opacity. */
  drawTexture(tex: WebGLTexture, rect: Rect, frame: PassFrame, opts: { pools?: Pool[] | null; opacity?: number; screen?: boolean } = {}) {
    const gl = this.gl;
    gl.useProgram(this.tex.program);
    gl.uniform4f(this.tex.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
    gl.uniform4f(this.tex.u.u_rect!, rect.x, rect.y, rect.w, rect.h);
    gl.uniform4f(this.tex.u.u_texBox!, rect.x, rect.y, rect.w, rect.h);
    gl.uniform4f(this.tex.u.u_tint!, 1, 1, 1, 1);
    gl.uniform1i(this.tex.u.u_red!, 0);
    gl.uniform1f(this.tex.u.u_opacity!, opts.opacity ?? 1);
    this.setPools(this.tex, opts.pools ?? null);
    this.blend(opts.screen);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.bindVertexArray(this.quad);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  private blend(screen?: boolean) {
    const gl = this.gl;
    gl.enable(gl.BLEND);
    // Screen on premultiplied colours: what is there, plus the light times what it leaves (1 − the light).
    if (screen) gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_COLOR, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    else gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  }

  private setPools(p: Program, pools: Pool[] | null) {
    const gl = this.gl;
    const list = (pools ?? []).slice(0, MAX_POOLS);
    gl.uniform1i(p.u.u_pools!, list.length);
    if (list.length) {
      gl.uniform4fv(p.u.u_pool!, list.flatMap((q) => [q.x, q.y, q.rx, q.ry]));
      gl.uniform1fv(p.u.u_peak!, list.map((q) => q.peak));
    }
  }

  /** Draws one pass on the canvas (bound, its viewport set): `frame.box` is the canvas's box in the scene. */
  draw(pass: Pass, frame: PassFrame) {
    const gl = this.gl;
    const box = passBox(pass, this.size.width, this.size.height);
    if (!box) return;
    switch (pass.kind) {
      case 'fill': {
        const opacity = pass.opacity * (pass.flicker ? frame.flicker : 1);
        if (opacity <= 0.0005) return;
        const p = this.fill;
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
        const g = paintGradient(pass.paint, this.size.width, this.size.height);
        if (g) {
          gl.uniform1i(p.u.u_paint!, g.linear ? 1 : 2);
          if (g.linear) gl.uniform4f(p.u.u_lin!, ...g.linear);
          if (g.radial) gl.uniform3f(p.u.u_rad!, ...g.radial);
          gl.activeTexture(gl.TEXTURE0);
          gl.bindTexture(gl.TEXTURE_2D, this.rampOf(pass.paint, g.stops));
        } else {
          gl.uniform1i(p.u.u_paint!, 0);
          const css = 'slot' in pass.paint ? frame.vars[`--${pass.paint.slot}`] : 'color' in pass.paint ? pass.paint.color : undefined;
          const c = rgbaOf(readable(css ?? 'rgba(0, 0, 0, 0)')) ?? [0, 0, 0, 0];
          gl.uniform4f(p.u.u_color!, c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]);
        }
        const tint = pass.tint;
        gl.uniform4f(p.u.u_k!, tint?.k[0] ?? 1, tint?.k[1] ?? 1, tint?.k[2] ?? 1, tint ? 1 : 0);
        gl.uniform3f(p.u.u_o!, tint?.o[0] ?? 0, tint?.o[1] ?? 0, tint?.o[2] ?? 0);
        gl.uniform1f(p.u.u_opacity!, opacity);
        if (pass.clip) {
          // Made when the passes were given (prepare): never in the middle of a frame.
          const clip = this.clips.get(`${pass.evenodd ? 'e' : 'n'}|${pass.clip}`);
          if (!clip?.tex) return;
          gl.uniform1i(p.u.u_clip!, 1);
          gl.uniform4f(p.u.u_clipBox!, clip.box.x, clip.box.y, clip.box.w, clip.box.h);
          gl.activeTexture(gl.TEXTURE1);
          gl.bindTexture(gl.TEXTURE_2D, clip.tex);
        } else gl.uniform1i(p.u.u_clip!, 0);
        if (pass.tile) {
          const tile = this.tileOf(pass.tile.url, pass.tile.size);
          if (!tile.tex) return;
          gl.uniform1i(p.u.u_tile!, 1);
          gl.uniform2f(p.u.u_tileSize!, ...pass.tile.size);
          gl.activeTexture(gl.TEXTURE2);
          gl.bindTexture(gl.TEXTURE_2D, tile.tex);
        } else gl.uniform1i(p.u.u_tile!, 0);
        this.setPools(p, pass.pools ?? null);
        this.blend(pass.blend === 'screen');
        gl.bindVertexArray(this.quad);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        return;
      }
      case 'fall': {
        const { layer, view } = pass;
        const tile = this.tileOf(layer.tile, layer.size);
        if (!tile.tex) return;
        const p = this.fall;
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
        const c = rgbaOf(layer.color) ?? [1, 1, 1, 1];
        gl.uniform4f(p.u.u_color!, c[0] * layer.opacity, c[1] * layer.opacity, c[2] * layer.opacity, layer.opacity);
        gl.uniform2f(p.u.u_size!, ...layer.size);
        gl.uniform2f(p.u.u_shift!, ...(frame.still ? ([0, 0] as [number, number]) : fallShift(layer, frame.t)));
        const angle = slantIn(layer.angle, frame.gust);
        const turn = (angle * Math.PI) / 180;
        const cos = Math.abs(Math.cos(turn));
        const sin = Math.abs(Math.sin(turn));
        const ow = angle ? view.width * cos + view.height * sin : view.width;
        const oh = angle ? view.width * sin + view.height * cos : view.height;
        gl.uniform2f(p.u.u_center!, view.width / 2, view.height / 2);
        gl.uniform2f(p.u.u_rot!, Math.cos(turn), Math.sin(turn));
        gl.uniform2f(p.u.u_outer!, ow, oh);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, tile.tex);
        this.blend(false);
        gl.bindVertexArray(this.quad);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        return;
      }
      case 'ripples': {
        if (!pass.rings.length) return;
        const data = new Float32Array(pass.rings.length * 9);
        pass.rings.forEach((r, i) => data.set([r.x, r.y, r.rx, r.ry, ...r.color, r.delay], i * 9));
        const p = this.ripple;
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform1f(p.u.u_time!, frame.t);
        gl.uniform1i(p.u.u_still!, frame.still ? 1 : 0);
        gl.uniform1f(p.u.u_base!, pass.opacity);
        gl.uniform1f(p.u.u_dpr!, frame.dpr);
        gl.bindBuffer(gl.ARRAY_BUFFER, this.ringBuffer);
        gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
        this.blend(false);
        gl.bindVertexArray(this.ringVao);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, pass.rings.length);
        return;
      }
      case 'bolt': {
        const p = this.bolt;
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
        const segs = pass.segments.slice(0, MAX_SEGMENTS * 4);
        gl.uniform4fv(p.u.u_seg!, segs.length ? segs : [0, 0, 0, 0]);
        gl.uniform1i(p.u.u_count!, segs.length / 4);
        gl.uniform1f(p.u.u_width!, pass.width);
        gl.uniform1f(p.u.u_opacity!, pass.opacity);
        gl.uniform1f(p.u.u_dpr!, frame.dpr);
        this.blend(false);
        gl.bindVertexArray(this.quad);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        return;
      }
      case 'bloom': {
        const bloom = this.blooms.get(bloomKey(pass));
        if (!bloom || pass.opacity <= 0.0005) return;
        // In the glows' canvas, which the page adds to what is under it (screen): the glows add to each other too.
        this.drawTexture(bloom.tex, bloom.box, frame, { opacity: pass.opacity, screen: true });
        return;
      }
      case 'plume': {
        const p = this.lateProgram('plume');
        if (!p) return;
        const n = Math.min(PLUME_POINTS, Math.floor(pass.points.length / 4));
        if (n < 2) return;
        const points = new Float32Array(PLUME_POINTS * 4);
        const bil = new Float32Array(PLUME_POINTS);
        points.set(pass.points.slice(0, n * 4));
        bil.set(billowsAlong(pass.points.slice(0, n * 4)));
        // (Fewer points: the last one again, a segment of none.)
        for (let i = n; i < PLUME_POINTS; i++) {
          points.set(points.subarray((n - 1) * 4, n * 4), i * 4);
          bil[i] = bil[n - 1]!;
        }
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
        gl.uniform4fv(p.u.u_pt!, points);
        gl.uniform1fv(p.u.u_bil!, bil);
        gl.uniform3f(p.u.u_lit!, ...pass.lit);
        gl.uniform3f(p.u.u_body!, ...pass.body);
        gl.uniform3f(p.u.u_shade!, ...pass.shade);
        gl.uniform4f(p.u.u_glow!, ...pass.glow);
        gl.uniform4f(p.u.u_sun!, ...pass.sun);
        gl.uniform1f(p.u.u_opacity!, pass.opacity);
        const t = frame.still ? 0 : frame.t;
        gl.uniform1f(p.u.u_rise!, (t * pass.speed) / Math.max(1, pass.points[2]!) * 0.55);
        gl.uniform1f(p.u.u_t!, t);
        gl.uniform1f(p.u.u_seed!, pass.seed);
        gl.uniform1i(p.u.u_steam!, pass.steam ? 1 : 0);
        this.blend(false);
        gl.bindVertexArray(this.quad);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        return;
      }
      case 'spring': {
        const p = this.lateProgram('spring');
        if (!p) return;
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
        gl.uniform4f(p.u.u_ell!, pass.x, pass.y, pass.rx, pass.ry);
        gl.uniform1f(p.u.u_seed!, pass.seed % 9973);
        gl.uniform3f(p.u.u_deep!, ...pass.deep);
        gl.uniform3f(p.u.u_shallow!, ...pass.shallow);
        pass.bands.slice(0, 3).forEach((b, i) => gl.uniform3f(p.u[`u_b${i}`]!, ...b));
        gl.uniform3f(p.u.u_run!, ...pass.runoff);
        gl.uniform3f(p.u.u_sinter!, ...pass.sinter);
        gl.uniform3f(p.u.u_sky!, ...pass.sky);
        this.blend(false);
        gl.bindVertexArray(this.quad);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        return;
      }
    }
  }

  private freeAll() {
    const gl = this.gl;
    for (const v of this.ramps.values()) gl.deleteTexture(v.tex);
    for (const v of this.clips.values()) if (v.tex) gl.deleteTexture(v.tex);
    for (const v of this.tiles.values()) if (v.tex) gl.deleteTexture(v.tex);
    for (const v of this.blooms.values()) gl.deleteTexture(v.tex);
    this.forget();
  }

  /** What it holds on the graphics card, bytes (estimated). */
  memory(): number {
    let bytes = this.ramps.size * RAMP * 8;
    const { dpr } = this.size;
    for (const v of this.clips.values()) bytes += Math.round(v.box.w * dpr) * Math.round(v.box.h * dpr);
    for (const v of this.blooms.values()) bytes += Math.round(v.box.w * dpr) * Math.round(v.box.h * dpr) * 4;
    return bytes;
  }

  dispose() {
    this.disposed = true;
    if (!this.gl.isContextLost()) this.freeAll();
  }
}
