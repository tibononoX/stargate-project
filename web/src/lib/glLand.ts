// The land drawn by the graphics card (WebGL2; the owner's request of 2026-12-04: the most frames a second the
// scene can give, its looks untouched), from the same shapes as the SVG land (lib/scene.ts Shape).
//
// Everything that costs is done once, when the scene is built: every path cut into triangles (lib/triangulate.ts)
// in one buffer that never changes; each fill and stroke a "paint" in a table the shaders read (its colour slot,
// its fade, glow or texture, its clip, its opacity and what that follows); clips drawn into masks, the glowing
// plants' halos blurred into textures. A change of light is one small upload (the palette: each slot's colour);
// the pulse, the shimmer and the night's glow are a few numbers a frame; the plants swaying in the wind a few each
// (lib/sway.ts), as often as they visibly move; the particles move in the vertex shader.
// A frame is two draws: what is opaque from front to back (the depth test skips what lies behind), then the rest
// from back to front, each paint covering a pixel once (its own depth: SVG's nonzero rule over its subpaths).
import { GLOW_SLOTS, type Particle, type Shape } from './scene.ts';
import { boundsOf, fans, flatten, lumOpacity, parseColor, strokes } from './glPath.ts';
import { ringArea, triangulate } from './triangulate.ts';
import { snowCaps } from './snowCaps.ts';
import { PARTICLE_LOOK, particleReach } from './glParticles.ts';
import { amongPace, PassDrawer, passBox, SEA_EVERY, WATER_EVERY, type Pass, type PassFrame, type SeaPass, type Water } from './glGround.ts';
import type { Spill, SpillOn } from './gateSpill.ts';
import { spillMoves } from './glSpill.ts';
import { STEADY, type Gusts } from './gusts.ts';
import { plantsIn, SQUALL_REACH, SWAY_TEXELS, Swaying, swayReach, type Plant, type Swayed, type SwayWind } from './sway.ts';
import { canvasOf, releaseSurface, surfaceFor, type Surface } from './glSurface.ts';
import { requestProgram, resolveAll, type Program, type ProgramRef } from './glProgram.ts';
import { maxSamples } from './glLimits.ts';

/** A layer of shapes, drawn in order; `glow`: the glow layer (a fifth of it by day, each path haloed in --lava). */
export type GlLayer = { shapes: Shape[]; glow?: boolean };
export type Rect = { x: number; y: number; w: number; h: number };
type Motion = 'pulse' | 'shimmer' | null;
/**
 * What a paint's opacity (and offset) follows: its run's animation, the night, a glowing plant's step, the glow layer,
 * how deep the snow is (`cap`: piled on what stands).
 */
export type Group = { motion: Motion; night: boolean; lum: string | null; glow: boolean; cap?: boolean };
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
  /** Its own light (a glowing colour: lava, embers, glowing life), for the bloom: 1, else 0. */
  emits?: number;
};

