// The ground and the weather on the graphics card (docs/GL_PLAN.md phase 2): what PlanetScene drew with CSS and SVG
// between and over the land's layers, now passes drawn in the land's own canvas (lib/glLand.ts LandRenderer), in the
// scene's order: the sea, the near ground's fill and its light, the wet sheen, the gate's light on the land (screen, flickering with the event horizon), the fog (veils by distance,
// drifting banks), rain, snow, dust and ash (their tiles, turned for the wind), the lightning's flash and bolt, and over
// the gate the glows of its lights in thick air. The same numbers as the CSS and SVG twins (which stay for the
// browser until phase 4): the fills are the same CSS gradients read once, the tiles the same SVG images, the light
// pools the same falloff (lib/gateLight.ts). And what has no twin (WebGL only): the smoke and steam rising from the
// land (lib/plumes.ts), each after its range; hot springs on the near ground (lib/springs.ts); what hangs among the
// ranges (lib/among.ts): cloud along the mountains, fog in the valleys, showers, the clouds' shadows; rain, snow and
// hail drop by drop (lib/drops.ts: the tiles are the browser's, as they were); the water and the snow on the near ground
// (lib/groundCover.ts, lib/glCover.ts: the browser keeps the old puddles and patches).
//
// A pass is plain data (pure helpers below build it, tested); `PassDrawer` draws it: a clip is drawn once into a mask
// (its windings counted in a stencil, multisampled, as the land's are), a gradient once into a ramp, a tile once into a
// texture (the browser rasterises the SVG, as it did for CSS); a frame is a few quads.
import { fans, flatten } from './glPath.ts';
import { linearGradientOf, rgbaOf, type Rgba } from './glSky.ts';
import { amongSpeed, type AmongForm, type AmongLook } from './among.ts';
import { Glide } from './glide.ts';
import { rushMost } from './rush.ts';
import type { DropsLook } from './drops.ts';
import { MOST_LATER, STEADY, TRAIL, frontPace, gustLater, type Gusts } from './gusts.ts';
import { FS_HAIL, FS_MIST, FS_SNOW, FS_SOIL, FS_WATER, snowHides, snowThreshold } from './glCover.ts';
import { Debris, type DebrisLook } from './debris.ts';
import { FS_DEBRIS, VS_DEBRIS } from './glDebris.ts';
import { FS_SEA, SEA_STRIP, VS_SEA } from './glSea.ts';
import { EYE, WAVES, leanOf, paceOf, runUp, seaBox, seaRough, surge, swashNow, swashTime, wavesAt, whitecaps, type SeaLook } from './sea.ts';
import { holdNext, mistField, ruffled, type GroundPlane, type HailLook, type Hold, type MistField, type SnowLook, type SoilLook, type WaterLook } from './groundCover.ts';
import type { Mirror } from './glSurface.ts';
import type { PuddleField } from './puddles.ts';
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

/** The lightning's bolt: its segments (x0, y0, x1, y1 in turn), its width (px), how bright. */
export type Bolt = { kind: 'bolt'; segments: number[]; width: number; opacity: number };

/** The lit chevrons' glow in thick air (lib/gateLight.ts chevronBloom): their shapes blurred twice, a colour. */
export type Bloom = { kind: 'bloom'; d: string; near: number; far: number; alpha: number; color: Rgba; opacity: number; box: Rect };

/** Smoke or steam rising from the land (lib/plumes.ts): its billows rise along it as time goes. */
export type Plume = { kind: 'plume' } & PlumeLook;

/** A hot spring on the near ground (lib/springs.ts). */
export type Spring = { kind: 'spring' } & SpringLook;

/**
 * What hangs or passes among the ranges (lib/among.ts), drifting with the low wind: a bank of cloud, fog, the overcast's
 * base (it hides what rises into it: the sky shows there), a curtain of rain or snow, a cap on a summit, the clouds'
 * shadows on the layer of land drawn just before it.
 */
export type AmongPass = { kind: 'among' } & AmongLook;

/** Rain, snow or hail, drop by drop (lib/drops.ts), over the view; splashing on the ground in front. */
export type Drops = { kind: 'drops'; view: { width: number; height: number } } & DropsLook;

/** What a violent storm tears loose and throws past (lib/debris.ts). */
export type DebrisPass = { kind: 'debris' } & DebrisLook;

/** The water on the near ground (lib/groundCover.ts): drawn as it moves. */
export type Water = { kind: 'water' } & WaterLook;
/** A beach's sea, from its horizon to as far as its waves run up the sand (lib/sea.ts, lib/glSea.ts): drawn as it moves. */
export type SeaPass = { kind: 'sea' } & SeaLook;
/** The mist it streams off as when a hurricane blows it away, over what stands on the ground: nothing the rest of the time. */
export type Mist = { kind: 'mist'; water: WaterLook };
/** The snow on it: drawn once into a texture, again when the snow or its light changes. */
export type SnowCover = { kind: 'snow' } & SnowLook;
/** The hailstones lying on it: the same. */
export type HailCover = { kind: 'hail' } & HailLook;
/** The patches of moss, lichen, silt or earth on it: the same. */
export type SoilCover = { kind: 'soil' } & SoilLook;

export type Pass = Fill | Fall | Bolt | Bloom | Plume | Spring | AmongPass | Drops | DebrisPass | Water | SeaPass | Mist | SnowCover | HailCover | SoilCover;

/** How often the water is drawn again when only the wind or what it mirrors moves it, ms. */
export const WATER_EVERY = 50;
/** How often the sea is (its waves move less than a px between two): its picture is laid again in the frames between. */
export const SEA_EVERY = 40;

/** Which thing among the ranges it is, from one moment to the next. */
const hungKey = (q: AmongPass) => `${q.form}|${q.seed}|${Math.round(q.perKm * 100)}`;

/** How long (ms) what hangs among the ranges can stay as it was drawn: until it has moved a tenth of a pixel, a fifth of a second at most (it changes too). */
export function amongPace(passes: readonly Pass[]): number {
  const airs = passes.filter((q): q is AmongPass => q.kind === 'among');
  if (airs.length === 0) return Infinity;
  return Math.min(200, 100 / Math.max(0.01, amongSpeed(airs)));
}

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
    case 'bolt':
      return pass.opacity > 0 ? cut(ofPoints(pass.segments, pass.width + 30)) : null;
    case 'bloom':
      return cut(pass.box);
    case 'plume':
      return pass.opacity > 0.003 ? cut(plumeBox(pass.points)) : null;
    case 'spring':
      return cut(springBox(pass));
    case 'among':
      return pass.opacity > 0.003 ? cut(pass.box) : null;
    case 'water':
      return cut(pass.box);
    case 'sea':
      return cut(seaBox(pass));
    case 'mist':
      // (The ground, and as high over its far edge as the mist stands: lib/groundCover.ts mistField.)
      return cut({ x: 0, y: pass.water.plane.top - 120, w: Infinity, h: Infinity });
    case 'soil':
    case 'hail':
    case 'snow':
      return cut({ x: 0, y: pass.plane.top - 60, w: Infinity, h: Infinity });
    case 'debris':
      return cut({ x: 0, y: 0, w: pass.view.width, h: pass.view.height });
    case 'drops': {
      // (What lands: the ground and the spray's top over its far edge alone.)
      const top = pass.layers.length > 0 ? 0 : Math.max(0, pass.ground - 110);
      return cut({ x: 0, y: top, w: pass.view.width, h: pass.view.height - top });
    }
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

