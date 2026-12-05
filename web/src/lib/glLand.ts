// The land drawn by the graphics card (WebGL2; the owner's request of 2026-12-04: the most frames a second the
// scene can give, its looks untouched), from the same shapes as the SVG land (lib/scene.ts Shape).
//
// Everything that costs is done once, when the scene is built: every path cut into triangles (lib/triangulate.ts)
// in one buffer that never changes; each fill and stroke a "paint" in a table the shaders read (its colour slot,
// its fade, glow or texture, its clip, its opacity and what that follows); clips drawn into masks, the glowing
// plants' halos blurred into textures. A change of light is one small upload (the palette: each slot's colour);
// the pulse, the shimmer and the night's glow are a few numbers a frame; the particles move in the vertex shader.
// A frame is two draws: what is opaque from front to back (the depth test skips what lies behind), then the rest
// from back to front, each paint covering a pixel once (its own depth: SVG's nonzero rule over its subpaths).
import { GLOW_SLOTS, type Particle, type Shape } from './scene.ts';
import { boundsOf, fans, flatten, lumOpacity, parseColor, strokes } from './glPath.ts';
import { ringArea, triangulate } from './triangulate.ts';
import { PARTICLE_LOOK, particleReach } from './glParticles.ts';

/** A layer of shapes, drawn in order; `glow`: the glow layer (a fifth of it by day, each path haloed in --lava). */
export type GlLayer = { shapes: Shape[]; glow?: boolean };
export type Rect = { x: number; y: number; w: number; h: number };
type Motion = 'pulse' | 'shimmer' | null;
/** What a paint's opacity (and offset) follows: its run's animation, the night, a glowing plant's step, the glow layer. */
export type Group = { motion: Motion; night: boolean; lum: string | null; glow: boolean };
export type PaletteColor = { slot: string } | { css: string };
export const MODE = { solid: 0, fade: 1, radial: 2, tile: 3, halo: 4 } as const;

export type Paint = {
  color: number;
  mode: number;
  opacity: number;
  group: number;
  /** Its clip's mask, or -1. */
  clip: number;
  /** Its own shape's mask, or -1: where its subpaths turn both ways and overlap, SVG's nonzero rule leaves holes the
   * triangles alone can't (drawn exactly once, with the stencil, when the scene is built). */
  mask: number;
  /** Its texture tile, or -1; a halo's texture (mode halo). */
  tile: number;
  /** Fade: from y, to y; radial: centre x, y, radii; tile: its size. */
  params: [number, number, number, number];
};

export type Plan = {
  paints: Paint[];
  colors: PaletteColor[];
  groups: Group[];
  /** x, y, paint: the opaque paints, front first; then the rest, back first. */
  opaque: Float32Array;
  translucent: Float32Array;
  /** The masks' (clips', and shapes' own) windings: fans to count in the stencil, a quad to cover them; x, y. */
  clipVertices: Float32Array;
  clips: { first: number; count: number; cover: number }[];
  /**
   * The haloed runs' triangles (x, y, paint), one range each, blurred into halo textures. `whole`: from the shapes'
   * coverage alone (a path's own drop-shadow comes before its opacity), `occlude`: none under the shape itself (CSS
   * draws the shadow under its path, which hides it before the two are faded together).
   */
  haloVertices: Float32Array;
  halos: { first: number; count: number; sigma: number; whole: boolean; occlude: boolean }[];
  tiles: { d: string; w: number; h: number }[];
  /** What the shapes cover, in whole device pixels inside the scene. */
  box: Rect | null;
};

/** Room round what a run draws: its strokes, its halo, the shimmer's sway (as the SVG layers had, lib/bounds.ts). */
const PAD = 24;
// app.css: .scene-lum's drop-shadows (outer first, drawn first), .scene-glow path's.
const LUM_HALOS: { sigma: number; color: PaletteColor }[] = [
  { sigma: 2.5, color: { css: 'rgba(150, 255, 210, 0.5)' } },
  { sigma: 1, color: { css: 'rgba(255, 255, 255, 0.35)' } },
];
const GLOW_HALOS: { sigma: number; color: PaletteColor }[] = [{ sigma: 2, color: { slot: 'lava' } }];
const GLOWING = new Set<string>(GLOW_SLOTS);

const union = (a: Rect | null, b: Rect | null): Rect | null => {
  if (!a) return b;
  if (!b) return a;
  const x = Math.min(a.x, b.x);
  const y = Math.min(a.y, b.y);
  return { x, y, w: Math.max(a.x + a.w, b.x + b.w) - x, h: Math.max(a.y + a.h, b.y + b.h) - y };
};
const rectOf = (b: [number, number, number, number] | null, pad = 0): Rect | null => (b ? { x: b[0] - pad, y: b[1] - pad, w: b[2] - b[0] + 2 * pad, h: b[3] - b[1] + 2 * pad } : null);

/** A box grown to whole device pixels and kept inside the scene, or null when nothing of it is in. */
export function snap(r: Rect | null, dpr: number, width: number, height: number): Rect | null {
  if (!r) return null;
  const x0 = Math.max(0, Math.floor(r.x * dpr) / dpr);
  const y0 = Math.max(0, Math.floor(r.y * dpr) / dpr);
  const x1 = Math.min(width, Math.ceil((r.x + r.w) * dpr) / dpr);
  const y1 = Math.min(height, Math.ceil((r.y + r.h) * dpr) / dpr);
  return x1 > x0 && y1 > y0 ? { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } : null;
}

const motionOf = (className: string | undefined): Motion => (className?.includes('scene-pulse') ? 'pulse' : className?.includes('scene-shimmer') ? 'shimmer' : null);

/**
 * The layers as the graphics card draws them (pure: LandRenderer only uploads and draws it). The shapes in runs as
 * the SVG layers split them (one class: one animation, one glowing step), each run's halos under it.
 */