export type Plan = {
  paints: Paint[];
  colors: PaletteColor[];
  groups: Group[];
  /**
   * x, y, paint, sway (the plant it belongs to, from 1; 0: none, it stands still. Under 0, piled snow: `capCode`): the
   * opaque paints, front first; then the rest, back first.
   */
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
  /** The plants the wind sways (lib/sway.ts), each once. */
  plants: Plant[];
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
/** A paint in a glowing colour gives off its light (the bloom, lib/glBloom.ts). */
const emitsOf = (slot: string | undefined) => (slot && GLOWING.has(slot) ? 1 : 0);
/**
 * How bright the land's lights are for the bloom (lava, embers, glowing plants and polyps): a little brighter than
 * their colour, as a light seen in the dark is.
 */
export const LAND_BLOOM = 1.6;

const union = (a: Rect | null, b: Rect | null): Rect | null => {
  if (!a) return b;
  if (!b) return a;
  const x = Math.min(a.x, b.x);
  const y = Math.min(a.y, b.y);
  return { x, y, w: Math.max(a.x + a.w, b.x + b.w) - x, h: Math.max(a.y + a.h, b.y + b.h) - y };
};
const rectOf = (b: [number, number, number, number] | null, pad = 0): Rect | null => (b ? { x: b[0] - pad, y: b[1] - pad, w: b[2] - b[0] + 2 * pad, h: b[3] - b[1] + 2 * pad } : null);

/** How many times brighter than it shows a layer may be drawn, at most 64 (by doubling: the light of the hour hardly ever changes it). */
export function brighter(colors: readonly (readonly number[])[]): number {
  const most = Math.max(0.001, ...colors.flatMap((c) => c.slice(0, 3)));
  return Math.min(64, 2 ** Math.max(0, Math.floor(Math.log2(1 / most))));
}

/** A box grown to whole device pixels and kept inside the scene, or null when nothing of it is in. */
export function snap(r: Rect | null, dpr: number, width: number, height: number): Rect | null {
  if (!r) return null;
  const x0 = Math.max(0, Math.floor(r.x * dpr) / dpr);
  const y0 = Math.max(0, Math.floor(r.y * dpr) / dpr);
  const x1 = Math.min(width, Math.ceil((r.x + r.w) * dpr) / dpr);
  const y1 = Math.min(height, Math.ceil((r.y + r.h) * dpr) / dpr);
  return x1 > x0 && y1 > y0 ? { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } : null;
}

/** A vertex of piled snow: its plant (0: none) and how far it rises at its deepest (px), as one number under 0. */
const CAP_STEP = 256;
export const capCode = (plant: number, rise: number) => -(plant * CAP_STEP + Math.min(CAP_STEP - 1, Math.abs(rise)));

/** Rings all turned the same way: together they cover what any of them does, none cutting a hole in another. */
const turned = (rings: number[][]) =>
  rings.map((r) => {
    if (ringArea(r) >= 0) return r;
    const back: number[] = [];
    for (let i = r.length - 2; i >= 0; i -= 2) back.push(r[i]!, r[i + 1]!);
    return back;
  });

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
  const groupKeys = new Map<string, number>([['null|false|null|false|false', 0]]);
  const group = (g: Group) => {
    const key = `${g.motion}|${g.night}|${g.lum}|${g.glow}|${!!g.cap}`;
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
  // The plants, each once; what hardly moves in the strongest wind (a far tree a few px high) stands still.
  const plants: Plant[] = [];
  const plantKeys = new Map<string, number>();
  const plantOf = (p: Plant | null) => {
    if (!p || swayReach(p) * dpr < 0.8) return 0;
    const key = `${p.kind}|${p.x}|${p.y}|${p.h}`;
    let i = plantKeys.get(key);
    if (i === undefined) {
      plants.push(p);
      i = plants.length;
      plantKeys.set(key, i);
    }
    return i;
  };
  const opaqueParts: { paint: number; tris: number[]; sway: number[] | null }[] = [];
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
      const local: { paint: Paint; tris: number[]; opaque: boolean; sway?: number[] | null }[] = [];
      let runBox: Rect | null = null;
      for (const s of run) {
        // A shape of plants: each one's part of it apart, its vertices its own.
        const parts = plantsIn(s.d);
        const swaying = parts.some((q) => q.plant);
        const cut = swaying ? parts.map((q) => ({ plant: plantOf(q.plant), polys: flatten(q.d) })) : [];
        const polys = swaying ? cut.flatMap((q) => q.polys) : flatten(s.d);
        const reach = swaying ? Math.max(0, ...parts.map((q) => (q.plant ? SQUALL_REACH * swayReach(q.plant) : 0))) : 0;
        const g = group({ motion, night: !!s.night, lum, glow: !!layer.glow });
        const clip = s.clip ? clipOf(s.clip) : -1;
        const opacity = s.opacity ?? 1;
        const plain = (slot: string) => g === 0 && clip === -1 && opacity === 1 && !GLOWING.has(slot);
        if (s.fill !== undefined || s.texture !== undefined) {
          const rings = polys.map((p) => p.points);
          // Subpaths turning both ways: each filled on its own, the shape's exact coverage from its mask.
          const ways = new Set(swaying ? [] : rings.map((r) => Math.sign(ringArea(r))).filter((w) => w !== 0));
          const mask = ways.size > 1 ? clipOf(s.d) : -1;
          // Masked, its triangles also cover its outline's pixels whole (a band along it): the mask alone gives its
          // edges their antialiasing, not the mask times the triangles' own (which thinned them).
          // (Plants cover each other, none cutting a hole in another.)
          const sway: number[] = [];
          const tris = swaying
            ? cut.flatMap((q) => {
                const own = turned(q.polys.map((p) => p.points)).flatMap((r) => triangulate([r]));
                for (let v = 0; v < own.length; v += 2) sway.push(q.plant);
                return own;
              })
            : mask === -1
              ? triangulate(rings)
              : [...rings.flatMap((r) => triangulate([r])), ...strokes(polys.map((p) => ({ ...p, closed: true })), 2.5)];
          const fb = boundsOf(polys.flatMap((p) => p.points));
          if (tris.length && fb) {
            runBox = union(runBox, rectOf(fb, reach));
            let paint: Paint;
            if ((s.fade || s.halo) && s.fill) {
              const params: Paint['params'] = s.fade ? [s.fade[0], s.fade[1], 0, 0] : [(fb[0] + fb[2]) / 2, (fb[1] + fb[3]) / 2, (fb[2] - fb[0]) / 2, (fb[3] - fb[1]) / 2];
              paint = { color: color({ slot: s.fill }), mode: s.fade ? MODE.fade : MODE.radial, opacity, group: g, clip, mask, tile: -1, params };
              local.push({ paint, tris, opaque: false });
            } else if (s.texture) {
              paint = { color: color({ slot: s.texture.fill }), mode: MODE.tile, opacity, group: g, clip, mask, tile: tileOf(s.texture), params: [s.texture.w, s.texture.h, 0, 0], emits: emitsOf(s.texture.fill) };
              local.push({ paint, tris, opaque: false });
            } else if (s.fill) {
              paint = { color: color({ slot: s.fill }), mode: MODE.solid, opacity, group: g, clip, mask, tile: -1, params: [0, 0, 0, 0], emits: emitsOf(s.fill) };
              local.push({ paint, tris, opaque: mask === -1 && plain(s.fill), sway: swaying ? sway : null });
              // The snow piled on it: two strips the card raises as it deepens.
              if (s.cap && s.cap * dpr >= 1) {
                const caps = (swaying ? cut : [{ plant: 0, polys }]).map((q) => ({ plant: q.plant, ...snowCaps(q.polys.map((p) => p.points), s.cap!) }));
                const deep = group({ motion: null, night: false, lum: null, glow: false, cap: true });
                for (const [slot, key] of [['capShade', 'shade'], ['cap', 'lit']] as const) {
                  const strip = caps.flatMap((c) => c[key].tris);
                  if (strip.length) local.push({ paint: { color: color({ slot }), mode: MODE.solid, opacity: 1, group: deep, clip, mask: -1, tile: -1, params: [0, 0, 0, 0] }, tris: strip, opaque: false, sway: caps.flatMap((c) => c[key].rise.map((r) => capCode(c.plant, r))) });
                }
              }
            }
          }
        }
        if (s.stroke) {
          const sway: number[] = [];
          const tris = swaying
            ? cut.flatMap((q) => {
                const own = strokes(q.polys, s.width ?? 1);
                for (let v = 0; v < own.length; v += 2) sway.push(q.plant);
                return own;
              })
            : strokes(polys, s.width ?? 1);
          const sb = boundsOf(tris);
          if (tris.length && sb) {
            runBox = union(runBox, rectOf(sb, reach));
            local.push({ paint: { color: color({ slot: s.stroke }), mode: MODE.solid, opacity, group: g, clip, mask: -1, tile: -1, params: [0, 0, 0, 0], emits: emitsOf(s.stroke) }, tris, opaque: plain(s.stroke), sway: swaying ? sway : null });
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
          translucent.push(x, y, index, 0, x + w, y, index, 0, x + w, y + h, index, 0, x, y, index, 0, x + w, y + h, index, 0, x, y + h, index, 0);
        }
      }
      for (const l of local) {
        const index = paints.length;
        paints.push(l.paint);
        if (l.opaque) opaqueParts.push({ paint: index, tris: l.tris, sway: l.sway ?? null });
        else for (let v = 0; v < l.tris.length; v += 2) translucent.push(l.tris[v]!, l.tris[v + 1]!, index, l.sway?.[v / 2] ?? 0);
      }
    }
  }
  // The opaque paints front first: what lies behind a nearer one fails the depth test before it is shaded.
  const opaque: number[] = [];
  for (let k = opaqueParts.length - 1; k >= 0; k--) {
    const { paint, tris, sway } = opaqueParts[k]!;
    for (let v = 0; v < tris.length; v += 2) opaque.push(tris[v]!, tris[v + 1]!, paint, sway?.[v / 2] ?? 0);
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
    plants,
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
/** Plants a row of their texture. */
const PLANT_COLS = 256;
/** How far the plants of a layer move before it is drawn again, px; how long it waits at most to look at the wind again, ms. */
const SWAY_PX = 0.5;
/** The gate's shimmering light on the land is drawn again this often, ms. */
const SPILL_EVERY = 30;
const SWAY_WAIT = 400;

const VS_LAND = `#version 300 es
layout(location = 0) in vec2 a_pos;
layout(location = 1) in float a_paint;
layout(location = 2) in float a_sway;
uniform vec4 u_box;
uniform float u_count;
uniform int u_solo;
uniform highp sampler2D u_table;
uniform highp sampler2D u_palette;
uniform vec4 u_groups[${MAX_GROUPS}];
// The plants in the wind (lib/sway.ts Swaying.write), two texels each, ${PLANT_COLS} a row; 0: all still.
uniform highp sampler2D u_plants;
uniform int u_windy;
out vec2 v_pos;
flat out vec4 v_color;
flat out vec4 v_param;
flat out vec4 v_misc;
flat out float v_emit;
// Where its plant's foot is (px down; 0: no plant).
flat out float v_foot;
// Where a plant's point is moved to (lib/sway.ts swayedPoint is the same, and tested): its stem an arc as long as it was,
// what it bears turned with it, its crown swept downwind; its boughs stirring, its leaves fluttering.
vec2 swayed(vec2 p, int k) {
  ivec2 at = ivec2((k % ${PLANT_COLS}) * 2, k / ${PLANT_COLS});
  vec4 s = texelFetch(u_plants, at, 0);
  vec4 m = texelFetch(u_plants, at + ivec2(1, 0), 0);
  vec2 r = vec2(p.x - s.x, s.y - p.y);
  float up = clamp(r.y / s.z, 0.0, 1.4);
  float a = m.x * up;
  vec2 stem = abs(m.x) < 0.001 ? vec2(0.5 * m.x * up * up, up) : vec2(1.0 - cos(a), sin(a)) / m.x;
  float side = r.x + s.w * abs(r.x) * up;
  float own = 9.0 * r.x / s.z + 7.0 * r.y / s.z + 0.7 * s.x;
  float wide = m.y * up * (0.3 + min(1.0, abs(r.x) / (0.3 * s.z)));
  float leaf = 0.37 * p.x + 0.29 * p.y;
  float light = m.z * min(1.0, 2.0 * up);
  return vec2(
    s.x + s.z * stem.x + side * cos(a) + wide * sin(m.w + own) + light * sin(3.0 * m.w + leaf),
    s.y - (s.z * stem.y + r.y - s.z * up - side * sin(a) + 0.6 * wide * cos(m.w + 1.7 * own) + 0.6 * light * cos(3.0 * m.w + 1.3 * leaf)));
}
void main() {
  int i = int(a_paint + 0.5);
  vec4 t0 = texelFetch(u_table, ivec2(0, i), 0);
  vec4 t1 = texelFetch(u_table, ivec2(1, i), 0);
  v_emit = t1.w;
  v_param = texelFetch(u_table, ivec2(2, i), 0);
  vec4 g = u_solo > 0 ? vec4(1.0, 0.0, 0.0, 0.0) : u_groups[int(t0.w + 0.5)];
  vec4 c = u_solo > 0 ? vec4(1.0) : texelFetch(u_palette, ivec2(int(t0.x + 0.5), 0), 0);
  v_color = vec4(c.rgb, c.a * (u_solo == 2 ? 1.0 : t0.z) * g.x);
  v_misc = vec4(t0.y, t1.x, t1.y, t1.z);
  v_pos = a_pos;
  // Its plant, in the wind; piled snow (a_sway under 0) risen as high as it is deep (g.z).
  int plant = a_sway < 0.0 ? int(-a_sway / ${CAP_STEP}.0) : int(a_sway + 0.5);
  vec2 to = a_pos + vec2(g.y, a_sway < 0.0 ? (a_sway + float(plant) * ${CAP_STEP}.0) * g.z : 0.0);
  if (u_windy > 0 && plant > 0) to = swayed(to, plant - 1);
  v_foot = u_windy > 0 && plant > 0 ? texelFetch(u_plants, ivec2(((plant - 1) % ${PLANT_COLS}) * 2, (plant - 1) / ${PLANT_COLS}), 0).y : 0.0;
  vec2 p = (to - u_box.xy) / u_box.zw * 2.0 - 1.0;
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
flat in float v_emit;
flat in float v_foot;
uniform vec4 u_maskBox;
uniform sampler2DArray u_masks;
uniform sampler2DArray u_tiles;
// 0: as drawn; 1: with the bloom (the halos drawn by hand round each glowing shape left out: the bloom spreads their
// light instead; the glows in the air stay, the air lit by them); 2: its lights for the bloom (the glowing paints' light,
// the rest dark, hiding the lights behind it); 3: where the foot of each thing is, for the gate's light on it (lib/glSpill.ts).
uniform int u_pass;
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
  if ((u_pass > 0 && mode == 4) || (u_pass == 2 && mode == 2)) discard;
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
  if (u_pass == 3) {
    if (alpha < 0.5) discard;
    float foot = ((v_foot > 0.0 ? v_foot : v_pos.y) + 8.0) / 16.0;
    o = vec4(floor(foot) / 255.0, fract(foot), 0.0, 1.0);
    return;
  }
  o = vec4((u_pass == 2 ? v_color.rgb * v_emit : v_color.rgb) * alpha, alpha);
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

/**
 * What a canvas draws, in order (docs/GL_PLAN.md phase 2): layers of land, each drawn once into a texture of its own
 * box and laid on the canvas (again only when its light or a motion changes); the particles; the ground and weather
 * passes (lib/glGround.ts). A layer of land may have its own colours (`vars`: the gate's light on the platform) and be
 * laid masked by light pools, as light (`screen`), flickering with the event horizon.
 */
export type SceneItem = (
  /** `weight`: its share of a `cast` group of two lands fading one into the other (their shares sum to 1). */
  | { kind: 'land'; layers: GlLayer[]; vars?: Record<string, string> | null; weight?: number }
  | { kind: 'particles'; particles: Particle[]; fall: number }
  | { kind: 'pass'; pass: Pass }
) & {
  /** Which part of the scene it is, for the bench to leave it out. */
  part?: GroundPart;
  /** A layer of land the gate lights (lib/gateSpill.ts): how it stands. */
  spill?: SpillOn;
  /**
   * Drawn with the items next to it of the same group, together, then laid as one: masked by light pools, as light
   * (screen), flickering with the event horizon (the gate's light on the ground and the platform, as one CSS layer).
   */
  cast?: Cast;
};

/** A group of items laid as one (`SceneItem.cast`); `fade`: one season's land fading into the next's, no light of the gate's. */
export type Cast = { id: number; fade: true };

/**
 * The parts of what the land's renderer draws that the day/night bench can switch off (bench/DayNight.tsx), as
 * `SceneItem.part` names them; `cast`: the gate's lights laid on the land; `sway`: the plants' motion in the wind.
 */
export type GroundPart = 'far' | 'hills' | 'near' | 'particles' | 'ground' | 'weather' | 'cast' | 'plumes' | 'among' | 'water' | 'lying' | 'drops' | 'sway';
const partsOff = new Set<GroundPart>();
const shownItem = (i: SceneItem) => !i.part || !partsOff.has(i.part);
let partsChanged = 0;
export function setGroundPartOff(part: GroundPart, off: boolean) {
  if (off) partsOff.add(part);
  else partsOff.delete(part);
  partsChanged++;
}

type LandBuilt = {
  layers: GlLayer[];
  own: boolean;
  /** How much brighter than it shows it is drawn (a dark night's colours, for the gate's light to find them: `brighter`). */
  bright: number;
  brightened: boolean;
  plan: Plan;
  /** The shapes' box, drawn multisampled, then resolved into `resolved`, laid on the canvas each frame. */
  shapes: Rect | null;
  shapesPx: [number, number];
  resolved: { fbo: WebGLFramebuffer; tex: WebGLTexture } | null;
  /** Whether it has paints that give off light (lava, glowing life); their light drawn into `lights` (the bloom). */
  emits: boolean;
  lights: { fbo: WebGLFramebuffer; tex: WebGLTexture } | null;
  /** Where the foot of each thing in it is, while the gate lights it (FS_LAND u_pass 3). */
  feet: { fbo: WebGLFramebuffer; tex: WebGLTexture; depth: WebGLRenderbuffer } | null;
  vao: WebGLVertexArrayObject;
  buffer: WebGLBuffer;
  table: WebGLTexture;
  palette: WebGLTexture;
  masks: WebGLTexture;
  tiles: WebGLTexture;
  opaqueCount: number;
  translucentCount: number;
  /** Its own colours, or null: the canvas's. */
  vars: Record<string, string> | null;
  paletteDirty: boolean;
  values: Float32Array;
  last: Float32Array;
  drawn: boolean;
  /** Its plants in the wind (lib/sway.ts): as they move, as the shader reads them; when they are next to be looked at (ms). */
  plants: { swayed: Swayed[]; texels: Float32Array; tex: WebGLTexture; next: number } | null;
  /** Graphics memory held, bytes (estimated). */
  bytes: number;
};

type ParticlesBuilt = {
  particles: Particle[];
  fall: number;
  box: Rect | null;
  vao: WebGLVertexArrayObject;
  buffer: WebGLBuffer;
  data: Float32Array;
  colors: string;
};

export class LandRenderer {
  /** Samples a pixel for antialiasing (as many as the card has, up to this). */
  static samples = 4;
  /** Scenes built since the bench last read them, and the ms they took (the bench's figures). */
  static builds = { count: 0, ms: 0 };
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private land!: Program;
  private white!: Program;
  private blur!: Program;
  private particle!: Program;
  /** Its programs on their way (lib/glProgram.ts): nothing is built or drawn until they and the passes' are ready. */
  private refs!: Record<'land' | 'white' | 'blur' | 'particle', ProgramRef>;
  private compiledAll = false;
  /** What to draw, asked for before the programs were ready: built once they are. */
  private deferred: { items: SceneItem[]; width: number; height: number; dpr: number } | null = null;
  private unitQuad!: WebGLVertexArrayObject;
  private passes!: PassDrawer;
  private items: SceneItem[] = [];
  private lands: (LandBuilt | null)[] = [];
  private particlesBuilt: ParticlesBuilt | null = null;
  private scene = { width: 0, height: 0, dpr: 1 };
  private box: Rect = { x: 0, y: 0, w: 1, h: 1 };
  private vars: Record<string, string> = {};
  private start = performance.now();
  private lost = false;
  private dirty = true;
  private drewMoving = false;
  private lastFlicker = -1;
  private partsSeen = -1;
  /** The gate's light on the scene (lib/gateSpill.ts), null while it is dark. */
  spill: Spill | null = null;
  private spilledAt = -Infinity;
  private spilled: Spill | null = null;
  /** The event horizon's flicker now (0 to 1), read each frame by what flickers with it. */
  flicker: { current: number } | null = null;
  /** The wind on the plants and the server's time (ms), set before each frame; null: still air. */
  wind: SwayWind | null = null;
  clock = 0;
  private swaying = new Swaying();
  /** The gusts now (shared `gustFactor`: 1 the mean wind), set before each frame: the rain's and the snow's slant. */
  gust = 1;
  /** Those a few seconds round the moment, set before each frame: they cross what falls (lib/gusts.ts). */
  gusts: Gusts = STEADY;
  /** How deep the snow piled on what stands on the ground is, 0 to 1 (lib/groundCover.ts `snowDepth`), set before each frame. */
  snow = 0;
  /** Goes up as something is picked by hand (GlScene): what hangs among the mountains jumps to it. */
  picked = 0;
  /** How much of the time moved by hand the clouds have gone through, s (lib/rush.ts): what hangs among the mountains too. */
  rushed = 0;
  /** No motion (the player asked for less; a dev comparison at rest). */
  still = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  private lums = new Map<string, { from: number; to: number; at: number }>();
  /** Where a group is drawn before it is laid on the canvas: a texture as big as the canvas, made when first needed. */
  private groupTarget: { fbo: WebGLFramebuffer; tex: WebGLTexture; w: number; h: number } | null = null;
  private msaa: { fbo: WebGLFramebuffer; color: WebGLRenderbuffer; depth: WebGLRenderbuffer; w: number; h: number; bytes: number } | null = null;
  /** When the frame was last drawn (ms): what hangs among the ranges drifts too slowly to be drawn at every beat. */
  private drawnAt = -Infinity;
  /** What its water mirrored when last drawn (the mirror's version). */
  private mirrored = -1;

  /** A renderer on the canvas, or null without WebGL2 (or with too many contexts open: the browser keeps about 16). */
  static create(target: HTMLCanvasElement | Surface): LandRenderer | null {
    const surface = surfaceFor(target);
    if (!surface) return null;
    try {
      return new LandRenderer(surface);
    } catch {
      return null;
    }
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    canvasOf(surface)?.addEventListener('webglcontextlost', this.onLost);
    canvasOf(surface)?.addEventListener('webglcontextrestored', this.onRestored);
    this.init();
  }

  private onLost = (e: Event) => {
    e.preventDefault();
    this.lost = true;
    this.groupTarget = null;
    this.msaa = null;
    this.lands = [];
    this.particlesBuilt = null;
    this.passes.forget();
  };

  private onRestored = () => {
    this.lost = false;
    this.init();
    const items = this.items;
    this.items = [];
    this.scene = { width: 0, height: 0, dpr: 0 };
    const { width, height, dpr } = this.lastScene;
    this.setItems(items, width, height, dpr);
  };

  private lastScene = { width: 0, height: 0, dpr: 1 };

  private init() {
    const gl = this.gl;
    // Compiled aside (lib/glProgram.ts), the same programs as the scene's other canvases'; their samplers' units set
    // once each is ready: the paint table, the palette, the masks and halos, the tiles; the blur's source and halo.
    this.compiledAll = false;
    // Asked now, before the programs go (asked later, it would wait for them).
    maxSamples(gl);
    this.refs = {
      land: requestProgram(gl, VS_LAND, FS_LAND, (p) => {
        gl.uniform1i(p.u.u_table!, 0);
        gl.uniform1i(p.u.u_palette!, 1);
        gl.uniform1i(p.u.u_masks!, 2);
        gl.uniform1i(p.u.u_tiles!, 3);
        gl.uniform1i(p.u.u_plants!, 6);
      }),
      white: requestProgram(gl, VS_WHITE, FS_WHITE),
      blur: requestProgram(gl, VS_FULL, FS_BLUR, (p) => {
        gl.uniform1i(p.u.u_tex!, 4);
        gl.uniform1i(p.u.u_source!, 5);
      }),
      particle: requestProgram(gl, VS_PARTICLE, FS_PARTICLE),
    };
    this.unitQuad = gl.createVertexArray()!;
    gl.bindVertexArray(this.unitQuad);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    if (this.passes) this.passes.init();
    else this.passes = new PassDrawer(gl);
  }

  /** Whether its programs and the passes' are ready (asked each frame until they are; none waits where the browser compiles aside). */
  private compiled(): boolean {
    if (this.compiledAll) return true;
    const own = resolveAll(this.refs);
    const passes = this.passes.compiled();
    if (!own.programs || !passes) return false;
    Object.assign(this, own.programs);
    this.compiledAll = true;
    return true;
  }

  /** One of its programs will never be ready (lib/glProgram.ts said why): the scene goes back to the browser's drawing. */
  get failed(): boolean {
    return Object.values(this.refs).some((r) => r.failed) || this.passes.failed;
  }

  /** The shapes and particles to draw (one layer of land and the particles over it), in a scene `width` × `height`. */
  setScene(layers: GlLayer[], particles: Particle[], width: number, height: number, fall: number, dpr: number) {
    const was = this.items;
    const a = was[0];
    const b = was[1];
    const same = was.length === 2 && a?.kind === 'land' && a.layers === layers && b?.kind === 'particles' && b.particles === particles && b.fall === fall;
    this.setItems(same ? was : [{ kind: 'land', layers }, { kind: 'particles', particles, fall }], width, height, dpr);
  }

  /** What to draw, in order, in a scene `width` × `height` at `dpr` device pixels a pixel. */
  setItems(items: SceneItem[], width: number, height: number, dpr: number) {
    // Built once its programs are ready (the masks and halos are drawn with them): until then, kept for `draw`.
    if (!this.compiled()) {
      this.deferred = { items, width, height, dpr };
      this.dirty = true;
      return;
    }
    this.deferred = null;
    const sized = this.scene.width === width && this.scene.height === height && this.scene.dpr === dpr;
    if (sized && items === this.items) return;
    const began = performance.now();
    this.items = items;
    this.lastScene = { width, height, dpr };
    this.dirty = true;
    if (this.lost) return;
    this.scene = { width, height, dpr };
    // The land layers: each kept if its shapes (and whether it has colours of its own) are the same, else built.
    const old = sized ? this.lands.filter((b): b is LandBuilt => b !== null) : [];
    if (!sized) for (const b of this.lands) if (b) this.freeLand(b);
    let built = 0;
    this.lands = items.map((item) => {
      if (item.kind !== 'land') return null;
      const own = !!item.vars;
      const at = old.findIndex((b) => b.layers === item.layers && b.own === own);
      let b: LandBuilt;
      if (at >= 0) b = old.splice(at, 1)[0]!;
      else {
        b = this.buildLand(item.layers, own, width, height, dpr);
        built++;
      }
      if (own && b.vars !== item.vars) {
        b.vars = item.vars!;
        b.paletteDirty = true;
      }
      return b;
    });
    for (const b of old) this.freeLand(b);
    if (built) this.swaying.keep(new Set(this.lands.flatMap((b) => b?.plants?.swayed ?? [])));
    // The particles: kept if the same.
    const p = items.find((i): i is Extract<SceneItem, { kind: 'particles' }> => i.kind === 'particles') ?? null;
    if (!p || !sized || this.particlesBuilt?.particles !== p.particles || this.particlesBuilt.fall !== p.fall) {
      this.freeParticles();
      if (p && p.particles.length) this.particlesBuilt = this.buildParticles(p.particles, p.fall, width, height, dpr);
    }
    // The passes' masks, ramps and tiles.
    const passes = items.filter((i): i is Extract<SceneItem, { kind: 'pass' }> => i.kind === 'pass').map((i) => i.pass);
    this.passes.prepare(passes, width, height, dpr);
    // The canvas: all that is drawn on it (not the whole scene: a canvas drawn every frame makes the browser compose
    // again all it covers).
    const boxes: (Rect | null)[] = [...this.lands.map((b) => b?.shapes ?? null), this.particlesBuilt?.box ?? null, ...passes.map((q) => passBox(q, width, height))];
    const box = snap(boxes.reduce<Rect | null>((a, b) => union(a, b), null), dpr, width, height) ?? { x: 0, y: 0, w: 1 / dpr, h: 1 / dpr };
    if (box.x !== this.box.x || box.y !== this.box.y || box.w !== this.box.w || box.h !== this.box.h || !sized) {
      this.box = box;
      this.surface.place(Math.max(1, Math.round(box.w * dpr)), Math.max(1, Math.round(box.h * dpr)), box);
    }
    if (built) {
      LandRenderer.builds.count++;
      LandRenderer.builds.ms += performance.now() - began;
    }
  }

  /** One layer of land on the graphics card: its triangles, paint table, palette, masks and halos, its target. */
  private buildLand(layers: GlLayer[], own: boolean, width: number, height: number, dpr: number): LandBuilt {
    const gl = this.gl;
    const plan = planLand(layers, width, height, dpr);
    const shapes = plan.box;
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
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 16, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 1, gl.FLOAT, false, 16, 8);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 1, gl.FLOAT, false, 16, 12);
    gl.bindVertexArray(null);

    // The paint table: three texels a paint.
    const rows = Math.max(1, plan.paints.length);
    const tableData = new Float32Array(rows * 12);
    plan.paints.forEach((p, i) => {
      // A halo's texture is in the masks' array, after the clips.
      const tile = p.mode === MODE.halo ? plan.clips.length + p.tile : p.tile;
      tableData.set([p.color, p.mode, p.opacity, p.group, tile, p.clip, p.mask, p.emits ?? 0, ...p.params], i * 12);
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

    // Its plants.
    let plants: LandBuilt['plants'] = null;
    if (plan.plants.length > 0) {
      const rows = Math.ceil(plan.plants.length / PLANT_COLS);
      gl.activeTexture(gl.TEXTURE6);
      plants = { swayed: plan.plants.map((q) => this.swaying.add(q)), texels: new Float32Array(rows * PLANT_COLS * SWAY_TEXELS), tex: floatTexture(PLANT_COLS * 2, rows, null), next: 0 };
      bytes += plants.texels.byteLength;
    }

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

    // The shapes are drawn multisampled (msaaFor), then resolved into a texture of their box.
    let resolved: LandBuilt['resolved'] = null;
    if (shapes) {
      const tex = gl.createTexture()!;
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, shapesPx[0], shapesPx[1]);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const rfbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, rfbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      resolved = { fbo: rfbo, tex };
      bytes += shapesPx[0] * shapesPx[1] * 4;
    }

    const b: LandBuilt = {
      layers,
      own,
      bright: 1,
      brightened: false,
      plan,
      shapes,
      shapesPx,
      resolved,
      emits: plan.paints.some((q) => (q.emits ?? 0) > 0 && q.mode !== MODE.radial && q.mode !== MODE.halo),
      lights: null,
      feet: null,
      vao,
      buffer,
      table,
      palette,
      masks,
      tiles,
      opaqueCount: plan.opaque.length / 4,
      translucentCount: plan.translucent.length / 4,
      vars: null,
      paletteDirty: true,
      values: new Float32Array(MAX_GROUPS * 4),
      last: new Float32Array(MAX_GROUPS * 4).fill(-1),
      drawn: false,
      plants,
      bytes,
    };
    this.drawMasks(b, dpr);
    return b;
  }

  /** The particles: their boxes and times never change; colours come from the palette's slots. */
  private buildParticles(particles: Particle[], fall: number, width: number, height: number, dpr: number): ParticlesBuilt {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    const buffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    for (let a = 1; a <= 5; a++) {
      gl.enableVertexAttribArray(a);
      gl.vertexAttribPointer(a, 4, gl.FLOAT, false, PARTICLE_FLOATS * 4, (a - 1) * 16);
      gl.vertexAttribDivisor(a, 1);
    }
    gl.bindVertexArray(null);
    return { particles, fall, box: particlesBox(particles, fall, width, height, dpr), vao, buffer, data: new Float32Array(particles.length * PARTICLE_FLOATS), colors: '' };
  }

  /** Clips drawn into their masks; each haloed run's shapes drawn, blurred into its halo. */
  private drawMasks(b: LandBuilt, dpr: number) {
    const gl = this.gl;
    const { plan, shapes } = b;
    const total = plan.clips.length + plan.halos.length;
    if (!shapes || total === 0) return;
    const [w, h] = b.shapesPx;
    const samples = Math.min(LandRenderer.samples, maxSamples(gl));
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
        gl.uniform1i(this.land.u.u_windy!, 0);
        gl.uniform1i(this.land.u.u_pass!, 0);
        this.bindLandTextures(b);
        gl.bindVertexArray(haloVao);
        gl.drawArrays(gl.TRIANGLES, halo.first, halo.count);
        gl.uniform1i(this.land.u.u_solo!, 0);
        gl.disable(gl.BLEND);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, ms);
        gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, scratch[0]!.fbo);
        gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
        gl.useProgram(this.blur.program);
        gl.uniform1f(this.blur.u.u_sigma!, halo.sigma * dpr);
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

  private bindLandTextures(b: LandBuilt) {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, b.table);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, b.palette);
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, b.masks);
    gl.activeTexture(gl.TEXTURE3);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, b.tiles);
    gl.activeTexture(gl.TEXTURE6);
    gl.bindTexture(gl.TEXTURE_2D, b.plants?.tex ?? null);
  }

  /** The scene's colours (its CSS variables: --<slot>, --night): the palettes are uploaded again at the next frame. */
  setVars(vars: Record<string, string>) {
    if (vars === this.vars) return;
    this.vars = vars;
    for (const b of this.lands) if (b && !b.own) b.paletteDirty = true;
    if (this.particlesBuilt) this.particlesBuilt.colors = '';
    this.dirty = true;
  }

  private colorOf(vars: Record<string, string>, c: PaletteColor | string | null | undefined): [number, number, number, number] {
    if (!c) return [0, 0, 0, 0];
    if (typeof c === 'string') return parseColor(c.startsWith('--') ? vars[c] : c);
    return parseColor('slot' in c ? vars[`--${c.slot}`] : c.css);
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

  /** A layer's lights' texture, as big as its own (made the first time its lights are drawn). */
  private lightsOf(b: LandBuilt): { fbo: WebGLFramebuffer; tex: WebGLTexture } {
    if (b.lights) return b.lights;
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, b.shapesPx[0], b.shapesPx[1]);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const)
      gl.texParameteri(gl.TEXTURE_2D, k, v);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    b.bytes += b.shapesPx[0] * b.shapesPx[1] * 4;
    b.lights = { fbo, tex };
    return b.lights;
  }

  /**
   * Where a layer of land is drawn before it is resolved into its own texture: multisampled, with depth; one for all
   * of them (each drawn and resolved in turn), as big as the biggest (its corner is enough for a smaller one).
   */
  private msaaFor(w: number, h: number): WebGLFramebuffer {
    const gl = this.gl;
    const had = this.msaa;
    if (had && had.w >= w && had.h >= h) return had.fbo;
    if (had) this.freeMsaa();
    const size = { w: Math.max(w, had?.w ?? 0), h: Math.max(h, had?.h ?? 0) };
    const samples = Math.min(LandRenderer.samples, maxSamples(gl));
    const color = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, color);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.RGBA8, size.w, size.h);
    const depth = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, depth);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.DEPTH_COMPONENT24, size.w, size.h);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, color);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
    this.msaa = { fbo, color, depth, ...size, bytes: size.w * size.h * samples * 8 };
    return fbo;
  }

  private freeMsaa() {
    const m = this.msaa;
    this.msaa = null;
    if (!m) return;
    this.gl.deleteFramebuffer(m.fbo);
    this.gl.deleteRenderbuffer(m.color);
    this.gl.deleteRenderbuffer(m.depth);
  }

  /**
   * Draws a layer of land into its texture (`pass`: FS_LAND's u_pass), or its lights into theirs: the opaque shapes
   * front first, then the rest back first.
   */
  private renderLand(b: LandBuilt, pass = 0) {
    const gl = this.gl;
    if (!b.shapes || !b.resolved) return;
    const target = pass === 2 ? this.lightsOf(b) : b.resolved;
    const msaa = this.msaaFor(b.shapesPx[0], b.shapesPx[1]);
    gl.bindFramebuffer(gl.FRAMEBUFFER, msaa);
    gl.viewport(0, 0, b.shapesPx[0], b.shapesPx[1]);
    gl.colorMask(true, true, true, true);
    gl.depthMask(true);
    gl.clearColor(0, 0, 0, 0);
    gl.clearDepth(1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LESS);
    gl.useProgram(this.land.program);
    gl.uniform4f(this.land.u.u_box!, b.shapes.x, b.shapes.y, b.shapes.w, b.shapes.h);
    gl.uniform4f(this.land.u.u_maskBox!, b.shapes.x, b.shapes.y, b.shapes.w, b.shapes.h);
    gl.uniform1f(this.land.u.u_count!, b.plan.paints.length);
    gl.uniform1i(this.land.u.u_solo!, 0);
    gl.uniform1i(this.land.u.u_windy!, b.plants && !this.still ? 1 : 0);
    gl.uniform1i(this.land.u.u_pass!, pass);
    gl.uniform4fv(this.land.u.u_groups!, b.values.subarray(0, Math.max(4, b.plan.groups.length * 4)));
    this.bindLandTextures(b);
    gl.bindVertexArray(b.vao);
    gl.disable(gl.BLEND);
    if (b.opaqueCount) gl.drawArrays(gl.TRIANGLES, 0, b.opaqueCount);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    if (b.translucentCount) gl.drawArrays(gl.TRIANGLES, b.opaqueCount, b.translucentCount);
    gl.disable(gl.DEPTH_TEST);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, msaa);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, target.fbo);
    gl.blitFramebuffer(0, 0, b.shapesPx[0], b.shapesPx[1], 0, 0, b.shapesPx[0], b.shapesPx[1], gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindVertexArray(null);
  }

  /** Where the foot of each thing in a layer is, drawn as the layer is (in the same wind), its edges as they fall. */
  private renderFeet(b: LandBuilt) {
    const gl = this.gl;
    const [w, h] = b.shapesPx;
    if (!b.feet) {
      const tex = gl.createTexture()!;
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, w, h);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      const depth = gl.createRenderbuffer()!;
      gl.bindRenderbuffer(gl.RENDERBUFFER, depth);
      gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w, h);
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
      b.feet = { fbo, tex, depth };
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, b.feet.fbo);
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.clearDepth(1);
    gl.depthMask(true);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.useProgram(this.land.program);
    gl.uniform1i(this.land.u.u_pass!, 3);
    this.bindLandTextures(b);
    gl.bindVertexArray(b.vao);
    gl.drawArrays(gl.TRIANGLES, 0, b.opaqueCount + b.translucentCount);
    gl.disable(gl.DEPTH_TEST);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindVertexArray(null);
  }

  private freeFeet(b: LandBuilt) {
    if (!b.feet) return;
    this.gl.deleteFramebuffer(b.feet.fbo);
    this.gl.deleteTexture(b.feet.tex);
    this.gl.deleteRenderbuffer(b.feet.depth);
    b.feet = null;
  }

  /** Draws the frame if anything in it changed: the light, a moving run, the particles, the weather, the flicker. */
  draw(now: number) {
    if (this.lost) return;
    // Nothing until its programs are ready (each frame asks again), then what was asked for meanwhile.
    if (!this.compiled()) return;
    if (this.deferred) {
      const d = this.deferred;
      this.setItems(d.items, d.width, d.height, d.dpr);
    }
    const gl = this.gl;
    // In the scene's one canvas: the lights' texture, for the bloom (lib/glBloom.ts).
    const lights = this.surface.lights?.() ?? null;
    const bloom = !!lights;
    const t = (now - this.start) / 1000;
    const night = this.night;
    let dirty = this.dirty;
    this.dirty = false;
    if (this.partsSeen !== partsChanged) {
      this.partsSeen = partsChanged;
      dirty = true;
    }
    // A tile loaded, or a plume's or a spring's program compiled: the passes left out for it drawn now.
    if (this.passes.lateReady() || this.passes.ready) {
      this.passes.ready = false;
      dirty = true;
    }
    // The plants in the wind (lib/sway.ts), moved when those of a layer are due.
    const sways = !this.still && !partsOff.has('sway');
    if (sways && this.lands.some((b) => b?.plants && now >= b.plants.next)) this.swaying.step(now, this.clock, this.wind);
    // The gate's light: what it falls on, drawn again as it moves (its soft patches twice as slowly as the rest).
    const spill = this.spill;
    const litLands = new Set(spill ? this.items.flatMap((item, i) => (item.kind === 'land' && item.spill && this.lands[i] ? [this.lands[i]] : [])) : []);
    const stands = new Set(spill ? this.items.flatMap((item, i) => (item.kind === 'land' && item.spill?.on === 'things' && this.lands[i] ? [this.lands[i]] : [])) : []);
    const spills = !!spill && (litLands.size > 0 || this.items.some((i) => i.kind === 'pass' && i.pass.kind === 'spill'));
    if (spill !== this.spilled || (spills && !this.still && now - this.spilledAt >= SPILL_EVERY && spillMoves(spill, this.flicker?.current ?? 1))) {
      dirty = true;
      this.spilledAt = now;
      this.spilled = spill;
    }
    // Each layer of land drawn again into its texture when its light or a motion in it changed.
    for (const b of this.lands) {
      if (!b) continue;
      const { plan } = b;
      let changed = !b.drawn || (stands.has(b) && !b.feet);
      if (b.feet && !stands.has(b)) this.freeFeet(b);
      // (Drawn brighter while the gate lights it: in a dark night's few shades its own colours would be lost.)
      const brightens = litLands.has(b) && !b.emits;
      if (brightens !== b.brightened) b.paletteDirty = true;
      if (b.paletteDirty) {
        b.paletteDirty = false;
        b.brightened = brightens;
        const vars = b.vars ?? this.vars;
        const data = new Float32Array(Math.max(1, plan.colors.length) * 4);
        const colors = plan.colors.map((c) => this.colorOf(vars, c));
        b.bright = brightens ? brighter(colors) : 1;
        colors.forEach(([r, g, bl, a], i) => data.set([r * b.bright, g * b.bright, bl * b.bright, a], i * 4));
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, b.palette);
        gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, Math.max(1, plan.colors.length), 1, gl.RGBA, gl.FLOAT, data);
        changed = true;
      }
      // Its plants: drawn again once they have visibly moved.
      const grown = b.plants;
      if (grown && sways && now >= grown.next) {
        const pace = this.swaying.pace(grown.swayed);
        grown.next = now + Math.min(SWAY_WAIT, (1000 * SWAY_PX) / Math.max(0.001, pace * this.scene.dpr));
        this.swaying.write(grown.swayed, grown.texels);
        gl.activeTexture(gl.TEXTURE6);
        gl.bindTexture(gl.TEXTURE_2D, grown.tex);
        gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, PLANT_COLS * 2, grown.texels.length / (PLANT_COLS * SWAY_TEXELS), gl.RGBA, gl.FLOAT, grown.texels);
        // (In still air, once they have come to rest, they stay as they were drawn.)
        if (pace * this.scene.dpr > 0.4) changed = true;
      }
      plan.groups.forEach((g, i) => {
        const [o, dx] = groupAt(g, t, night, g.lum ? this.lumNow(g.lum, now) : 1, this.still);
        b.values[i * 4] = g.cap ? Math.min(1, 12 * this.snow) : o;
        b.values[i * 4 + 1] = dx;
        b.values[i * 4 + 2] = g.cap ? this.snow : 0;
      });
      const n = plan.groups.length * 4;
      for (let i = 0; i < n; i++) {
        if (b.values[i] !== b.last[i]) {
          changed = true;
          b.last.set(b.values.subarray(0, n));
          break;
        }
      }
      if (changed) {
        // In the scene's one canvas its lights bloom (lib/glBloom.ts): drawn without the glows drawn by hand, and
        // its lights drawn too.
        this.renderLand(b, bloom ? 1 : 0);
        if (bloom && b.emits) this.renderLand(b, 2);
        if (stands.has(b)) this.renderFeet(b);
        b.drawn = true;
        dirty = true;
      }
    }
    const flickering = this.items.some((i) => (i.kind === 'pass' && i.pass.kind === 'fill' && i.pass.flicker) || (i.kind === 'pass' && i.pass.kind === 'spill' && this.still));
    const flicker = this.flicker?.current ?? 1;
    if (flickering && flicker !== this.lastFlicker) dirty = true;
    this.lastFlicker = flicker;
    const p = this.particlesBuilt;
    if (p && p.colors === '') this.particleColorsFor(p);
    // Fireflies alone, by day: nothing to draw (they shine by the night).
    const particlesMove = !!p && p.particles.length > 0 && !this.still && (night >= 0.02 || p.particles.some((q) => q.kind !== 'firefly'));
    const passes = this.items.filter((i): i is Extract<SceneItem, { kind: 'pass' }> => i.kind === 'pass' && shownItem(i)).map((i) => i.pass);
    const moving = particlesMove || this.passes.moving(passes, this.still);
    // What hangs among the ranges drifts slowly: drawn again once it has visibly moved.
    const drifted = !this.still && now - this.drawnAt >= amongPace(passes);
    // The near ground's water mirrors what lies behind this layer (lib/glCompositor.ts): drawn again as that changes or
    // as the wind ruffles it.
    const water = passes.find((q): q is Water | SeaPass => q.kind === 'water' || q.kind === 'sea');
    const mirror = water || this.mirrored >= 0 ? (this.surface.mirror?.() ?? null) : null;
    if (mirror) mirror.used = !!water;
    if (!water) this.mirrored = -1;
    const ripples = !!water && now - this.drawnAt >= (water.kind === 'sea' ? SEA_EVERY : WATER_EVERY) && ((mirror && mirror.version !== this.mirrored) || ((water.kind === 'sea' || water.wind > 0.05) && water.ice < 1 && !this.still));
    if (!dirty && !moving && !this.drewMoving && !drifted && !ripples) return;
    if (water) this.mirrored = mirror?.version ?? 0;
    this.drewMoving = moving;
    this.drawnAt = now;
    this.passes.carry(passes, t, this.still, this.picked, this.rushed);

    this.surface.bind();
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    const frame: PassFrame = { box: this.box, dpr: this.scene.dpr, t, vars: this.vars, flicker, still: this.still, gust: this.still ? 1 : this.gust, gusts: this.gusts, mirror, clock: this.clock, spill, target: { fbo: this.surface.fbo, width: this.surface.width, height: this.surface.height } };
    // A group: drawn into its target, laid on the canvas when the next item isn't of it.
    let open: Cast | null = null;
    const close = () => {
      if (!open || !this.groupTarget) return;
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.surface.fbo);
      frame.target = { fbo: this.surface.fbo, width: this.surface.width, height: this.surface.height };
      this.passes.drawTexture(this.groupTarget.tex, this.box, frame);
      open = null;
    };
    this.items.forEach((item, i) => {
      if (!shownItem(item)) return;
      if (item.cast && !item.cast.fade && partsOff.has('cast')) return;
      if (open && item.cast?.id !== open.id) close();
      if (item.cast && !open) {
        open = item.cast;
        frame.target = { fbo: this.groupFbo(), width: this.surface.width, height: this.surface.height };
        gl.bindFramebuffer(gl.FRAMEBUFFER, frame.target.fbo);
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
      }
      if (item.kind === 'land') {
        const b = this.lands[i];
        if (!b?.resolved || !b.shapes) return;
        this.passes.drawTexture(b.resolved.tex, b.shapes, frame, { ...(item.weight === undefined ? {} : { opacity: item.weight, add: true }), bright: b.bright });
        if (item.spill && spill) this.passes.spillOn(b.resolved.tex, b.shapes, frame, item.spill, spill.ambient.map((a) => 1 / (Math.max(0.0035, a) * b.bright)) as [number, number, number], b.feet?.tex ?? null, item.weight ?? 1);
        frame.land = { tex: b.resolved.tex, box: b.shapes };
      } else if (item.kind === 'particles') {
        if (!p || !particlesMove) return;
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
        gl.useProgram(this.particle.program);
        gl.uniform4f(this.particle.u.u_box!, this.box.x, this.box.y, this.box.w, this.box.h);
        gl.uniform1f(this.particle.u.u_dpr!, this.scene.dpr);
        gl.uniform1f(this.particle.u.u_fall!, p.fall);
        gl.uniform1f(this.particle.u.u_time!, t);
        gl.uniform1f(this.particle.u.u_night!, night);
        gl.bindVertexArray(p.vao);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, p.particles.length);
      } else this.passes.draw(item.pass, frame);
    });
    close();
    // The lights of the layers that have any, in their order, into the lights' texture (the bloom).
    if (lights) {
      lights.bind();
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      let lit = false;
      this.items.forEach((item, i) => {
        // (What hangs in front of a light hides it here too.)
        if (lit && item.kind === 'pass' && item.pass.kind === 'among' && shownItem(item)) this.passes.draw(item.pass, { ...frame, hides: true });
        if (item.kind !== 'land' || !shownItem(item) || item.cast) return;
        const b = this.lands[i];
        if (!b?.emits || !b.lights || !b.shapes) return;
        this.passes.drawTexture(b.lights.tex, b.shapes, frame);
        lit = true;
      });
      lights.lit = lit;
      lights.weight = LAND_BLOOM;
    }
    gl.bindVertexArray(null);
  }

  /** The groups' target, as big as the canvas (made again when the canvas changes size). */
  private groupFbo(): WebGLFramebuffer {
    const gl = this.gl;
    const w = this.surface.width;
    const h = this.surface.height;
    const t = this.groupTarget;
    if (t && t.w === w && t.h === h) return t.fbo;
    if (t) {
      gl.deleteFramebuffer(t.fbo);
      gl.deleteTexture(t.tex);
    }
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, w, h);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    this.groupTarget = { fbo, tex, w, h };
    return fbo;
  }

  /** The particles' data, their colours from the slots now (uploaded only when those change). */
  private particleColorsFor(b: ParticlesBuilt) {
    const slots = ['--ember', '--spore', '--firefly'].map((s) => this.vars[s] ?? '').join('|');
    if (slots === b.colors) return;
    b.colors = slots;
    const data = b.data;
    b.particles.forEach((p, i) => {
      const look = PARTICLE_LOOK[p.kind];
      const c = look.color ? parseColor(look.color) : p.kind === 'firefly' && p.firefly ? parseColor(p.firefly.color) : p.color ? parseColor(p.color) : this.colorOf(this.vars, look.slot);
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
    gl.bindBuffer(gl.ARRAY_BUFFER, b.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
  }

  /** What the graphics card holds for this scene, bytes (estimated: the canvas, buffers, textures). */
  memory(): number {
    let bytes = this.surface.width * this.surface.height * 8 + this.passes.memory() + (this.msaa?.bytes ?? 0);
    for (const b of this.lands) if (b) bytes += b.bytes;
    return bytes;
  }

  private freeLand(b: LandBuilt) {
    const gl = this.gl;
    this.freeFeet(b);
    for (const t of [b.table, b.palette, b.masks, b.tiles, ...(b.plants ? [b.plants.tex] : [])]) gl.deleteTexture(t);
    for (const t of [b.resolved, b.lights]) {
      if (!t) continue;
      gl.deleteFramebuffer(t.fbo);
      gl.deleteTexture(t.tex);
    }
    gl.deleteBuffer(b.buffer);
    gl.deleteVertexArray(b.vao);
  }

  private freeParticles() {
    const p = this.particlesBuilt;
    if (!p) return;
    this.gl.deleteBuffer(p.buffer);
    this.gl.deleteVertexArray(p.vao);
    this.particlesBuilt = null;
  }

  dispose() {
    if (!this.lost) {
      for (const b of this.lands) if (b) this.freeLand(b);
      this.freeMsaa();
      this.freeParticles();
      this.passes.dispose();
      if (this.groupTarget) {
        this.gl.deleteFramebuffer(this.groupTarget.fbo);
        this.gl.deleteTexture(this.groupTarget.tex);
      }
    }
    this.lands = [];
    canvasOf(this.surface)?.removeEventListener('webglcontextlost', this.onLost);
    canvasOf(this.surface)?.removeEventListener('webglcontextrestored', this.onRestored);
    releaseSurface(this.surface);
  }
}