// What hangs or passes among the ranges (lib/among.ts), each in kilometres at its own distance, carried by the wind.
const AMONG_FORMS: Record<AmongForm, number> = { bank: 0, fog: 1, ceiling: 2, curtain: 3, cap: 4, shade: 5 };
const FS_AMONG = `#version 300 es
precision highp float;
in vec2 v_pos;
uniform int u_form;
// The middle its kilometres are counted from and its base (px), a kilometre there (px), its own number.
uniform vec4 u_at;
// Its depth (km), its cells (km), how much of its length it fills, how soft its edge (a shower: how much of it is snow).
uniform vec4 u_size;
// How far the wind has carried it (km: right, ahead), how far what falls is blown sideways, the time (s).
uniform vec4 u_drift;
// A cap's middle and half axes (px).
uniform vec4 u_lens;
uniform vec3 u_lit;
uniform vec3 u_body;
uniform vec3 u_shade;
uniform vec4 u_sun;
uniform float u_opacity;
// The land the clouds' shadows fall on, and its box.
uniform sampler2D u_tex;
uniform vec4 u_texBox;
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
// Octaves of it (heaped: each folded, rounded bulges with creases between them).
float fbm(vec2 p, bool heaped) {
  float s = 0.0;
  float a = 0.5;
  for (int i = 0; i < 4 + u_zero; i++) {
    float n = vnoise(p);
    s += a * (heaped ? abs(2.0 * n - 1.0) : n);
    p = p * 2.07 + vec2(13.7, 7.1);
    a *= 0.5;
  }
  return s;
}

void main() {
  vec2 own = vec2(mod(u_at.w, 31.0), mod(u_at.w * 7.0, 37.0)) * 1.7;
  // Kilometres across (in the air it drifts with) and up from its base.
  vec2 k = vec2((v_pos.x - u_at.x) / u_at.z - u_drift.x, (u_at.y - v_pos.y) / u_at.z);
  vec2 flat2 = vec2(k.x, u_drift.y);
  float deep = u_size.x;
  float cell = u_size.y;
  float shows = u_sun.w * smoothstep(-0.06, 0.12, u_sun.y);
  vec3 col = u_body;
  float a = 0.0;
  if (u_form == 0) {
    // A bank of cloud: where there is some along it, and how deep it is there (thin at its ends).
    float part = 0.62 * vnoise(flat2 / (cell * 2.4) + own) + 0.38 * vnoise(flat2 / cell + own + 11.3);
    float cut = mix(0.82, 0.2, u_size.z);
    float here = smoothstep(cut - 0.03, cut + 0.24, part);
    float y = k.y / deep;
    // Its top heaped, its base nearly flat.
    float heap = fbm(vec2(k.x, k.y * 1.3) / cell * 3.2 + own + vec2(0.0, u_drift.w * 0.004), true);
    float top = here * (0.62 + 1.3 * heap) - y;
    float base = y + (heap - 0.28) * 0.3 + 0.06;
    a = smoothstep(0.0, u_size.w + 0.4 * (1.0 - here), top) * smoothstep(0.0, 0.2, base) * smoothstep(0.0, 0.3, here);
    // Lit on its top, in its own shade below.
    col = mix(u_body, u_lit, smoothstep(0.75, 0.1, top) * mix(0.15, 1.0, shows));
    col = mix(col, u_shade, (1.0 - smoothstep(0.05, 0.6, y)) * 0.8 * here);
    // (A sun behind it shines through its thin edges.)
    col = mix(col, u_lit * 1.06, (1.0 - a) * shows * smoothstep(0.0, 0.7, u_sun.z) * 0.6);
  } else if (u_form == 1) {
    // Fog: thicker downwards, its top swelling and sinking along it, in long faint wisps.
    float swell = fbm(flat2 / cell + own, false) - 0.47;
    float wisps = fbm(vec2(k.x / cell * 1.6, k.y / deep * 1.5) + own + 4.0, false) - 0.47;
    a = smoothstep(0.0, 1.0, -k.y / deep + 1.5 * swell + 0.5 * wisps);
    col = mix(u_body, u_lit, 0.7 * (1.0 - a));
  } else if (u_form == 2) {
    // The overcast's base: what rises into it goes, its edge ragged.
    float ragged = 1.7 * (fbm(flat2 / cell + own, false) - 0.47) + 0.8 * (fbm(k / (cell * 0.28) + own + 3.0, false) - 0.47);
    a = smoothstep(0.0, 1.0, k.y / deep + ragged);
  } else if (u_form == 3) {
    // Showers: each a curtain under its cloud, hanging from its base to the ground, blown a little sideways.
    float x = k.x - u_drift.z * (deep - k.y);
    float ragged = vnoise(vec2(x * 1.3, k.y * 0.5) + own) - 0.5;
    float first = floor(x / cell);
    float dens = 0.0;
    for (int i = -1; i <= 1 + u_zero; i++) {
      float id = first + float(i);
      vec3 h = vec3(hash2(vec2(id, 3.0) + own), hash2(vec2(id, 17.0) + own), hash2(vec2(id, 29.0) + own));
      float rains = smoothstep(u_size.z + 0.06, u_size.z - 0.06, h.z);
      float off = abs(x - (id + 0.3 + 0.4 * h.x) * cell) / (cell * (0.16 + 0.28 * h.y));
      dens = max(dens, rains * (0.55 + 0.45 * h.x) * smoothstep(1.0, 0.2, off + 0.5 * ragged));
    }
    // Rain in fine streaks, snow in a soft veil.
    float streaks = 0.6 * vnoise(vec2(x * 7.0, k.y * 0.6) + own) + 0.4 * vnoise(vec2(x * 19.0, k.y * 0.9) + own);
    dens *= mix(0.55 + 0.9 * streaks, 1.0, 0.75 * u_size.w);
    a = dens * smoothstep(deep * 1.12, deep * 0.6, k.y);
    col = mix(u_body, u_lit, 0.5 * (1.0 - dens));
  } else if (u_form == 4) {
    // A cap: a smooth low dome bent over its summit, thin at its ends.
    vec2 q = (v_pos - u_lens.xy) / u_lens.zw;
    float wander = fbm(vec2(q.x * 0.9, u_drift.y * 0.2 + u_drift.w * 0.003) + own, false) - 0.47;
    float dome = 1.0 - q.x * q.x * 0.5 + 0.9 * wander;
    float y = -q.y + 0.75 * q.x * q.x;
    float top = dome - y;
    a = smoothstep(0.0, 0.5, top) * smoothstep(-0.6 * dome - 0.35, -0.6 * dome + 0.35, y) * smoothstep(0.0, 0.6, dome);
    col = mix(u_shade, u_body, smoothstep(-0.7, 0.2, y));
    col = mix(col, u_lit, smoothstep(0.9, 0.15, top) * mix(0.3, 1.0, shows));
  } else {
    // The clouds' shadows on the land behind (up its slope is farther off): the sun's light gone, the sky's left.
    vec2 uv = vec2((v_pos.x - u_texBox.x) / u_texBox.z, 1.0 - (v_pos.y - u_texBox.y) / u_texBox.w);
    float land = uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0 ? 0.0 : textureLod(u_tex, uv, 0.0).a;
    vec2 g = vec2(k.x, k.y * 1.8 - u_drift.y) / cell + own;
    float f = 0.7 * vnoise(g) + 0.3 * vnoise(g * 2.3 + 5.1);
    float cut = mix(0.76, 0.3, u_size.z);
    a = smoothstep(cut - u_size.w * 0.5, cut + u_size.w * 0.5, f) * land * u_opacity;
    if (a < 0.002) discard;
    // (What is left of the land's light, its colour's share: multiplied into it.)
    o = vec4(1.0 - a * vec3(1.06, 1.0, 0.84), 1.0);
    return;
  }
  a = clamp(a, 0.0, 1.0) * u_opacity;
  if (a < 0.002) discard;
  o = vec4(col * a, a);
}`;