export function planLand(layers: GlLayer[], width: number, height: number, dpr: number): Plan {
  const paints: Paint[] = [];
  const colors: PaletteColor[] = [];
  const colorKeys = new Map<string, number>();
  const color = (c: PaletteColor) => {
    const key = 'slot' in c ? `s:${c.slot}` : `c:${c.css}`;
    let i = colorKeys.get(key);
    if (i === undefined) {
      i = colors.length;
      colors.push(c);
      colorKeys.set(key, i);
    }
    return i;
  };
  const groups: Group[] = [{ motion: null, night: false, lum: null, glow: false }];
  const groupKeys = new Map<string, number>([['null|false|null|false', 0]]);
  const group = (g: Group) => {
    const key = `${g.motion}|${g.night}|${g.lum}|${g.glow}`;
    let i = groupKeys.get(key);
    if (i === undefined) {
      i = groups.length;
      groups.push(g);
      groupKeys.set(key, i);
    }
    return i;
  };
  const clipKeys = new Map<string, number>();
  const clipVertices: number[] = [];
  const clips: Plan['clips'] = [];
  const clipOf = (d: string) => {
    let i = clipKeys.get(d);
    if (i === undefined) {
      const polys = flatten(d);
      const tris = fans(polys);
      const b = boundsOf(polys.flatMap((p) => p.points)) ?? [0, 0, 0, 0];
      i = clips.length;
      clips.push({ first: clipVertices.length / 2, count: tris.length / 2, cover: clipVertices.length / 2 + tris.length / 2 });
      for (const v of tris) clipVertices.push(v);
      clipVertices.push(b[0], b[1], b[2], b[1], b[2], b[3], b[0], b[1], b[2], b[3], b[0], b[3]);
      clipKeys.set(d, i);
    }
    return i;
  };
  const tiles: Plan['tiles'] = [];
  const tileKeys = new Map<string, number>();
  const tileOf = (t: NonNullable<Shape['texture']>) => {
    const key = `${t.w}x${t.h}:${t.d}`;
    let i = tileKeys.get(key);
    if (i === undefined) {
      i = tiles.length;
      tiles.push({ d: t.d, w: t.w, h: t.h });
      tileKeys.set(key, i);
    }
    return i;
  };
  const opaqueParts: { paint: number; tris: number[] }[] = [];
  const translucent: number[] = [];
  const haloVertices: number[] = [];
  const halos: Plan['halos'] = [];
  let box: Rect | null = null;
  const clamp = (r: Rect | null) => snap(r, dpr, width, height);

  for (const layer of layers) {
    // Runs: consecutive shapes of one class (in the glow layer, each path: each has its own drop-shadow).
    const runs: Shape[][] = [];
    for (const shape of layer.shapes) {
      const last = runs[runs.length - 1];
      if (last && !layer.glow && last[0]!.className === shape.className) last.push(shape);
      else runs.push([shape]);
    }
    for (const run of runs) {
      const className = run[0]!.className;
      const motion = motionOf(className);
      const lum = className?.includes('scene-lum') ? className : null;
      // Each shape's fill and stroke: triangles and a paint (indices given once the run's halos are counted).
      const local: { paint: Paint; tris: number[]; opaque: boolean }[] = [];
      let runBox: Rect | null = null;
      for (const s of run) {
        const polys = flatten(s.d);
        const g = group({ motion, night: !!s.night, lum, glow: !!layer.glow });
        const clip = s.clip ? clipOf(s.clip) : -1;
        const opacity = s.opacity ?? 1;
        const plain = (slot: string) => g === 0 && clip === -1 && opacity === 1 && !GLOWING.has(slot);
        if (s.fill !== undefined || s.texture !== undefined) {
          const rings = polys.map((p) => p.points);
          // Subpaths turning both ways: each filled on its own, the shape's exact coverage from its mask.
          const ways = new Set(rings.map((r) => Math.sign(ringArea(r))).filter((w) => w !== 0));
          const mask = ways.size > 1 ? clipOf(s.d) : -1;
          // Masked, its triangles also cover its outline's pixels whole (a band along it): the mask alone gives its
          // edges their antialiasing, not the mask times the triangles' own (which thinned them).
          const tris = mask === -1 ? triangulate(rings) : [...rings.flatMap((r) => triangulate([r])), ...strokes(polys.map((p) => ({ ...p, closed: true })), 2.5)];
          const fb = boundsOf(polys.flatMap((p) => p.points));
          if (tris.length && fb) {
            runBox = union(runBox, rectOf(fb));
            let paint: Paint;
            if ((s.fade || s.halo) && s.fill) {
              const params: Paint['params'] = s.fade ? [s.fade[0], s.fade[1], 0, 0] : [(fb[0] + fb[2]) / 2, (fb[1] + fb[3]) / 2, (fb[2] - fb[0]) / 2, (fb[3] - fb[1]) / 2];
              paint = { color: color({ slot: s.fill }), mode: s.fade ? MODE.fade : MODE.radial, opacity, group: g, clip, mask, tile: -1, params };
              local.push({ paint, tris, opaque: false });
            } else if (s.texture) {
              paint = { color: color({ slot: s.texture.fill }), mode: MODE.tile, opacity, group: g, clip, mask, tile: tileOf(s.texture), params: [s.texture.w, s.texture.h, 0, 0] };
              local.push({ paint, tris, opaque: false });
            } else if (s.fill) {
              paint = { color: color({ slot: s.fill }), mode: MODE.solid, opacity, group: g, clip, mask, tile: -1, params: [0, 0, 0, 0] };
              local.push({ paint, tris, opaque: mask === -1 && plain(s.fill) });
            }
          }
        }
        if (s.stroke) {
          const tris = strokes(polys, s.width ?? 1);
          const sb = boundsOf(tris);
          if (tris.length && sb) {
            runBox = union(runBox, rectOf(sb));
            local.push({ paint: { color: color({ slot: s.stroke }), mode: MODE.solid, opacity, group: g, clip, mask: -1, tile: -1, params: [0, 0, 0, 0] }, tris, opaque: plain(s.stroke) });
          }
        }
      }
      if (!runBox || local.length === 0) continue;
      const grown = clamp({ x: runBox.x - PAD, y: runBox.y - PAD, w: runBox.w + 2 * PAD, h: runBox.h + 2 * PAD });
      if (!grown) continue;
      box = union(box, grown);
      // Its halos first (under it): a quad over the run, its texture the run's own shapes blurred.
      const haloDefs = layer.glow ? GLOW_HALOS : lum ? LUM_HALOS : [];
      const base = paints.length + haloDefs.length;
      // The halo fades with what it is the halo of (its night's light too, when the run's shapes have it).
      const runGroup = group({ motion, night: run.every((s) => s.night), lum, glow: !!layer.glow });
      if (haloDefs.length) {
        const first = haloVertices.length / 3;
        local.forEach((l, k) => {
          for (let v = 0; v < l.tris.length; v += 2) haloVertices.push(l.tris[v]!, l.tris[v + 1]!, base + k);
        });
        const count = haloVertices.length / 3 - first;
        const { x, y, w, h } = grown;
        for (const def of haloDefs) {
          const index = paints.length;
          // A glow path's shadow fades with it (its opacity comes after its filter); a glowing run's is in its shapes'.
          const opacity = layer.glow ? (run[0]!.opacity ?? 1) : 1;
          paints.push({ color: color(def.color), mode: MODE.halo, opacity, group: runGroup, clip: -1, mask: -1, tile: halos.length, params: [0, 0, 0, 0] });
          halos.push({ first, count, sigma: def.sigma, whole: !!layer.glow, occlude: !!layer.glow });
          translucent.push(x, y, index, x + w, y, index, x + w, y + h, index, x, y, index, x + w, y + h, index, x, y + h, index);
        }
      }
      for (const l of local) {
        const index = paints.length;
        paints.push(l.paint);
        if (l.opaque) opaqueParts.push({ paint: index, tris: l.tris });
        else for (let v = 0; v < l.tris.length; v += 2) translucent.push(l.tris[v]!, l.tris[v + 1]!, index);
      }
    }
  }
  // The opaque paints front first: what lies behind a nearer one fails the depth test before it is shaded.
  const opaque: number[] = [];
  for (let k = opaqueParts.length - 1; k >= 0; k--) {
    const { paint, tris } = opaqueParts[k]!;
    for (let v = 0; v < tris.length; v += 2) opaque.push(tris[v]!, tris[v + 1]!, paint);
  }
  return {
    paints,
    colors,
    groups,
    opaque: new Float32Array(opaque),
    translucent: new Float32Array(translucent),
    clipVertices: new Float32Array(clipVertices),
    clips,
    haloVertices: new Float32Array(haloVertices),
    halos,
    tiles,
    box,
  };
}

/** Where the particles go, all of them (glParticles.ts particleReach), in whole device pixels inside the scene. */
export function particlesBox(particles: Particle[], fall: number, width: number, height: number, dpr: number): Rect | null {
  let box: Rect | null = null;
  for (const p of particles) box = union(box, rectOf(particleReach(p, fall)));
  return snap(box, dpr, width, height);
}

/** A triangle wave 0 → 1 → 0 over twice `period` (an `alternate` CSS animation). */
const swing = (t: number, period: number) => {
  const u = (t / period) % 2;
  return u < 1 ? u : 2 - u;
};

/** How much a moving run shows, and how far it has swayed, `t` s in (app.css scene-pulse, scene-shimmer). */
export function motionAt(motion: Motion, t: number): { opacity: number; dx: number } {
  if (motion === 'pulse') return { opacity: 0.775 + 0.225 * Math.cos(Math.PI * swing(t, 4)), dx: 0 };
  if (motion === 'shimmer') {
    const c = Math.cos(Math.PI * swing(t, 5));
    return { opacity: 0.575 - 0.225 * c, dx: -6 * c };
  }
  return { opacity: 1, dx: 0 };
}

/** CSS's cubic-bezier(x1, y1, x2, y2) at x (0-1). */
export function cubicBezier(x1: number, y1: number, x2: number, y2: number, x: number): number {
  const bez = (s: number, p1: number, p2: number) => 3 * (1 - s) * (1 - s) * s * p1 + 3 * (1 - s) * s * s * p2 + s * s * s;
  let lo = 0;
  let hi = 1;
  for (let i = 0; i < 24; i++) {
    const mid = (lo + hi) / 2;
    if (bez(mid, x1, x2) < x) lo = mid;
    else hi = mid;
  }
  return bez((lo + hi) / 2, y1, y2);
}

/**
 * A group's opacity and offset at `t` s and a night level: the night's own light (a fifth by day), the glow layer's,
 * a glowing plant's step (`lum`: its opacity now, eased by the caller as app.css's 0.7 s transition), the pulse or
 * shimmer (none when the player asked for less motion).
 */
export function groupAt(g: Group, t: number, night: number, lum: number, still: boolean): [number, number] {
  let o = 1;
  if (g.night) o *= 0.2 + 0.8 * night;
  if (g.glow) o *= 0.2 + 0.8 * night;
  if (g.lum) o *= lum;
  if (g.motion && !still) {
    const m = motionAt(g.motion, t);
    return [o * m.opacity, m.dx];
  }
  return [o, 0];
}

// --- The WebGL2 part ---------------------------------------------------------------------------------------------

const MAX_GROUPS = 64;

const VS_LAND = `#version 300 es
layout(location = 0) in vec2 a_pos;
layout(location = 1) in float a_paint;
uniform vec4 u_box;
uniform float u_count;
uniform int u_solo;
uniform highp sampler2D u_table;
uniform highp sampler2D u_palette;
uniform vec4 u_groups[${MAX_GROUPS}];
out vec2 v_pos;
flat out vec4 v_color;
flat out vec4 v_param;
flat out vec4 v_misc;
void main() {
  int i = int(a_paint + 0.5);
  vec4 t0 = texelFetch(u_table, ivec2(0, i), 0);
  vec4 t1 = texelFetch(u_table, ivec2(1, i), 0);
  v_param = texelFetch(u_table, ivec2(2, i), 0);
  vec4 g = u_solo > 0 ? vec4(1.0, 0.0, 0.0, 0.0) : u_groups[int(t0.w + 0.5)];
  vec4 c = u_solo > 0 ? vec4(1.0) : texelFetch(u_palette, ivec2(int(t0.x + 0.5), 0), 0);
  v_color = vec4(c.rgb, c.a * (u_solo == 2 ? 1.0 : t0.z) * g.x);
  v_misc = vec4(t0.y, t1.x, t1.y, t1.z);
  v_pos = a_pos;
  vec2 p = (a_pos + vec2(g.y, 0.0) - u_box.xy) / u_box.zw * 2.0 - 1.0;
  float z = 1.0 - 2.0 * (float(i) + 1.0) / (u_count + 2.0);
  gl_Position = vec4(p.x, -p.y, z, 1.0);
}`;

const FS_LAND = `#version 300 es
precision highp float;
precision highp sampler2DArray;
in vec2 v_pos;
flat in vec4 v_color;
flat in vec4 v_param;
flat in vec4 v_misc;
uniform vec4 u_maskBox;
uniform sampler2DArray u_masks;
uniform sampler2DArray u_tiles;
out vec4 o;
float layerAt(float code) {
  int k = int(code + 0.5);
  vec2 uv = vec2((v_pos.x - u_maskBox.x) / u_maskBox.z, 1.0 - (v_pos.y - u_maskBox.y) / u_maskBox.w);
  vec4 m = texture(u_masks, vec3(uv, float(k / 4)));
  int c = k - (k / 4) * 4;
  return c == 0 ? m.r : c == 1 ? m.g : c == 2 ? m.b : m.a;
}
void main() {
  int mode = int(v_misc.x + 0.5);
  float a = 1.0;
  if (mode == 1) {
    float d = v_param.y - v_param.x;
    a = clamp((v_pos.y - v_param.x) / (abs(d) < 0.001 ? 0.001 : d), 0.0, 1.0);
  } else if (mode == 2) {
    float t = length((v_pos - v_param.xy) / max(v_param.zw, vec2(0.001)));
    a = t < 0.4 ? mix(1.0, 0.45, t / 0.4) : mix(0.45, 0.0, clamp((t - 0.4) / 0.6, 0.0, 1.0));
  } else if (mode == 3) {
    a = texture(u_tiles, vec3(v_pos / v_param.xy, v_misc.y)).a;
  } else if (mode == 4) {
    a = layerAt(v_misc.y);
  }
  if (v_misc.z > -0.5) a *= layerAt(v_misc.z);
  if (v_misc.w > -0.5) a *= layerAt(v_misc.w);
  float alpha = v_color.a * a;
  o = vec4(v_color.rgb * alpha, alpha);
}`;

// A clip's triangles, white, into one channel of a mask.
const VS_WHITE = `#version 300 es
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

// A full-box pass over a texture (the halos' blur).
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
uniform sampler2D u_source;
uniform int u_occlude;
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
    sum += texture(u_tex, uv).a * w * inside;
    total += w;
  }
  float a = sum / total;
  // Under its own shape, none (its shape hid it before the two were faded).
  if (u_occlude == 1) a *= 1.0 - texture(u_source, v_uv).a;
  o = vec4(a);
}`;