// Rain, snow or hail, drop by drop (lib/drops.ts): in columns along their fall, each place down a column holding a drop
// or not by its own number, so more of them fall as more is filled; each column at its own pace. A drop of rain is a
// streak, bright at its head; a flake a soft disc, swaying; a hailstone a disc with a faint trail. In a downpour in
// sheets (a noise sweeping past). In front, their splashes on the ground's plane, and the spray over it.
// As a gust changes its slant it is never turned: it would turn about the view's middle, what falls there standing still
// while the rest swings sideways (the owner's bug, 2026-12-07: a band across the view the wind didn't touch). It falls at
// set slants, the two nearest its own at once, the drops of one going as those of the next come (`slantsOf`).
// Its slant is each place's own: a gust crosses the view as a front (lib/gusts.ts), uneven, the air aloft a little ahead, small eddies
// tumbling in it, each layer a little apart. As it comes the drops lean, race and lengthen, thicker; behind it they are fewer.
const DROP_LAYERS = 4;
/** The set slants, degrees apart. */
const SLANT_STEP = 6;
const DROP_ROWS = 256;
const SPLASH_S = 0.26;
const FS_DROPS = `#version 300 es
precision highp float;
in vec2 v_pos;
${ZERO_GLSL}
// 0 rain, 1 snow, 2 hail.
uniform int u_what;
uniform int u_count;
// Per layer: its columns, its drops' spacing, a drop's length and half width (px); the share of its places filled, its
// opacity, its own number; how far its four sorts of column have fallen (px).
uniform vec4 u_layer[${DROP_LAYERS}];
uniform vec4 u_drop[${DROP_LAYERS}];
uniform vec4 u_fallen[${DROP_LAYERS}];
// The same for how much farther those of each slant have gone (a drop blown aside goes faster), and against the mean wind's.
uniform vec4 u_faster[${DROP_LAYERS}];
uniform float u_usual;
// The mean wind's slant (its tangent), how much later each px takes a gust (s), how much of the gusts shows; the gusts about now.
uniform vec4 u_wind;
uniform float u_gusts[${TRAIL.count}];
// The view's middle.
uniform vec2 u_mid;
uniform vec3 u_color;
// How much it comes in sheets, how far they have swept by; the splashes, the spray.
uniform vec4 u_air;
// The ground's far edge and the horizon (px), the splashes' moment, the time (s).
uniform vec4 u_ground;
uniform float u_dpr;
// How much of a violent storm's streaks (DropsLook.whips).
uniform float u_whips;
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

// The gusts, so many seconds later.
float gustAt(float later) {
  float x = clamp((later + ${TRAIL.before.toFixed(1)}) * ${(1000 / TRAIL.every).toFixed(1)} + u_wind.w, 0.0, ${(TRAIL.count - 1.001).toFixed(3)});
  int i = int(x);
  return mix(u_gusts[i], u_gusts[i + 1], x - float(i));
}

void main() {
  vec2 d = v_pos - u_mid;
  float gust = 1.0;
  float gathered = 1.0;
  if (u_wind.z > 0.001) {
    float ragged = vnoise(vec2(v_pos.y / 150.0, 0.21 * u_air.y)) - 0.5;
    float later = clamp(-d.x * u_wind.y - 0.0006 * d.y + 0.7 * ragged, -${MOST_LATER.toFixed(1)}, ${MOST_LATER.toFixed(1)});
    float eddy = vnoise(vec2(v_pos.x / 290.0 - 1.31 * u_air.y, v_pos.y / 230.0 + 0.17 * u_ground.w)) - 0.5;
    gust = mix(1.0, max(0.1, gustAt(later) * (1.0 + 0.7 * eddy)), u_wind.z);
    // Gathered ahead of a front, thinned out behind it.
    gathered = 1.0 + u_wind.z * clamp(2.4 * (gustAt(later + 0.35) - gustAt(later - 0.35)) * (1.0 + 0.8 * eddy), -0.45, 1.3);
  }
  float sheet = gathered * (u_air.x > 0.01 ? mix(1.0, 0.3 + 1.4 * vnoise(vec2(v_pos.x / 380.0 - u_air.y, v_pos.y / 1400.0 + 0.3 * u_air.y)), u_air.x) : 1.0);
  float a = 0.0;
  for (int k = 0; k < ${2 * DROP_LAYERS} + u_zero; k++) {
    int i = k % ${DROP_LAYERS};
    if (i >= u_count) continue;
    vec4 l = u_layer[i];
    vec4 q = u_drop[i];
    // Its slant here (in set ones), and this one of the two about it: cos and sin, its share, its number.
    float slant = atan(u_wind.x * gust * (1.0 + u_wind.z * q.w)) * ${(180 / Math.PI / SLANT_STEP).toFixed(5)};
    float nth = floor(slant);
    float next = clamp(2.0 * (slant - nth) - 0.5, 0.0, 1.0);
    nth += float(k / ${DROP_LAYERS});
    vec4 turn = vec4(cos(nth * ${((SLANT_STEP * Math.PI) / 180).toFixed(7)}), sin(nth * ${((SLANT_STEP * Math.PI) / 180).toFixed(7)}), k < ${DROP_LAYERS} ? 1.0 - next : next, 173.0 * nth);
    if (turn.z <= 0.0) continue;
    // Across its fall and along it.
    vec2 p = vec2(d.x * turn.x + d.y * turn.y, -d.x * turn.y + d.y * turn.x);
    // (Other drops at each slant: those of two never cross at the view's middle.)
    p.x += turn.w * l.x;
    float c = floor(p.x / l.x);
    float sorted = 4.0 * hash2(vec2(c, q.z));
    vec4 w = u_fallen[i] + abs(nth) * u_faster[i];
    float fallen = sorted < 1.0 ? w.x : sorted < 2.0 ? w.y : sorted < 3.0 ? w.z : w.w;
    float y = p.y - fallen + l.y * floor(64.0 * fract(sorted)) + l.y * hash2(vec2(c, q.z + 3.0));
    float row = floor(y / l.y);
    float fy = y - row * l.y;
    vec2 id = vec2(c, mod(row, ${DROP_ROWS}.0) + 7.31 * q.z);
    // (Each of its drops comes and goes at its own share of this slant.)
    float shown = clamp(8.0 * (1.125 * turn.z - hash2(id) / max(q.x * sheet, 0.0001)), 0.0, 1.0);
    if (shown <= 0.0 || hash2(id) >= q.x * sheet) continue;
    float at = hash2(id + 11.7);
    float big = 0.6 + 0.8 * hash2(id + 23.1);
    float r = l.w * (u_what == 0 ? mix(0.85, 1.15, big - 0.4) : big);
    float x = mix(r + 1.0, l.x - r - 1.0, hash2(id + 5.3));
    float drop;
    if (u_what == 0) {
      // (No longer in a gust: there are more of them, they are not bigger. The owner, 2026-12-07.)
      float len = l.z * big * min(1.15, u_usual * (1.0 + 0.1 * abs(nth)));
      float head = mix(min(len, l.y - 2.0), l.y - 1.0, at);
      drop = clamp((r - abs(p.x - c * l.x - x)) * u_dpr + 0.5, 0.0, 1.0) * min(1.0, 2.0 * r * u_dpr) * smoothstep(head - len, head - 0.15 * len, fy) * smoothstep(head + 0.8, head - 0.8, fy);
    } else {
      // (A flake sways as it drifts; driven by a gale it is a streak, its middle the brightest.)
      float stem = u_what == 1 ? 0.5 * l.z : 0.0;
      x += u_what == 1 && l.z < 1.0 ? sin(u_ground.w * (0.6 + 0.8 * at) + 40.0 * big) * 0.16 * l.x : 0.0;
      vec2 e = vec2(p.x - c * l.x - clamp(x, r + 0.5, l.x - r - 0.5), fy - mix(r + stem + 1.0, l.y - r - stem - 1.0, at));
      drop = smoothstep(r + 0.7, r * (u_what == 1 ? 0.35 : 0.8), length(vec2(e.x, max(0.0, abs(e.y) - stem)))) * (1.0 - 0.7 * min(1.0, abs(e.y) / (stem + r)) * step(1.0, stem));
      if (u_what == 2) drop = max(drop, 0.32 * clamp((0.8 * r * (1.0 + e.y / l.z) - abs(e.x)) * u_dpr + 0.5, 0.0, 1.0) * step(e.y, 0.0) * step(-l.z, e.y));
    }
    a += (1.0 - a) * drop * shown * min(1.0, q.y * mix(1.0, gathered, 0.1));
  }
  // So many drops in a front's sheet that the fine ones run together: the air pales as it crosses, with no edge to it.
  if (u_count > 0 && u_wind.z > 0.001) {
    float passing = clamp(-d.x * u_wind.y - 0.0006 * d.y + 0.5 * (vnoise(vec2(v_pos.y / 520.0, 0.13 * u_air.y)) - 0.5), -${(MOST_LATER - 0.6).toFixed(1)}, ${(MOST_LATER - 0.6).toFixed(1)});
    float front = clamp(0.7 * (gustAt(passing + 0.9) - gustAt(passing - 0.9)), 0.0, 1.0);
    a += (1.0 - a) * 0.13 * u_air.x * u_wind.z * front;
    // A violent storm's squall: all the while it blows the rain is far denser, so many fine drops driven flat that they are a mist of threads, each thinner than any near drop.
    float whip = u_whips * u_air.x * u_wind.z * smoothstep(1.0, 2.1, 0.5 * (gustAt(passing - 0.45) + gustAt(passing + 0.45)));
    if (whip > 0.01) {
      // (All of them one way, the squall's: turned by the gust of each place they would wind about.)
      float lean = u_wind.x * 2.6;
      vec2 w = vec2(d.x + d.y * lean, d.y - d.x * lean) / sqrt(1.0 + lean * lean);
      float race = 6.5 * abs(u_air.y);
      float threads = smoothstep(0.58, 0.95, vnoise(vec2(w.x / 1.3, w.y / 95.0 - race))) + 0.7 * smoothstep(0.6, 0.95, vnoise(vec2(w.x / 1.1 + 57.0, w.y / 62.0 - 1.17 * race)));
      a += (1.0 - a) * whip * (0.04 + 0.23 * threads * (0.8 + 0.4 * vnoise(vec2(w.x / 420.0, w.y / 1100.0 - 0.12 * race))));
    }
  }
  // On the ground's plane (its depth, its cells): each a splash now and then, a little crown opening as it goes.
  if (u_air.z > 0.003 && v_pos.y > u_ground.x) {
    float z = 620.0 / max(60.0, v_pos.y - u_ground.y);
    vec2 g = vec2(d.x * z / 30.0, z * 21.0);
    vec2 cell = floor(g);
    float own = hash2(cell + 3.1);
    float moment = u_ground.z + own;
    float life = fract(moment);
    vec2 id = cell + 0.37 * mod(floor(moment), 97.0);
    if (hash2(id) < 0.14 * u_air.z * sheet) {
      vec2 e = (g - cell - 0.3 - 0.4 * vec2(hash2(id + 9.0), own)) * vec2(30.0 / z, -29.5 / (z * z));
      float r = (1.2 + 4.5 * life) / z;
      float ring = abs(length(e * vec2(1.0, 2.2)) - r);
      float jet = step(abs(e.x), 0.8 / z) * step(-5.0 / z * (1.0 - life), e.y) * step(e.y, 0.0);
      a += (1.0 - a) * (1.0 - life) * max(0.55 * smoothstep(0.9, 0.2, ring), 0.5 * jet);
    }
  }
  // The spray a downpour raises, half a metre deep over the ground: the farther, the more of it one looks through; its
  // top billowing past over the far edge.
  if (u_air.w > 0.01) {
    float billow = 0.65 * vnoise(vec2(v_pos.x / 210.0 - 1.4 * u_air.y, 0.11 * u_ground.w)) + 0.35 * vnoise(vec2(v_pos.x / 75.0 - 2.2 * u_air.y, 9.0 + 0.2 * u_ground.w));
    float deep = 1.0 - exp(-68.0 / max(40.0, v_pos.y - u_ground.y + 20.0));
    // (A squall tears more of it off, and thins it out behind.)
    float lifts = mix(1.0, clamp(gust, 0.5, 1.7), 0.7 * u_wind.z);
    float tatters = mix(1.0, 0.75 + 0.5 * vnoise(vec2(v_pos.x / 420.0 - 4.0 * u_air.y, v_pos.y / 26.0 + 3.0 * billow)), clamp(lifts - 1.0, 0.0, 1.0));
    a += (1.0 - a) * min(0.85, u_air.w * lifts) * deep * (0.7 + 0.5 * billow) * tatters * smoothstep(-16.0 - 85.0 * billow * min(1.1, lifts), 14.0, v_pos.y - u_ground.x);
  }
  if (a < 0.003) discard;
  o = vec4(u_color * a, a);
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

/**
 * What a frame needs to draw the passes: the canvas's box (px in the scene), the time, the scene's colours. `gust`: the
 * wind's gusts now (shared weather.ts `gustFactor`, 1 the mean wind), ruffling the water; `gusts`, those about now, crossing what falls.
 * `land`: the layer of land drawn last (the clouds' shadows fall on it); `hides`: what hangs among the ranges drawn as
 * what it hides (over the lights behind it: the bloom's). `mirror`: what the water mirrors (lib/glCompositor.ts).
 */
export type PassFrame = { box: Rect; dpr: number; t: number; vars: Record<string, string>; flicker: number; still: boolean; gust?: number; /** The gusts a few seconds round the moment (lib/gusts.ts): they cross what falls. */ gusts?: Gusts; land?: { tex: WebGLTexture; box: Rect } | null; hides?: boolean; mirror?: Mirror | null; /** The server's time, ms: the sea's waves. */ clock?: number; /** Where the frame is drawn. */ target?: { fbo: WebGLFramebuffer | null; width: number; height: number } };

/** The two set slants about `angle` (degrees), and the share of the drops at each: one alone near it, both half way between them. (As the shader works them out at each place, FS_DROPS: here for the tests.) */
export function slantsOf(angle: number): { nth: number; angle: number; share: number }[] {
  const nth = Math.floor(angle / SLANT_STEP);
  const share = Math.min(1, Math.max(0, 2 * (angle / SLANT_STEP - nth) - 0.5));
  return [{ nth, angle: nth * SLANT_STEP, share: 1 - share }, { nth: nth + 1, angle: (nth + 1) * SLANT_STEP, share }];
}

/** A relief's texels: for the water (9 where it never lies), and for the snow (those places as their nearest neighbours: along their row, else their column). */
export function reliefTexels(field: Pick<PuddleField, 'cols' | 'rows' | 'height'>): Float32Array {
  const { cols, rows, height } = field;
  const out = new Float32Array(cols * rows * 2);
  const whole = Float32Array.from(height);
  const fill = (count: number, length: number, at: (line: number, i: number) => number) => {
    for (let line = 0; line < count; line++)
      for (const [from, step] of [[0, 1], [length - 1, -1]] as const) {
        let last = Infinity;
        for (let i = from; i >= 0 && i < length; i += step) {
          const k = at(line, i);
          if (Number.isFinite(whole[k]!)) last = whole[k]!;
          else if (Number.isFinite(last)) whole[k] = last;
        }
      }
  };
  fill(rows, cols, (j, i) => j * cols + i);
  fill(cols, rows, (i, j) => j * cols + i);
  for (let k = 0; k < cols * rows; k++) {
    out[2 * k] = Math.min(9, height[k]!);
    out[2 * k + 1] = Number.isFinite(whole[k]!) ? whole[k]! : 0;
  }
  return out;
}

/** The pass drawer's programs (lib/glProgram.ts: compiled aside, shared by every drawer of the context). */
type PassPrograms = 'fill' | 'fall' | 'bolt' | 'tex' | 'white' | 'blur';
/** Those asked for when a planet first shows some (most have neither plumes nor hot springs; a clear dry sky nothing among its ranges). */
type LatePrograms = 'plume' | 'spring' | 'among' | 'drops' | 'debris' | 'water' | 'sea' | 'mist' | 'snow' | 'hail' | 'soil';
const LATE: Record<LatePrograms, string> = { plume: FS_PLUME, spring: FS_SPRING, among: FS_AMONG, drops: FS_DROPS, debris: FS_DEBRIS, water: FS_WATER, sea: FS_SEA, mist: FS_MIST, snow: FS_SNOW, hail: FS_HAIL, soil: FS_SOIL };
/** The units of the water's and the snow's textures: the ground's clip, its relief, what the water mirrors. */
const COVER_UNITS = { u_clipTex: 1, u_field: 2, u_mirror: 0, u_from: 0, u_coast: 1, u_isles: 2 } as const;

/** Draws passes in a WebGL2 context it shares (the land's): its programs, and what it made once for them. */
export class PassDrawer {
  private gl: WebGL2RenderingContext;
  private refs!: Record<PassPrograms, ProgramRef>;
  private compiledAll = false;
  private late: Partial<Record<LatePrograms, ProgramRef>> = {};
  /** A plume, a spring or a cloud left out while its program compiles: drawn once it is ready (`lateReady`). */
  private awaiting = false;
  /** How far the low wind has carried what hangs among the ranges (km: right, ahead), and when that was (s). */
  private carried = { x: 0, z: 0, t: -1 };
  private rushed = 0;
  /** Each of those things as it has followed the weather so far (carry), and what was picked by hand when it last jumped. */
  private hung = new Map<string, Glide<AmongPass>>();
  private picked = 0;
  /** How far the near ground's ripples have gone with the wind (right, away), how far its mist has, and when that was (s). */
  private waved = { x: 0, z: 0, run: 0, t: -1 };
  /** Its water's hold on it (lib/groundCover.ts), that world's; where the mist it streams off as is. */
  private hold: (Hold & { seed: number }) | null = null;
  private mists: { field: PuddleField; key: string; made: MistField; tex: WebGLTexture } | null = null;
  /** The sea: its edge's texture; how far the wind has carried its ripples (m), how far up the sand it has wetted (px), when that was (s), its planet. */
  private coast: { of: readonly number[]; tex: WebGLTexture } | null = null;
  private tide = { gone: 0, wet: 0, t: -1, planet: NaN };
  /** Its picture, what it is of and when it was drawn (s); its strips have no buffers. */
  private seaPicture: { tex: WebGLTexture; fbo: WebGLFramebuffer; w: number; h: number; of: SeaPass; at: number } | null = null;
  private bare: WebGLVertexArrayObject | null = null;
  /** The land on its horizon, as drawn in this frame. */
  private isles: { tex: WebGLTexture; w: number; h: number } | null = null;
  /** How far each layer of drops has fallen (px) and their sheets have swept by (by `what`); when that was (s). */
  private fell = new Map<string, { by: number; t: number }>();
  private readonly debris = new Debris();
  private broken = false;
  private fill!: Program;
  private fall!: Program;
  private bolt!: Program;
  private tex!: Program;
  private white!: Program;
  private blur!: Program;
  private quad!: WebGLVertexArrayObject;
  private ramps = new Map<string, { tex: WebGLTexture; used: boolean }>();
  private clips = new Map<string, { tex: WebGLTexture | null; box: Rect; used: boolean }>();
  private tiles = new Map<string, { tex: WebGLTexture | null; used: boolean; failed: boolean }>();
  private blooms = new Map<string, { tex: WebGLTexture; box: Rect; used: boolean }>();
  /** The ground's reliefs the water and the snow are on; the snow's pictures, by what they cover. */
  private fields = new Map<PuddleField, { tex: WebGLTexture; used: boolean }>();
  private covers = new Map<string, { tex: WebGLTexture; fbo: WebGLFramebuffer; box: Rect; key: string; used: boolean }>();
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

  /** A late program, asked for when one of its kind is first drawn; null until it is ready. */
  private lateProgram(name: LatePrograms): Program | null {
    const ref = (this.late[name] ??= requestProgram(this.gl, name === 'sea' ? VS_SEA : name === 'debris' ? VS_DEBRIS : VS_QUAD, LATE[name], (made) => {
      if (name === 'water' || name === 'sea' || name === 'mist' || name === 'snow' || name === 'hail' || name === 'soil') for (const [u, unit] of Object.entries(COVER_UNITS)) if (made.u[u]) this.gl.uniform1i(made.u[u], unit);
    }));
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
    this.fields.clear();
    this.covers.clear();
    this.mists = null;
    this.coast = null;
    this.seaPicture = null;
    this.bare = null;
    this.isles = null;
  }

  /** Makes what the passes need (masks, ramps, tiles, glows) and frees what they no longer do. */
  prepare(passes: Pass[], width: number, height: number, dpr: number) {
    if (this.size.width !== width || this.size.height !== height || this.size.dpr !== dpr) {
      this.freeAll();
      this.size = { width, height, dpr };
    }
    for (const m of [this.ramps, this.clips, this.tiles, this.blooms, this.fields, this.covers]) for (const v of m.values()) v.used = false;
    for (const pass of passes) {
      if (pass.kind === 'fill') {
        if (pass.clip) this.clipOf(pass.clip, !!pass.evenodd);
        const g = paintGradient(pass.paint, width, height);
        if (g) this.rampOf(pass.paint, g.stops);
        if (pass.tile) this.tileOf(pass.tile.url, pass.tile.size);
      } else if (pass.kind === 'fall') this.tileOf(pass.layer.tile, pass.layer.size);
      else if (pass.kind === 'bloom') this.bloomOf(pass);
      else if (pass.kind === 'water' || pass.kind === 'snow' || pass.kind === 'hail' || pass.kind === 'soil') {
        this.clipOf(pass.clip, false);
        if (pass.kind !== 'soil' && pass.field) this.fieldOf(pass.field);
        const had = this.covers.get(`${pass.kind}|${pass.clip}`);
        if (had) had.used = true;
      }
    }
    const gl = this.gl;
    for (const [k, v] of this.ramps) if (!v.used) (gl.deleteTexture(v.tex), this.ramps.delete(k));
    for (const [k, v] of this.clips) if (!v.used) (v.tex && gl.deleteTexture(v.tex), this.clips.delete(k));
    for (const [k, v] of this.tiles) if (!v.used) (v.tex && gl.deleteTexture(v.tex), this.tiles.delete(k));
    for (const [k, v] of this.blooms) if (!v.used) (gl.deleteTexture(v.tex), this.blooms.delete(k));
    for (const [k, v] of this.fields) if (!v.used) (gl.deleteTexture(v.tex), this.fields.delete(k));
    for (const [k, v] of this.covers) if (!v.used) (gl.deleteTexture(v.tex), gl.deleteFramebuffer(v.fbo), this.covers.delete(k));
  }

  /** Whether the passes move by themselves (what falls, rain on the water, rising smoke): drawn again every frame. */
  moving(passes: Pass[], still: boolean): boolean {
    return !still && passes.some((p) => (p.kind === 'fall' && p.layer.opacity > 0) || p.kind === 'drops' || p.kind === 'debris' || (p.kind === 'water' && this.waterMoves(p)) || (p.kind === 'plume' && p.opacity > 0.003));
  }

  /** Whether the water moves at every frame: rained on, in a strong wind, being blown away or filling again; not once it is gone. */
  private waterMoves(p: Water): boolean {
    const h = this.hold;
    if (!h) return p.rings > 0 || p.wind > 10;
    const left = h.left > 0 || p.keeps;
    return h.trail > 0 || (left && (p.rings > 0 || p.wind > 10)) || (h.gone ? h.left > 0 : h.left < 1 || p.tears);
  }

  /**
   * Carries what hangs among the ranges with the wind since the last frame drawn (its wind changes from moment to
   * moment: the way it has come is summed, not the time times the wind), and has each thing there follow the weather
   * gently (lib/glide.ts), or go straight to what was picked by hand (`picked` gone up). `rushed`: the time moved by hand
   * the clouds have gone through (lib/rush.ts): these go along, no faster than the eye follows either.
   */
  carry(passes: readonly Pass[], t: number, still: boolean, picked = 0, rushed = 0) {
    const air = passes.find((q): q is AmongPass => q.kind === 'among');
    const c = this.carried;
    const dt = c.t < 0 || still ? 0 : Math.min(5, Math.max(0, t - c.t));
    const most = air ? dt * rushMost(amongSpeed(passes.filter((q): q is AmongPass => q.kind === 'among'))) : 0;
    const run = Math.min(most, Math.max(-most, rushed - this.rushed));
    this.rushed = rushed;
    if (air) {
      c.x += air.wind[0] * (dt + run);
      c.z += air.wind[1] * (dt + run);
    }
    if (picked !== this.picked) this.hung.clear();
    this.picked = picked;
    const gone = new Set(this.hung.keys());
    for (const q of passes) {
      if (q.kind !== 'among') continue;
      const key = hungKey(q);
      const had = this.hung.get(key);
      if (had) had.step(q, c.t < 0 ? 0 : t - c.t);
      else this.hung.set(key, new Glide(q));
      gone.delete(key);
    }
    for (const key of gone) this.hung.delete(key);
    c.t = t;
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

  /** Lays a texture (premultiplied, drawn the GL way up) over `rect`, masked by pools, at an opacity; `add`: added to what is there (two pictures' shares, fading one into the other). */
  drawTexture(tex: WebGLTexture, rect: Rect, frame: PassFrame, opts: { pools?: Pool[] | null; opacity?: number; screen?: boolean; add?: boolean } = {}) {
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
    if (opts.add) gl.blendFunc(gl.ONE, gl.ONE);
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

  /**
   * The ground's relief as a texture (lib/puddles.ts: its grid's heights): for the water, far over any where it never
   * lies; for the snow, which lies anywhere, those places as high as the nearest beside them.
   */
  private fieldOf(field: PuddleField) {
    const had = this.fields.get(field);
    if (had) {
      had.used = true;
      return had.tex;
    }
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG16F, field.cols, field.rows, 0, gl.RG, gl.FLOAT, reliefTexels(field));
    this.fields.set(field, { tex, used: true });
    return tex;
  }

  /** What the soil's, the water's and the snow's programs need of the ground: its clip, its relief, its perspective. False: no clip. */
  private setGround(p: Program, pass: { clip: string; field?: PuddleField | null; plane: GroundPlane }, seed: number): boolean {
    const gl = this.gl;
    const clip = this.clips.get(`n|${pass.clip}`);
    if (!clip?.tex) return false;
    gl.uniform4f(p.u.u_clipBox!, clip.box.x, clip.box.y, clip.box.w, clip.box.h);
    const f = pass.field ?? null;
    const relief = f ? this.fieldOf(f) : null;
    // (No relief: none of its points.)
    if (p.u.u_grid) gl.uniform4f(p.u.u_grid, f?.x0 ?? 0, f?.y0 ?? 0, f?.dx ?? 1, f?.dy ?? 1);
    if (p.u.u_cells) gl.uniform2f(p.u.u_cells, f?.cols ?? 0, f?.rows ?? 0);
    gl.uniform4f(p.u.u_plane!, pass.plane.top, pass.plane.depth, pass.plane.middle, seed);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, clip.tex);
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D, relief);
    gl.activeTexture(gl.TEXTURE0);
    return true;
  }

  /** The soil's or the snow's picture over `box`, drawn when it or its light has changed; null until its program is ready. */
  private coverOf(pass: SnowCover | HailCover | SoilCover, box: Rect): WebGLTexture | null {
    const of = `${pass.kind}|${pass.clip}`;
    const key = JSON.stringify(pass.kind === 'snow' ? [pass.amount, pass.lit, pass.shade, pass.sun, pass.relief, pass.glint, pass.seed, pass.plane, box, pass.field?.cols ?? 0] : pass.kind === 'hail' ? [pass.amount, pass.size, pass.lit, pass.shade, pass.seed, pass.plane, box, pass.field?.cols ?? 0] : [pass.layers, pass.seed, pass.plane, box]);
    const had = this.covers.get(of);
    if (had && had.key === key) return had.tex;
    const p = this.lateProgram(pass.kind);
    if (!p) return had?.tex ?? null;
    const gl = this.gl;
    const { dpr } = this.size;
    const w = Math.max(1, Math.round(box.w * dpr));
    const h = Math.max(1, Math.round(box.h * dpr));
    let entry = had && had.box.w === box.w && had.box.h === box.h ? had : null;
    const target = gl.getParameter(gl.DRAW_FRAMEBUFFER_BINDING) as WebGLFramebuffer | null;
    const viewport = gl.getParameter(gl.VIEWPORT) as Int32Array;
    if (!entry) {
      if (had) (gl.deleteTexture(had.tex), gl.deleteFramebuffer(had.fbo));
      const tex = this.target(w, h, gl.RGBA8);
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
      entry = { tex, fbo, box, key: '', used: true };
      this.covers.set(of, entry);
    }
    entry.box = box;
    entry.key = key;
    gl.bindFramebuffer(gl.FRAMEBUFFER, entry.fbo);
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(p.program);
    gl.uniform4f(p.u.u_box!, box.x, box.y, box.w, box.h);
    gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
    if (this.setGround(p, pass, pass.seed)) {
      if (pass.kind === 'snow') {
        gl.uniform4f(p.u.u_amount!, snowThreshold(pass.amount), pass.relief, pass.glint, snowHides(pass.amount));
        gl.uniform2f(p.u.u_sun!, ...pass.sun);
        gl.uniform3f(p.u.u_lit!, ...pass.lit);
        gl.uniform3f(p.u.u_shade!, ...pass.shade);
      } else if (pass.kind === 'hail') {
        gl.uniform3f(p.u.u_hail!, pass.amount, pass.size, dpr);
        gl.uniform3f(p.u.u_lit!, ...pass.lit);
        gl.uniform3f(p.u.u_shade!, ...pass.shade);
      } else {
        gl.uniform1i(p.u.u_count!, pass.layers.length);
        gl.uniform4fv(p.u.u_soil!, pass.layers.flatMap((l) => [...l.color, l.opacity]));
        gl.uniform2fv(p.u.u_cutAt!, pass.layers.flatMap((l) => [l.size, l.cut]));
      }
      gl.disable(gl.BLEND);
      gl.bindVertexArray(this.quad);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, target);
    gl.viewport(viewport[0]!, viewport[1]!, viewport[2]!, viewport[3]!);
    return entry.tex;
  }

  /** Draws one pass on the canvas (bound, its viewport set): `frame.box` is the canvas's box in the scene. */
  draw(given: Pass, frame: PassFrame) {
    const gl = this.gl;
    // (What hangs among the ranges, as far as it has followed the weather.)
    const pass = given.kind === 'among' ? (this.hung.get(hungKey(given))?.now ?? given) : given;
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
        // (Never turned by the gusts: it would swing about the view's middle, see FS_DROPS.)
        const angle = layer.angle;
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
      case 'soil':
      case 'hail':
      case 'snow': {
        const tex = this.coverOf(pass, box);
        if (tex) this.drawTexture(tex, box, frame);
        return;
      }
      case 'water': {
        const p = this.lateProgram('water');
        if (!p) return;
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
        if (!this.setGround(p, pass, 0)) return;
        const m = frame.mirror?.tex ? frame.mirror : null;
        gl.bindTexture(gl.TEXTURE_2D, m?.tex ?? null);
        gl.uniform4f(p.u.u_mirrorOf!, m?.width ?? 1, m?.height ?? 1, m?.scale ?? 0, frame.dpr);
        const t = frame.still ? 0 : frame.t;
        // Ruffled by the wind now, its gusts too; its ripples gone that way, faster in a stronger one.
        const wind = pass.wind * (frame.gust ?? 1);
        const w = this.waved;
        const dt = frame.still || w.t < 0 ? 0 : Math.min(0.5, Math.max(0, frame.t - w.t));
        const gone = dt * (0.5 + 0.17 * wind);
        const ahead = Math.sqrt(Math.max(0, 1 - pass.across ** 2));
        w.x = (w.x + gone * pass.across) % 4096;
        w.z = (w.z + gone * ahead) % 4096;
        w.run += dt * (260 + 13 * wind);
        w.t = frame.t;
        // A hurricane's gusts blow it away (lib/groundCover.ts holdNext); held still, it is as the wind leaves it.
        const had = this.hold?.seed === pass.seed ? this.hold : null;
        const hold = frame.still ? holdNext(null, { ...pass, blown: pass.blown || pass.tears }, 1, wind, 0) : holdNext(had, pass, frame.gust ?? 1, wind, dt);
        this.hold = { ...hold, seed: pass.seed };
        if (hold.trail <= 0) w.run = 0;
        const left = hold.left;
        if (left <= 0 && !pass.keeps) return;
        gl.uniform4f(p.u.u_water!, pass.level - (1 - left) * pass.takes, pass.line, pass.rings, ruffled(wind) * (1 - pass.ice));
        gl.uniform1f(p.u.u_shore!, pass.keeps ? 1 : Math.min(1, 1.6 * left));
        gl.uniform4f(p.u.u_time!, (t / 0.9) % 4096, w.x, w.z, pass.ice);
        gl.uniform3f(p.u.u_bed!, ...pass.bed);
        gl.uniform3f(p.u.u_sky!, ...pass.sky);
        gl.uniform3f(p.u.u_frost!, ...pass.frost);
        this.blend(false);
        gl.bindVertexArray(this.quad);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        return;
      }
      case 'sea': {
        const p = this.lateProgram('sea');
        if (!p) return;
        // Its picture, as it was drawn a moment ago.
        const w = Math.max(1, Math.round(box.w * frame.dpr));
        const h = Math.max(1, Math.round(box.h * frame.dpr));
        let pic = this.seaPicture;
        if (pic && (pic.w !== w || pic.h !== h)) (gl.deleteTexture(pic.tex), gl.deleteFramebuffer(pic.fbo), (pic = null));
        if (pic && pic.of === pass && frame.t >= pic.at && (frame.t - pic.at) * 1000 < SEA_EVERY - 4) return this.drawTexture(pic.tex, box, frame);
        if (!pic) {
          const tex = this.target(w, h, gl.RGBA8);
          const fbo = gl.createFramebuffer()!;
          gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
          gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
          pic = { tex, fbo, w, h, of: pass, at: frame.t };
        }
        this.seaPicture = Object.assign(pic, { of: pass, at: frame.t });
        const isles = this.islesOf(pass, frame);
        gl.bindFramebuffer(gl.FRAMEBUFFER, pic.fbo);
        gl.viewport(0, 0, w, h);
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        const { sea, k } = pass;
        const gust = frame.gust ?? 1;
        const wind = pass.wind * gust;
        const waves = wavesAt(sea, frame.clock ?? 0, pass.height);
        const up = surge(pass.height);
        // The ripples carried by the wind; the sand wetted as far as the water comes, drying over a minute.
        const d = this.tide;
        const first = d.planet !== sea.planet || d.t < 0;
        const dt = frame.still || first ? 0 : Math.min(0.5, Math.max(0, frame.t - d.t));
        d.gone = (d.gone + dt * pass.across * (0.4 + 0.22 * wind)) % 65536;
        d.wet = Math.max(up + swashNow(sea, waves), first ? up + 0.8 * runUp(pass.height) : d.wet - 0.2 * dt);
        d.t = frame.t;
        d.planet = sea.planet;
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, box.x, box.y, box.w, box.h);
        gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
        const strips = Math.ceil(box.w / SEA_STRIP);
        gl.uniform1f(p.u.u_strips!, strips);
        gl.activeTexture(gl.TEXTURE2);
        gl.bindTexture(gl.TEXTURE_2D, isles);
        gl.uniform1f(p.u.u_land!, isles ? pass.land : 0);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, this.coastOf(pass.coast));
        gl.activeTexture(gl.TEXTURE0);
        const m = frame.mirror?.tex ? frame.mirror : null;
        gl.bindTexture(gl.TEXTURE_2D, m?.tex ?? null);
        gl.uniform4f(p.u.u_mirrorOf!, m?.width ?? 1, m?.height ?? 1, m?.scale ?? 0, frame.dpr);
        gl.uniform4f(p.u.u_view!, pass.middle, pass.horizon, pass.focal, k);
        gl.uniform4f(p.u.u_sea!, pass.width, sea.slope, paceOf(sea), EYE);
        const table = new Float32Array(WAVES * 4);
        waves.forEach((w, i) => table.set(w, i * 4));
        gl.uniform4fv(p.u.u_wave!, table);
        gl.uniform1i(p.u.u_count!, waves.length);
        const open = 1 - pass.ice;
        gl.uniform4f(p.u.u_state!, seaRough(pass.wind) * open, whitecaps(pass.wind) * open, swashTime(sea), frame.still ? 0 : frame.t % 4096);
        gl.uniform4f(p.u.u_air!, d.gone, Math.max(0, seaRough(wind) - seaRough(pass.wind)) * open, up * k, d.wet * k);
        for (const [name, c] of [['u_deep', pass.deep], ['u_shallow', pass.shallow], ['u_sky', pass.sky], ['u_foam', pass.foam], ['u_shade', pass.shade], ['u_sand', pass.sand], ['u_fog', pass.fog]] as const) gl.uniform3f(p.u[name]!, ...c);
        gl.uniform4f(p.u.u_far!, pass.haze, pass.veil, pass.flash, pass.ice);
        gl.uniform1i(p.u.u_lamps!, pass.lamps.length);
        if (pass.lamps.length > 0) {
          gl.uniform4fv(p.u.u_lamp!, pass.lamps.flatMap((l) => [l.x, (l.altitude * Math.PI) / 180, l.strength, l.radius]));
          gl.uniform3fv(p.u.u_lampColor!, pass.lamps.flatMap((l) => l.color));
        }
        gl.uniform3f(p.u.u_lean!, leanOf(pass.wind), sea.slant, pass.day);
        gl.uniform1f(p.u.u_rain!, pass.pocked * open);
        gl.disable(gl.BLEND);
        gl.bindVertexArray((this.bare ??= gl.createVertexArray()!));
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 2 * (strips + 1));
        const { fbo, width, height } = frame.target ?? { fbo: null, width: gl.drawingBufferWidth, height: gl.drawingBufferHeight };
        gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
        gl.viewport(0, 0, width, height);
        return this.drawTexture(pic.tex, box, frame);
      }
      case 'mist': {
        const h = this.hold;
        const { field, plane, level, across, seed, mist } = pass.water;
        if (!h || h.seed !== seed || h.trail <= 0) return;
        const p = this.lateProgram('mist');
        if (!p) return;
        const tex = this.mistOf(field, plane, level, across);
        const { made } = this.mists!;
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
        gl.uniform4f(p.u.u_plane!, plane.top, plane.depth, plane.middle, 0);
        gl.uniform4f(p.u.u_over!, made.x, made.y, made.w, made.h);
        gl.uniform4f(p.u.u_blow!, h.mist, h.trail, this.waved.run, across < 0 ? -1 : 1);
        gl.uniform3f(p.u.u_color!, ...mist);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, tex);
        this.blend(false);
        gl.bindVertexArray(this.quad);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        return;
      }
      case 'drops': {
        const p = this.lateProgram('drops');
        if (!p) return;
        // How far it has come, summed frame by frame (its pace changes with the rain and the wind).
        const come = (key: string, speed: number, whole: number, start: number) => {
          const last = this.fell.get(key) ?? { by: start % whole, t: frame.t };
          const dt = frame.still ? 0 : Math.min(0.5, Math.max(0, frame.t - last.t));
          const by = (last.by + speed * dt) % whole;
          this.fell.set(key, { by, t: frame.t });
          return by;
        };
        const layers = pass.layers.slice(0, DROP_LAYERS);
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
        gl.uniform1i(p.u.u_what!, pass.what === 'rain' ? 0 : pass.what === 'snow' ? 1 : 2);
        gl.uniform1i(p.u.u_count!, layers.length);
        const own = (l: (typeof layers)[number]) => (l.period % 89) + (pass.what === 'rain' ? 1 : pass.what === 'snow' ? 101 : 211);
        if (layers.length > 0) gl.uniform4fv(p.u.u_layer!, layers.flatMap((l) => [l.column, l.period, l.length, l.half]));
        const t = frame.still ? 0 : frame.t;
        // (Each layer a little apart from the others, now this way, now that.)
        if (layers.length > 0) gl.uniform4fv(p.u.u_drop!, layers.flatMap((l, k) => [l.density, l.opacity, own(l), frame.still ? 0 : 0.1 * Math.sin(0.9 * t + 2.1 * k + own(l)) + 0.07 * Math.sin(2.3 * t + 4 * k)]));
        // A drop blown aside goes faster along its way, a tenth more for each set slant: as much as in the mean wind at its own.
        const usual = 1 / (1 + 0.1 * Math.abs(pass.angle / SLANT_STEP));
        gl.uniform1f(p.u.u_usual!, usual);
        const paces = (what: string, share: number) => layers.flatMap((l) => [0.84, 0.95, 1.06, 1.17].map((pace) => come(`${pass.what}|${l.period}|${pace}${what}`, l.speed * pace * share, l.period * DROP_ROWS, l.period * 77 * pace)));
        if (layers.length > 0) gl.uniform4fv(p.u.u_fallen!, paces('', usual));
        if (layers.length > 0) gl.uniform4fv(p.u.u_faster!, paces('|faster', 0.1 * usual));
        const gusts = frame.still ? STEADY : (frame.gusts ?? STEADY);
        gl.uniform4f(p.u.u_wind!, Math.tan((pass.angle * Math.PI) / 180), frontPace(pass.sweep, pass.near), frame.still ? 0 : pass.gusty, gusts.lag);
        gl.uniform1fv(p.u.u_gusts!, gusts.at);
        gl.uniform1f(p.u.u_whips!, pass.what === 'rain' ? pass.whips : 0);
        gl.uniform2f(p.u.u_mid!, pass.view.width / 2, pass.view.height / 2);
        gl.uniform3f(p.u.u_color!, pass.color.r / 255, pass.color.g / 255, pass.color.b / 255);
        gl.uniform4f(p.u.u_air!, pass.sheets, come(`${pass.what}|sheets`, pass.sweep / 380, 4096, 0), pass.splash, pass.spray);
        gl.uniform4f(p.u.u_ground!, pass.ground, pass.horizon, (t / SPLASH_S) % 1024, t % 2048);
        gl.uniform1f(p.u.u_dpr!, frame.dpr);
        this.blend(false);
        gl.bindVertexArray(this.quad);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        return;
      }
      case 'debris': {
        if (frame.still) return;
        const n = this.debris.at(pass, frame.t, frame.gusts ? gustLater(frame.gusts, 0.3) : (frame.gust ?? 1));
        const p = this.lateProgram('debris');
        if (!p || n === 0) return;
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform4fv(p.u.u_bits!, this.debris.numbers);
        for (const [u, c] of [[p.u.u_plant, pass.plant], [p.u.u_dry, pass.dry], [p.u.u_stone, pass.stone]] as const) gl.uniform3f(u!, c.r / 255, c.g / 255, c.b / 255);
        this.blend(false);
        gl.bindVertexArray(this.quad);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, n);
        return;
      }
      case 'among': {
        const shade = pass.form === 'shade';
        // (A shadow hides nothing, and needs the land it falls on.)
        if (shade && (!frame.land || frame.hides)) return;
        const p = this.lateProgram('among');
        if (!p) return;
        gl.useProgram(p.program);
        gl.uniform4f(p.u.u_box!, frame.box.x, frame.box.y, frame.box.w, frame.box.h);
        gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
        gl.uniform1i(p.u.u_form!, AMONG_FORMS[pass.form]);
        gl.uniform4f(p.u.u_at!, pass.mid, pass.base, pass.perKm, pass.seed);
        gl.uniform4f(p.u.u_size!, pass.thick, pass.cell, pass.cover, pass.soft);
        gl.uniform4f(p.u.u_drift!, this.carried.x, this.carried.z, pass.slant, frame.still ? 0 : frame.t);
        gl.uniform4f(p.u.u_lens!, ...pass.lens);
        gl.uniform3f(p.u.u_lit!, ...pass.lit);
        gl.uniform3f(p.u.u_body!, ...pass.body);
        gl.uniform3f(p.u.u_shade!, ...pass.shade);
        gl.uniform4f(p.u.u_sun!, ...pass.sun);
        gl.uniform1f(p.u.u_opacity!, pass.opacity);
        gl.activeTexture(gl.TEXTURE0);
        if (shade) {
          gl.bindTexture(gl.TEXTURE_2D, frame.land!.tex);
          gl.uniform4f(p.u.u_texBox!, frame.land!.box.x, frame.land!.box.y, frame.land!.box.w, frame.land!.box.h);
        } else gl.bindTexture(gl.TEXTURE_2D, null);
        this.blend(false);
        // The overcast's base takes away what rises into it: the sky shows there. A shadow dims the land's own colour.
        if (pass.form === 'ceiling' || frame.hides) gl.blendFunc(gl.ZERO, gl.ONE_MINUS_SRC_ALPHA);
        else if (shade) gl.blendFuncSeparate(gl.DST_COLOR, gl.ZERO, gl.ZERO, gl.ONE);
        gl.bindVertexArray(this.quad);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        return;
      }
    }
  }

  /** The land on the sea's horizon, with the smoke and the fog on it: copied off the frame, where it has just been drawn. */
  private islesOf(pass: SeaPass, frame: PassFrame): WebGLTexture | null {
    const { target, box, dpr } = frame;
    if (pass.land < 1 || !target) return null;
    const gl = this.gl;
    const w = Math.min(target.width, Math.round(pass.width * dpr));
    const h = Math.round(pass.land * dpr);
    const y = target.height - Math.round((pass.horizon - box.y) * dpr);
    if (w < 1 || h < 1 || y < 0 || y + h > target.height) return null;
    if (this.isles && (this.isles.w !== w || this.isles.h !== h)) (gl.deleteTexture(this.isles.tex), (this.isles = null));
    this.isles ??= { tex: this.target(w, h, gl.RGBA8), w, h };
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.isles.tex);
    gl.bindFramebuffer(gl.FRAMEBUFFER, target.fbo);
    gl.copyTexSubImage2D(gl.TEXTURE_2D, 0, 0, 0, Math.max(0, Math.round(-box.x * dpr)), y, w, h);
    return this.isles.tex;
  }

  /** The still water's edge across the view (lib/sea.ts Coast), made once. */
  private coastOf(coast: readonly number[]): WebGLTexture {
    if (this.coast?.of === coast) return this.coast.tex;
    const gl = this.gl;
    if (this.coast) gl.deleteTexture(this.coast.tex);
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, tex);
    for (const q of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, q, gl.LINEAR);
    for (const q of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, q, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.R16F, coast.length, 1, 0, gl.RED, gl.FLOAT, Float32Array.from(coast));
    this.coast = { of: coast, tex };
    return tex;
  }

  /** Where the water's mist is as it goes (lib/groundCover.ts mistField), made once as it begins. */
  private mistOf(field: PuddleField, plane: GroundPlane, level: number, across: number): WebGLTexture {
    const key = `${level.toFixed(2)}|${across.toFixed(1)}`;
    const had = this.mists;
    if (had && had.field === field && had.key === key) return had.tex;
    const gl = this.gl;
    if (had) gl.deleteTexture(had.tex);
    const made = mistField(field, plane, level, across);
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.LINEAR);
    for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG16F, made.cols, made.rows, 0, gl.RG, gl.FLOAT, made.texels);
    this.mists = { field, key, made, tex };
    return tex;
  }

  private freeAll() {
    const gl = this.gl;
    if (this.mists) gl.deleteTexture(this.mists.tex);
    if (this.coast) gl.deleteTexture(this.coast.tex);
    if (this.seaPicture) (gl.deleteTexture(this.seaPicture.tex), gl.deleteFramebuffer(this.seaPicture.fbo));
    if (this.bare) gl.deleteVertexArray(this.bare);
    if (this.isles) gl.deleteTexture(this.isles.tex);
    for (const v of this.ramps.values()) gl.deleteTexture(v.tex);
    for (const v of this.clips.values()) if (v.tex) gl.deleteTexture(v.tex);
    for (const v of this.tiles.values()) if (v.tex) gl.deleteTexture(v.tex);
    for (const v of this.blooms.values()) gl.deleteTexture(v.tex);
    for (const v of this.fields.values()) gl.deleteTexture(v.tex);
    for (const v of this.covers.values()) (gl.deleteTexture(v.tex), gl.deleteFramebuffer(v.fbo));
    this.forget();
  }

  /** What it holds on the graphics card, bytes (estimated). */
  memory(): number {
    let bytes = this.ramps.size * RAMP * 8;
    const { dpr } = this.size;
    for (const v of this.clips.values()) bytes += Math.round(v.box.w * dpr) * Math.round(v.box.h * dpr);
    for (const v of [...this.blooms.values(), ...this.covers.values()]) bytes += Math.round(v.box.w * dpr) * Math.round(v.box.h * dpr) * 4;
    for (const f of this.fields.keys()) bytes += f.cols * f.rows * 2;
    for (const t of [this.seaPicture, this.isles]) if (t) bytes += t.w * t.h * 4;
    return bytes;
  }

  dispose() {
    this.disposed = true;
    if (!this.gl.isContextLost()) this.freeAll();
  }
}