// The particles, moved as app.css moves them (lib/glParticles.ts is the same in JavaScript, and tested).
const VS_PARTICLE = `#version 300 es
layout(location = 0) in vec2 a_corner;
layout(location = 1) in vec4 i_box;
layout(location = 2) in vec4 i_time;
layout(location = 3) in vec4 i_color;
layout(location = 4) in vec4 i_glow;
layout(location = 5) in vec4 i_fly;
uniform vec4 u_box;
uniform float u_time;
uniform float u_night;
uniform float u_fall;
out vec2 v_local;
flat out vec4 v_place;
flat out vec4 v_color;
flat out vec4 v_glow;
const vec3 FLIGHT[20] = vec3[20](
  vec3(0.0, 0.0, 0.0), vec3(0.5, 1.0, -24.0), vec3(1.0, 0.0, 0.0), vec3(2.0, 0.0, 0.0), vec3(2.0, 0.0, 0.0),
  vec3(0.0, 0.0, 0.0), vec3(0.35, 0.5, -5.0), vec3(0.7, 0.8, 3.0), vec3(1.0, 0.0, 0.0), vec3(2.0, 0.0, 0.0),
  vec3(0.0, 0.0, 0.0), vec3(0.3, 0.3, 10.0), vec3(0.65, 0.7, -34.0), vec3(1.0, 0.0, 0.0), vec3(2.0, 0.0, 0.0),
  vec3(0.0, 0.0, 0.0), vec3(0.2, 1.0, -12.0), vec3(0.45, -0.6, -22.0), vec3(0.7, 0.4, -4.0), vec3(1.0, 0.0, 0.0));
const vec2 BLINK[84] = vec2[84](
  vec2(0.0, 0.0), vec2(0.3, 1.0), vec2(0.5, 0.3), vec2(0.7, 1.0), vec2(1.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0),
  vec2(0.0, 0.0), vec2(0.74, 0.0), vec2(0.8, 1.0), vec2(0.86, 0.85), vec2(0.92, 0.0), vec2(1.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0),
  vec2(0.0, 0.0), vec2(0.66, 0.0), vec2(0.69, 1.0), vec2(0.72, 0.0), vec2(0.78, 0.0), vec2(0.81, 1.0), vec2(0.86, 0.0), vec2(1.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0),
  vec2(0.0, 0.2), vec2(0.5, 0.85), vec2(1.0, 0.2), vec2(2.0, 0.2), vec2(2.0, 0.2), vec2(2.0, 0.2), vec2(2.0, 0.2), vec2(2.0, 0.2), vec2(2.0, 0.2), vec2(2.0, 0.2), vec2(2.0, 0.2), vec2(2.0, 0.2), vec2(2.0, 0.2), vec2(2.0, 0.2),
  vec2(0.0, 0.0), vec2(0.03, 1.0), vec2(0.06, 0.0), vec2(0.11, 1.0), vec2(0.14, 0.0), vec2(0.19, 1.0), vec2(0.22, 0.0), vec2(0.27, 1.0), vec2(0.3, 0.0), vec2(0.35, 1.0), vec2(0.38, 0.0), vec2(0.43, 1.0), vec2(0.46, 0.0), vec2(1.0, 0.0),
  vec2(0.0, 0.0), vec2(0.08, 1.0), vec2(0.12, 0.2), vec2(0.15, 1.0), vec2(0.3, 0.0), vec2(0.58, 0.0), vec2(0.62, 0.8), vec2(0.68, 0.0), vec2(1.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0), vec2(2.0, 0.0));
float bez(float s, float p1, float p2) { return 3.0 * (1.0 - s) * (1.0 - s) * s * p1 + 3.0 * (1.0 - s) * s * s * p2 + s * s * s; }
float easeInOut(float x) {
  float lo = 0.0;
  float hi = 1.0;
  for (int i = 0; i < 16; i++) {
    float mid = 0.5 * (lo + hi);
    if (bez(mid, 0.42, 0.58) < x) lo = mid; else hi = mid;
  }
  return bez(0.5 * (lo + hi), 0.0, 1.0);
}
float cycle(float t, float duration, float delay) {
  float u = t - delay;
  return u < 0.0 ? -1.0 : fract(u / duration);
}
vec2 flight(int kind, float t) {
  int b = kind * 5;
  for (int k = 0; k < 4; k++) {
    vec3 a = FLIGHT[b + k];
    vec3 c = FLIGHT[b + k + 1];
    if (t <= c.x) return mix(a.yz, c.yz, easeInOut(clamp((t - a.x) / max(c.x - a.x, 0.0001), 0.0, 1.0)));
  }
  return vec2(0.0);
}
float blink(int kind, float t) {
  int b = kind * 14;
  for (int k = 0; k < 13; k++) {
    vec2 a = BLINK[b + k];
    vec2 c = BLINK[b + k + 1];
    if (t <= c.x) return mix(a.y, c.y, clamp((t - a.x) / max(c.x - a.x, 0.0001), 0.0, 1.0));
  }
  return 0.0;
}
float keys3(float t, float peakAt, float peak) {
  return t < peakAt ? peak * t / peakAt : peak * (1.0 - (t - peakAt) / (1.0 - peakAt));
}
void main() {
  int kind = int(i_time.w + 0.5);
  vec2 move = vec2(0.0);
  float scale = 1.0;
  float opacity = 1.0;
  if (kind == 6) {
    float m = cycle(u_time, i_time.x, i_time.y);
    if (m >= 0.0) {
      vec2 f = flight(int(i_fly.z + 0.5), m);
      move = vec2(f.x * i_time.z, f.y);
    }
    float b = cycle(u_time, i_fly.x, i_fly.y);
    opacity = u_night < 0.02 ? 0.0 : b < 0.0 ? 1.0 : blink(int(i_fly.w + 0.5), b) * u_night;
  } else {
    float u = cycle(u_time, i_time.x, i_time.y);
    if (u >= 0.0) {
      if (kind <= 1) move = vec2(i_time.z * u, u_fall * u);
      else if (kind == 3) {
        move = vec2(i_time.z * u, -260.0 * u);
        scale = 0.6 + 2.9 * u;
        opacity = keys3(u, 0.2, 0.9);
      } else if (kind == 4) {
        move = vec2(i_time.z * u, -30.0 * u);
        opacity = keys3(u, 0.2, 1.0);
      } else {
        move = vec2(i_time.z * u, -320.0 * u);
        opacity = keys3(u, 0.15, 1.0);
      }
    }
  }
  if (opacity <= 0.003) {
    gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
    return;
  }
  vec2 half_ = i_box.zw * 0.5 * scale;
  vec4 glow = vec4(i_glow.x * scale, i_glow.y, i_glow.z, i_glow.w);
  float reach = max(glow.y + 3.0 * glow.x, 3.0 * glow.z) + 1.0;
  v_local = a_corner * (half_ + reach);
  v_place = vec4(0.0, 0.0, half_);
  v_color = vec4(i_color.rgb, i_color.a * opacity);
  v_glow = glow;
  vec2 c = (i_box.xy + i_box.zw * 0.5 + move + v_local - u_box.xy) / u_box.zw * 2.0 - 1.0;
  gl_Position = vec4(c.x, -c.y, 0.0, 1.0);
}`;

// A particle as app.css draws it: a disc (or rain's thin rounded streak, or ash's soft puff), its box-shadows
// (a disc blurred: half an erfc across its rim).
const FS_PARTICLE = `#version 300 es
precision highp float;
in vec2 v_local;
flat in vec4 v_place;
flat in vec4 v_color;
flat in vec4 v_glow;
uniform float u_dpr;
out vec4 o;
float erfc1(float x) {
  float x2 = x * x;
  return 1.0 - sign(x) * sqrt(1.0 - exp(-x2 * (1.27324 + 0.147 * x2) / (1.0 + 0.147 * x2)));
}
float shadow(float d, float r, float sigma) {
  return sigma <= 0.0 ? 0.0 : 0.5 * erfc1((d - r) / (sigma * 1.41421356));
}
void main() {
  vec2 h = v_place.zw;
  float d = length(v_local);
  float r = h.x;
  float body;
  if (v_glow.w > 0.5 && v_glow.w < 1.5) {
    float rad = min(1.0, min(h.x, h.y));
    vec2 q = abs(v_local) - h + rad;
    float sd = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - rad;
    body = clamp(0.5 - sd * u_dpr, 0.0, 1.0);
  } else {
    body = clamp((r - d) * u_dpr + 0.5, 0.0, 1.0);
    if (v_glow.w > 1.5) body *= clamp(1.0 - d / (0.99 * r), 0.0, 1.0);
  }
  float s1 = shadow(d, r + v_glow.y, v_glow.x);
  float s2 = shadow(d, r, v_glow.z);
  float glow = s1 + s2 * (1.0 - s1);
  float a = (body + glow * (1.0 - body)) * v_color.a;
  o = vec4(v_color.rgb * a, a);
}`;

const PARTICLE_KINDS: Particle['kind'][] = ['snow', 'rain', 'ember', 'ash', 'dust', 'spore', 'firefly'];
const FLIGHTS = ['wander', 'hover', 'climb', 'dart'];
const BLINKS = ['pulse', 'flash', 'double', 'glow', 'burst', 'flicker'];
/** Floats per particle: box (x, y, w, h), time (duration, delay, drift, kind), colour, glow (σ, spread, σ, shape), flight (period, phase, flight, blink). */
const PARTICLE_FLOATS = 20;
const SHAPES = { disc: 0, drop: 1, puff: 2 } as const;

type Program = { program: WebGLProgram; u: Record<string, WebGLUniformLocation | null> };
type Built = {
  plan: Plan;
  dpr: number;
  /** The canvas's box: the shapes', or all the scene when particles fall across it. */
  box: Rect;
  /** The shapes' box, drawn multisampled then laid on the canvas. */
  shapes: Rect | null;
  shapesPx: [number, number];
  msaa: { fbo: WebGLFramebuffer; color: WebGLRenderbuffer; depth: WebGLRenderbuffer } | null;
  vao: WebGLVertexArrayObject;
  buffer: WebGLBuffer;
  table: WebGLTexture;
  palette: WebGLTexture;
  masks: WebGLTexture;
  tiles: WebGLTexture;
  particles: Particle[];
  particleVao: WebGLVertexArrayObject | null;
  particleBuffer: WebGLBuffer | null;
  particleData: Float32Array;
  fall: number;
  opaqueCount: number;
  translucentCount: number;
  /** Graphics memory held, bytes (estimated). */
  bytes: number;
};

export class LandRenderer {
  /** Samples a pixel for antialiasing (as many as the card has, up to this). */
  static samples = 4;
  /** Scenes built since the bench last read them, and the ms they took (the bench's figures). */
  static builds = { count: 0, ms: 0 };
  private gl: WebGL2RenderingContext;
  private canvas: HTMLCanvasElement;
  private land!: Program;
  private white!: Program;
  private blur!: Program;
  private particle!: Program;
  private unitQuad!: WebGLVertexArrayObject;
  private built: Built | null = null;
  private args: [GlLayer[], Particle[], number, number, number, number] | null = null;
  private vars: Record<string, string> = {};
  private paletteDirty = true;
  private start = performance.now();
  private lost = false;
  /** No motion (the player asked for less; a dev comparison at rest). */
  still = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  private groupValues = new Float32Array(MAX_GROUPS * 4);
  private lastValues = new Float32Array(MAX_GROUPS * 4);
  private lums = new Map<string, { from: number; to: number; at: number }>();
  private drewParticles = false;
  private particleColors = '';

  /** A renderer on the canvas, or null without WebGL2 (or with too many contexts open: the browser keeps about 16). */
  static create(canvas: HTMLCanvasElement): LandRenderer | null {
    const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false, preserveDrawingBuffer: false });
    if (!gl || gl.isContextLost()) return null;
    try {
      return new LandRenderer(canvas, gl);
    } catch {
      return null;
    }
  }

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.canvas = canvas;
    this.gl = gl;
    canvas.addEventListener('webglcontextlost', this.onLost);
    canvas.addEventListener('webglcontextrestored', this.onRestored);
    this.init();
  }

  private onLost = (e: Event) => {
    e.preventDefault();
    this.lost = true;
    this.built = null;
  };

  private onRestored = () => {
    this.lost = false;
    this.init();
    const args = this.args;
    this.args = null;
    if (args) this.setScene(...args);
  };

  private init() {
    const gl = this.gl;
    const compile = (vs: string, fs: string): Program => {
      const program = gl.createProgram()!;
      for (const [type, src] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]] as const) {
        const shader = gl.createShader(type)!;
        gl.shaderSource(shader, src);
        gl.compileShader(shader);
        if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader');
        gl.attachShader(program, shader);
      }
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? 'program');
      const u: Program['u'] = {};
      const count = gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS) as number;
      for (let i = 0; i < count; i++) {
        const name = gl.getActiveUniform(program, i)!.name.replace(/\[0\]$/, '');
        u[name] = gl.getUniformLocation(program, name);
      }
      return { program, u };
    };
    this.land = compile(VS_LAND, FS_LAND);
    this.white = compile(VS_WHITE, FS_WHITE);
    this.blur = compile(VS_FULL, FS_BLUR);
    this.particle = compile(VS_PARTICLE, FS_PARTICLE);
    this.unitQuad = gl.createVertexArray()!;
    gl.bindVertexArray(this.unitQuad);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    // Samplers: the paint table, the palette, the masks and halos, the tiles.
    gl.useProgram(this.land.program);
    gl.uniform1i(this.land.u.u_table!, 0);
    gl.uniform1i(this.land.u.u_palette!, 1);
    gl.uniform1i(this.land.u.u_masks!, 2);
    gl.uniform1i(this.land.u.u_tiles!, 3);
    gl.useProgram(this.blur.program);
    gl.uniform1i(this.blur.u.u_tex!, 4);
    gl.uniform1i(this.blur.u.u_source!, 5);
  }

  /** The shapes and particles to draw, in a scene `width` × `height`; `fall`: how far rain and snow fall. */
  setScene(layers: GlLayer[], particles: Particle[], width: number, height: number, fall: number, dpr: number) {
    const args: LandRenderer['args'] = [layers, particles, width, height, fall, dpr];
    if (this.built && this.args?.every((v, i) => v === args[i])) return;
    this.args = args;
    if (this.lost) return;
    const began = performance.now();
    this.free();
    const gl = this.gl;
    const plan = planLand(layers, width, height, dpr);
    const shapes = plan.box;
    // The canvas: the shapes' box, and where the particles go (not the whole scene: drawn every frame, a canvas makes
    // the browser compose again all it covers).
    const box = union(shapes, particlesBox(particles, fall, width, height, dpr)) ?? { x: 0, y: 0, w: 1 / dpr, h: 1 / dpr };
    const px = (r: Rect): [number, number] => [Math.max(1, Math.round(r.w * dpr)), Math.max(1, Math.round(r.h * dpr))];
    const shapesPx = shapes ? px(shapes) : ([1, 1] as [number, number]);
    let bytes = 0;

    // The triangles: opaque ones, then the rest; x, y, paint.
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    const buffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    const vertices = new Float32Array(plan.opaque.length + plan.translucent.length);
    vertices.set(plan.opaque, 0);
    vertices.set(plan.translucent, plan.opaque.length);
    gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STATIC_DRAW);
    bytes += vertices.byteLength;
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 12, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 1, gl.FLOAT, false, 12, 8);
    gl.bindVertexArray(null);

    // The paint table: three texels a paint.
    const rows = Math.max(1, plan.paints.length);
    const tableData = new Float32Array(rows * 12);
    plan.paints.forEach((p, i) => {
      // A halo's texture is in the masks' array, after the clips.
      const tile = p.mode === MODE.halo ? plan.clips.length + p.tile : p.tile;
      tableData.set([p.color, p.mode, p.opacity, p.group, tile, p.clip, p.mask, 0, ...p.params], i * 12);
    });
    const floatTexture = (w: number, h: number, data: Float32Array | null) => {
      const tex = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, w, h, 0, gl.RGBA, gl.FLOAT, data);
      return tex;
    };
    gl.activeTexture(gl.TEXTURE0);
    const table = floatTexture(3, rows, tableData);
    gl.activeTexture(gl.TEXTURE1);
    const palette = floatTexture(Math.max(1, plan.colors.length), 1, null);
    this.paletteDirty = true;

    // Clips and halos: one channel each of a texture array over the shapes' box.
    gl.activeTexture(gl.TEXTURE2);
    const layerCount = Math.ceil((plan.clips.length + plan.halos.length) / 4);
    const masks = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, masks);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    if (layerCount > 0 && shapes) {
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, gl.RGBA8, shapesPx[0], shapesPx[1], layerCount);
      bytes += shapesPx[0] * shapesPx[1] * 4 * layerCount;
    } else gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, gl.RGBA8, 1, 1, 1);

    // Texture tiles, all the same size in an array (each repeats by its own size in the scene).
    gl.activeTexture(gl.TEXTURE3);
    const tiles = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, tiles);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_T, gl.REPEAT);
    if (plan.tiles.length) {
      const size = Math.min(512, Math.max(8, ...plan.tiles.map((t) => Math.ceil(Math.max(t.w, t.h) * dpr))));
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, gl.RGBA8, size, size, plan.tiles.length);
      bytes += size * size * 4 * plan.tiles.length;
      const c = document.createElement('canvas');
      c.width = size;
      c.height = size;
      const ctx = c.getContext('2d')!;
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
      plan.tiles.forEach((t, i) => {
        ctx.setTransform(1, 0, 0, 1, 0, 0);
        ctx.clearRect(0, 0, size, size);
        ctx.setTransform(size / t.w, 0, 0, size / t.h, 0, 0);
        ctx.fillStyle = '#fff';
        ctx.fill(new Path2D(t.d));
        gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, i, size, size, 1, gl.RGBA, gl.UNSIGNED_BYTE, c);
      });
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    } else gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, gl.RGBA8, 1, 1, 1);

    // Where the shapes are drawn: multisampled, with depth, as big as they are; laid on the canvas each frame.
    let msaa: Built['msaa'] = null;
    if (shapes) {
      const samples = Math.min(LandRenderer.samples, gl.getParameter(gl.MAX_SAMPLES) as number);
      const color = gl.createRenderbuffer()!;
      gl.bindRenderbuffer(gl.RENDERBUFFER, color);
      gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.RGBA8, shapesPx[0], shapesPx[1]);
      const depth = gl.createRenderbuffer()!;
      gl.bindRenderbuffer(gl.RENDERBUFFER, depth);
      gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.DEPTH_COMPONENT24, shapesPx[0], shapesPx[1]);
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, color);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      msaa = { fbo, color, depth };
      bytes += shapesPx[0] * shapesPx[1] * samples * 8;
    }

    // The particles: their boxes and times never change; colours come from the palette's slots.
    let particleVao: WebGLVertexArrayObject | null = null;
    let particleBuffer: WebGLBuffer | null = null;
    const particleData = new Float32Array(particles.length * PARTICLE_FLOATS);
    if (particles.length) {
      particleVao = gl.createVertexArray()!;
      gl.bindVertexArray(particleVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
      particleBuffer = gl.createBuffer()!;
      gl.bindBuffer(gl.ARRAY_BUFFER, particleBuffer);
      for (let a = 1; a <= 5; a++) {
        gl.enableVertexAttribArray(a);
        gl.vertexAttribPointer(a, 4, gl.FLOAT, false, PARTICLE_FLOATS * 4, (a - 1) * 16);
        gl.vertexAttribDivisor(a, 1);
      }
      gl.bindVertexArray(null);
      this.particleColors = '';
    }

    this.built = {
      plan,
      dpr,
      box,
      shapes,
      shapesPx,
      msaa,
      vao,
      buffer,
      table,
      palette,
      masks,
      tiles,
      particles,
      particleVao,
      particleBuffer,
      particleData,
      fall,
      opaqueCount: plan.opaque.length / 3,
      translucentCount: plan.translucent.length / 3,
      bytes,
    };
    this.drawMasks(this.built);
    // The land's textures stay bound to their units from here on (nothing else uses this context).
    this.bindLandTextures(this.built);
    gl.useProgram(this.land.program);
    if (shapes) gl.uniform4f(this.land.u.u_box!, shapes.x, shapes.y, shapes.w, shapes.h);
    if (shapes) gl.uniform4f(this.land.u.u_maskBox!, shapes.x, shapes.y, shapes.w, shapes.h);
    gl.uniform1f(this.land.u.u_count!, plan.paints.length);
    gl.uniform1i(this.land.u.u_solo!, 0);
    gl.useProgram(this.particle.program);
    gl.uniform4f(this.particle.u.u_box!, box.x, box.y, box.w, box.h);
    gl.uniform1f(this.particle.u.u_dpr!, dpr);
    gl.uniform1f(this.particle.u.u_fall!, fall);
    const [cw, ch] = px(box);
    this.canvas.width = cw;
    this.canvas.height = ch;
    Object.assign(this.canvas.style, { left: `${box.x}px`, top: `${box.y}px`, width: `${box.w}px`, height: `${box.h}px` });
    this.lastValues.fill(-1);
    this.drewParticles = false;
    LandRenderer.builds.count++;
    LandRenderer.builds.ms += performance.now() - began;
  }

  /** Clips drawn into their masks; each haloed run's shapes drawn, blurred into its halo. */
  private drawMasks(b: Built) {
    const gl = this.gl;
    const { plan, shapes } = b;
    const total = plan.clips.length + plan.halos.length;
    if (!shapes || total === 0) return;
    const [w, h] = b.shapesPx;
    const samples = Math.min(LandRenderer.samples, gl.getParameter(gl.MAX_SAMPLES) as number);
    const rb = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, rb);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.RGBA8, w, h);
    const stencil = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, stencil);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.DEPTH24_STENCIL8, w, h);
    const ms = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, ms);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, rb);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_STENCIL_ATTACHMENT, gl.RENDERBUFFER, stencil);
    const layer = gl.createFramebuffer()!;
    // Scratch textures for the blur.
    const scratch = [0, 1].map(() => {
      const tex = gl.createTexture()!;
      gl.activeTexture(gl.TEXTURE4);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, w, h);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
      return { tex, fbo };
    });
    const clipBuffer = gl.createBuffer()!;
    const clipVao = gl.createVertexArray()!;
    gl.bindVertexArray(clipVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, clipBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, plan.clipVertices.length ? plan.clipVertices : new Float32Array(6), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    const haloBuffer = gl.createBuffer()!;
    const haloVao = gl.createVertexArray()!;
    gl.bindVertexArray(haloVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, haloBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, plan.haloVertices.length ? plan.haloVertices : new Float32Array(9), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 12, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 1, gl.FLOAT, false, 12, 8);
    gl.bindVertexArray(null);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.SCISSOR_TEST);
    gl.viewport(0, 0, w, h);
    const channelMask = (c: number) => gl.colorMask(c === 0, c === 1, c === 2, c === 3);
    // Each channel k: clips first, then halos. A layer's four channels are drawn multisampled, then resolved.
    for (let L = 0; L * 4 < total; L++) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, layer);
      gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, b.masks, 0, L);
      gl.colorMask(true, true, true, true);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      // Clips of this layer: drawn white into their channels, multisampled, then resolved into the layer.
      const clipsHere = [0, 1, 2, 3].map((c) => L * 4 + c).filter((k) => k < plan.clips.length);
      if (clipsHere.length) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, ms);
        gl.colorMask(true, true, true, true);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.disable(gl.BLEND);
        gl.useProgram(this.white.program);
        gl.uniform4f(this.white.u.u_box!, shapes.x, shapes.y, shapes.w, shapes.h);
        gl.bindVertexArray(clipVao);
        // Each mask the SVG way: its windings counted in the stencil, then covered where the count isn't 0 (the
        // count going back to 0 for the next).
        gl.enable(gl.STENCIL_TEST);
        gl.stencilMask(0xff);
        gl.clearStencil(0);
        gl.clear(gl.STENCIL_BUFFER_BIT);
        for (const k of clipsHere) {
          const c = plan.clips[k]!;
          if (!c.count) continue;
          gl.colorMask(false, false, false, false);
          gl.stencilFunc(gl.ALWAYS, 0, 0xff);
          gl.stencilOpSeparate(gl.FRONT, gl.KEEP, gl.KEEP, gl.INCR_WRAP);
          gl.stencilOpSeparate(gl.BACK, gl.KEEP, gl.KEEP, gl.DECR_WRAP);
          gl.drawArrays(gl.TRIANGLES, c.first, c.count);
          channelMask(k - L * 4);
          gl.stencilFunc(gl.NOTEQUAL, 0, 0xff);
          gl.stencilOp(gl.ZERO, gl.ZERO, gl.ZERO);
          gl.drawArrays(gl.TRIANGLES, c.cover, 6);
        }
        gl.disable(gl.STENCIL_TEST);
        gl.colorMask(true, true, true, true);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, ms);
        gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, layer);
        gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
      }
      // Halos of this layer: the run drawn (white, its own alpha) multisampled, resolved, blurred across then down
      // into its channel.
      for (let c = 0; c < 4; c++) {
        const k = L * 4 + c - plan.clips.length;
        const halo = plan.halos[k];
        if (k < 0 || !halo) continue;
        gl.bindFramebuffer(gl.FRAMEBUFFER, ms);
        gl.colorMask(true, true, true, true);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
        gl.useProgram(this.land.program);
        gl.uniform4f(this.land.u.u_box!, shapes.x, shapes.y, shapes.w, shapes.h);
        gl.uniform4f(this.land.u.u_maskBox!, shapes.x, shapes.y, shapes.w, shapes.h);
        gl.uniform1f(this.land.u.u_count!, plan.paints.length);
        gl.uniform1i(this.land.u.u_solo!, halo.whole ? 2 : 1);
        this.bindLandTextures(b);
        gl.bindVertexArray(haloVao);
        gl.drawArrays(gl.TRIANGLES, halo.first, halo.count);
        gl.uniform1i(this.land.u.u_solo!, 0);
        gl.disable(gl.BLEND);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, ms);
        gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, scratch[0]!.fbo);
        gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
        gl.useProgram(this.blur.program);
        gl.uniform1f(this.blur.u.u_sigma!, halo.sigma * b.dpr);
        gl.uniform1i(this.blur.u.u_occlude!, 0);
        gl.activeTexture(gl.TEXTURE5);
        gl.bindTexture(gl.TEXTURE_2D, scratch[0]!.tex);
        gl.bindVertexArray(this.unitQuad);
        gl.activeTexture(gl.TEXTURE4);
        gl.bindFramebuffer(gl.FRAMEBUFFER, scratch[1]!.fbo);
        gl.bindTexture(gl.TEXTURE_2D, scratch[0]!.tex);
        gl.uniform2f(this.blur.u.u_step!, 1 / w, 0);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        gl.bindFramebuffer(gl.FRAMEBUFFER, layer);
        channelMask(c);
        gl.uniform1i(this.blur.u.u_occlude!, halo.occlude ? 1 : 0);
        gl.bindTexture(gl.TEXTURE_2D, scratch[1]!.tex);
        gl.uniform2f(this.blur.u.u_step!, 0, 1 / h);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        gl.colorMask(true, true, true, true);
      }
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindVertexArray(null);
    for (const s of scratch) {
      gl.deleteTexture(s.tex);
      gl.deleteFramebuffer(s.fbo);
    }
    gl.deleteFramebuffer(ms);
    gl.deleteFramebuffer(layer);
    gl.deleteRenderbuffer(rb);
    gl.deleteRenderbuffer(stencil);
    gl.deleteBuffer(clipBuffer);
    gl.deleteBuffer(haloBuffer);
    gl.deleteVertexArray(clipVao);
    gl.deleteVertexArray(haloVao);
  }

  private bindLandTextures(b: Built) {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, b.table);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, b.palette);
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, b.masks);
    gl.activeTexture(gl.TEXTURE3);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, b.tiles);
  }

  /** The scene's colours (its CSS variables: --<slot>, --night): the palette is uploaded again at the next frame. */
  setVars(vars: Record<string, string>) {
    if (vars === this.vars) return;
    this.vars = vars;
    this.paletteDirty = true;
  }

  private colorOf(c: PaletteColor | string | null | undefined): [number, number, number, number] {
    if (!c) return [0, 0, 0, 0];
    if (typeof c === 'string') return parseColor(c.startsWith('--') ? this.vars[c] : c);
    return parseColor('slot' in c ? this.vars[`--${c.slot}`] : c.css);
  }

  private get night(): number {
    return Number(this.vars['--night'] ?? 0) || 0;
  }

  /** A glowing step's opacity now: its target by the night, reached over 0.7 s, eased out (app.css .scene-lum). */
  private lumNow(className: string, now: number): number {
    const target = lumOpacity(className, this.night);
    let s = this.lums.get(className);
    if (!s) {
      s = { from: target, to: target, at: now };
      this.lums.set(className, s);
    }
    const t = Math.min(1, (now - s.at) / 700);
    const current = s.from + (s.to - s.from) * cubicBezier(0, 0, 0.58, 1, t);
    if (target !== s.to) {
      s.from = current;
      s.to = target;
      s.at = now;
      return current;
    }
    return current;
  }

  /** Draws the frame if anything in it changed: the light, a moving run, the particles. */
  draw(now: number) {
    const b = this.built;
    if (this.lost || !b) return;
    const gl = this.gl;
    const { plan } = b;
    const t = (now - this.start) / 1000;
    const night = this.night;
    let changed = false;
    if (this.paletteDirty) {
      this.paletteDirty = false;
      const data = new Float32Array(Math.max(1, plan.colors.length) * 4);
      plan.colors.forEach((c, i) => data.set(this.colorOf(c), i * 4));
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, b.palette);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, Math.max(1, plan.colors.length), 1, gl.RGBA, gl.FLOAT, data);
      changed = true;
      if (b.particles.length) this.particleColorsFor(b);
    }
    const values = this.groupValues;
    plan.groups.forEach((g, i) => {
      const [o, dx] = groupAt(g, t, night, g.lum ? this.lumNow(g.lum, now) : 1, this.still);
      values[i * 4] = o;
      values[i * 4 + 1] = dx;
    });
    const n = plan.groups.length * 4;
    for (let i = 0; i < n; i++) {
      if (values[i] !== this.lastValues[i]) {
        changed = true;
        this.lastValues.set(values.subarray(0, n));
        break;
      }
    }
    // Fireflies alone, by day: nothing to draw (they shine by the night).
    const moving = b.particles.length > 0 && !this.still && (night >= 0.02 || b.particles.some((p) => p.kind !== 'firefly'));
    if (!changed && !moving && !this.drewParticles) return;
    this.drewParticles = moving;

    // The shapes, multisampled: the opaque ones front first, then the rest back first.
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.colorMask(true, true, true, true);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (b.msaa && b.shapes) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, b.msaa.fbo);
      gl.viewport(0, 0, b.shapesPx[0], b.shapesPx[1]);
      gl.depthMask(true);
      gl.clearDepth(1);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.enable(gl.DEPTH_TEST);
      gl.depthFunc(gl.LESS);
      gl.useProgram(this.land.program);
      gl.uniform4fv(this.land.u.u_groups!, values.subarray(0, Math.max(4, n)));
      gl.bindVertexArray(b.vao);
      gl.disable(gl.BLEND);
      if (b.opaqueCount) gl.drawArrays(gl.TRIANGLES, 0, b.opaqueCount);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      if (b.translucentCount) gl.drawArrays(gl.TRIANGLES, b.opaqueCount, b.translucentCount);
      gl.disable(gl.DEPTH_TEST);
      // Resolved onto the canvas where the shapes are.
      const dpr = b.dpr;
      const x = Math.round((b.shapes.x - b.box.x) * dpr);
      const y = this.canvas.height - Math.round((b.shapes.y - b.box.y) * dpr) - b.shapesPx[1];
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, b.msaa.fbo);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, null);
      gl.blitFramebuffer(0, 0, b.shapesPx[0], b.shapesPx[1], x, y, x + b.shapesPx[0], y + b.shapesPx[1], gl.COLOR_BUFFER_BIT, gl.NEAREST);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    }
    if (moving && b.particleVao) {
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      gl.useProgram(this.particle.program);
      gl.uniform1f(this.particle.u.u_time!, t);
      gl.uniform1f(this.particle.u.u_night!, night);
      gl.bindVertexArray(b.particleVao);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, b.particles.length);
    }
    gl.bindVertexArray(null);
  }

  /** The particles' data, their colours from the slots now (uploaded only when those change). */
  private particleColorsFor(b: Built) {
    const slots = ['--ember', '--spore', '--firefly'].map((s) => this.vars[s] ?? '').join('|');
    if (slots === this.particleColors) return;
    this.particleColors = slots;
    const data = b.particleData;
    b.particles.forEach((p, i) => {
      const look = PARTICLE_LOOK[p.kind];
      const c = look.color ? parseColor(look.color) : p.kind === 'firefly' && p.firefly ? parseColor(p.firefly.color) : p.color ? parseColor(p.color) : this.colorOf(look.slot);
      const halo = p.firefly?.halo ?? 8;
      // Box-shadows: blur B is a Gaussian of σ = B / 2. A firefly's: half its halo with 1 px spread, and its halo.
      const shadow = look.shadows[0];
      const [s1, spread, s2] = p.kind === 'firefly' ? [halo * 0.25, 1, halo * 0.5] : shadow ? [shadow[0] / 2, shadow[1], 0] : [0, 0, 0];
      const w = p.kind === 'rain' ? 1.2 : p.size;
      data.set(
        [
          p.x, p.y, w, p.size,
          p.duration, p.delay, p.drift, PARTICLE_KINDS.indexOf(p.kind),
          ...c,
          s1, spread, s2, SHAPES[look.shape],
          p.firefly?.period ?? 1, p.firefly?.phase ?? 0, Math.max(0, FLIGHTS.indexOf(p.firefly?.move ?? 'wander')), Math.max(0, BLINKS.indexOf(p.firefly?.blink ?? 'pulse')),
        ],
        i * PARTICLE_FLOATS,
      );
    });
    const gl = this.gl;
    gl.bindBuffer(gl.ARRAY_BUFFER, b.particleBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
  }

  /** What the graphics card holds for this scene, bytes (estimated: the canvas, buffers, textures). */
  memory(): number {
    const b = this.built;
    return b ? b.bytes + this.canvas.width * this.canvas.height * 8 : 0;
  }

  private free() {
    const b = this.built;
    if (!b) return;
    const gl = this.gl;
    for (const t of [b.table, b.palette, b.masks, b.tiles]) gl.deleteTexture(t);
    if (b.msaa) {
      gl.deleteFramebuffer(b.msaa.fbo);
      gl.deleteRenderbuffer(b.msaa.color);
      gl.deleteRenderbuffer(b.msaa.depth);
    }
    gl.deleteBuffer(b.buffer);
    gl.deleteVertexArray(b.vao);
    if (b.particleBuffer) gl.deleteBuffer(b.particleBuffer);
    if (b.particleVao) gl.deleteVertexArray(b.particleVao);
    this.built = null;
  }

  dispose() {
    this.free();
    this.canvas.removeEventListener('webglcontextlost', this.onLost);
    this.canvas.removeEventListener('webglcontextrestored', this.onRestored);
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}
