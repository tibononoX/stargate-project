// The sky's cloud decks on the graphics card (weather plan, phase 3; lib/skyDecks.ts says what they are). One
// fragment shader over the sky: each pixel's line of sight (the inverse of lib/skyProjection.ts) meets each deck's
// plane; there a noise field (gradient noise, a few octaves, slowly changing) is cut at the deck's cover. Its detail
// fades where a pixel spans more than a cell (towards the horizon, by perspective), the field then going to its mean
// (a far deck a translucent band at its cover); the far air's colour veils it. Drawn in the art's few flat tones with
// soft edges: the thin edges lit, the body, the shaded base, the dark core of a thick deck; the sun's side brighter;
// the undersides in the sunset's colour. The low deck is nearest, then the mid, then the high one. Drawn at half the
// screen's resolution (the clouds are soft), a picture each time they have moved a pixel, as they will be when the next
// is due; on the game clock's beat each fades into the next, so they move and change smoothly (the owner's request,
// 2026-12-06: they went in steps), with numbers that follow the weather's gently (lib/glide.ts).
// The clouds that rise (cumulus, congestus, cumulonimbus with its anvil) are sprites (lib/heaps.ts places them; the
// owner's request, 2026-12-05: varied heaped shapes with a cloudy feel), each one's shape made from its seed in a
// second program, drawn far to near between two passes of the decks: behind them the mid and high decks, the lenses
// (cut from smooth discs, lib/cloudCells.ts), the halo and a scattered low deck; in front of them the low deck as it
// closes (it lies at their bases) and the overcast's veil.
import { LAMPS_GLSL, type CloudLamp } from './cloudLamps.ts';
import type { SkyLook } from './atmosphere.ts';
import { GRID, LENS_PAST, LENS_SIZE, lensCells } from './cloudCells.ts';
import { HEAP_FLOATS, heapSprites } from './heaps.ts';
import { Glide } from './glide.ts';
import { Carried, rushMost, type Rush } from './rush.ts';
import { requestProgram, ZERO_GLSL, type ProgramRef } from './glProgram.ts';
import { parseColor } from './glPath.ts';
import { FAR_AIR, deckSpeed, fadeMs, pictureMs, type Deck, type Decks } from './skyDecks.ts';
import { ACROSS, UP } from './skyProjection.ts';
import { canvasOf, releaseSurface, surfaceFor, type Surface } from './glSurface.ts';

/**
 * A crystal world's lenses iridescent (the plan's "iridescent altocumulus on crystal worlds"): sunlight diffracted
 * by droplets or crystals all of one size, so its colours go by the angle from the sun, in bands round it some
 * degrees apart (as in a corona and in real iridescent clouds), pale, on a lens's thin edges, within some 35° of the
 * sun and only while the sun lights the lens (degrees: `far` none, `full` all of it, none in the sun's glare inside
 * `glare`, all from `clear`; a band every `band`; the lens's thickness shifts them a little, `thick` of a band from
 * its edge to its middle). Not by its thickness alone: nine bands over it drew rainbow rings and speckles across the
 * whole lens (2026-12-06, the owner's no-go: marbling).
 */
export const IRIS = { far: 38, full: 22, glare: 3, clear: 7, band: 7, thick: 0.1, amount: 0.5 };

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/**
 * How much of a lens shows its colours (0 to IRIS.amount) and where in the bands it is (cycles), `deg` from the sun,
 * at `thickness` (0 its edge, 1 its middle), with `sun` of the sun's light on it (0 to 1). As the shader has it.
 */
export function iridescence(deg: number, thickness: number, sun: number): { amount: number; phase: number } {
  const near = (1 - smooth(IRIS.full, IRIS.far, deg)) * smooth(IRIS.glare, IRIS.clear, deg);
  const thin = 1 - smooth(0.15, 0.6, thickness);
  return { amount: near * thin * Math.min(1, Math.max(0, sun)) * IRIS.amount, phase: deg / IRIS.band + IRIS.thick * thickness };
}

// The air between the eye and a cloud, and the planet's shadow on the clouds (lib/skyDecks.ts Air, airThrough): the far
// clouds fade into the far air, by its thickness, fog, dust and ash (the owner's request, 2026-12-05); a cloud keeps
// the sun after the ground has lost it, its top after its base, one towards the sunset after one away from it.
const AIR_GLSL = `
// a = the gas's dimming at the ground (per km), its scale height (km), the dust's, its; b = the weather's, its depth,
// the planet's radius (km), -.
uniform vec4 u_airA;
uniform vec4 u_airB;
// The share of a cloud's light that reaches the eye from d km away, h km up: along its slant path, through thinner air
// the higher it is.
float through(float d, float h) {
  h = max(h, 0.01);
  vec3 k = vec3(u_airA.x, u_airA.z, u_airB.x);
  vec3 s = max(vec3(u_airA.y, u_airA.w, u_airB.y), vec3(1e-3));
  vec3 part = k * s * (1.0 - exp(-h / s)) / h;
  return exp(-d * (part.x + part.y + part.z) * ${FAR_AIR.toFixed(3)});
}
// The sun's way along the ground (towards where it stands).
vec2 sunFlat() {
  float l = length(u_sun.xz);
  return l > 1e-3 ? u_sun.xz / l : vec2(0.0, 1.0);
}
// How much of the sun's light reaches a point h km up that lies ahead km towards the sun (along the ground), and how
// much of the sunset's colour it takes: none in the planet's shadow, which rises as the sun sinks below that point's
// horizon; the low sun's colour within a few degrees of it.
vec2 sunOn(float h, float ahead) {
  float alt = asin(clamp(u_sun.y, -1.0, 1.0)) + ahead / max(u_airB.z, 1.0);
  float x = min(-alt, 1.5);
  float s = sin(0.5 * x);
  float shadow = alt >= 0.0 ? 0.0 : u_airB.z * 2.0 * s * s / cos(x);
  float lit = smoothstep(shadow - 0.1, shadow + 0.4, h);
  return vec2(lit, lit * (1.0 - clamp((degrees(alt) - 2.0) / 10.0, 0.0, 1.0)));
}`;

const VS = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
out vec2 v_pos;
void main() {
  v_pos = u_box.xy + a_unit * u_box.zw;
  gl_Position = vec4(a_unit.x * 2.0 - 1.0, 1.0 - a_unit.y * 2.0, 0.0, 1.0);
}`;

const FS = `#version 300 es
precision highp float;
in vec2 v_pos;
${ZERO_GLSL}
// The view (its width, the horizon's height), the projection's ACROSS and UP.
uniform vec4 u_view;
// 1 ahead, -1 behind the gate's view.
uniform float u_face;
// Per deck (low, mid, high): a = height, cover, cell, stretch; b = lumps, soft, dark, opacity;
// c = the wind's offset now (km, along its plane), its direction (cos, sin); d = ragged, -, evolution, pouches.
uniform vec4 u_a[3];
uniform vec4 u_b[3];
uniform vec4 u_c[3];
uniform vec4 u_d[3];
uniform vec3 u_lit;
uniform vec3 u_body;
uniform vec3 u_shade;
uniform vec3 u_haze;
uniform vec3 u_sunset;
// The sun's direction (right, up, ahead) and how much it shows (0 set or hidden); the halo.
uniform vec4 u_sun;
uniform float u_halo;
// The overcast's veil over the decks (premultiplied): the light's share of the grey.
uniform vec4 u_veil;
// The lenses' field (lib/cloudCells.ts lensCells).
uniform sampler2D u_lenses;
// Which decks this pass draws: 0 those behind the clouds that rise (the mid and high decks, the lenses, the halo, a
// scattered low deck), 1 those in front of them (the low deck as it closes) and the overcast's veil over everything.
uniform int u_pass;
// The lenses: a = height, cell, share, thickness; b = the field's offset (km), iridescence, -.
uniform vec4 u_lna;
uniform vec4 u_lnb;
// The high deck tinted amber (a Titan's haze).
uniform float u_amber;
out vec4 o;
${AIR_GLSL}

const float GRID = ${GRID.toFixed(1)};
const float LENS = ${LENS_SIZE.toFixed(1)};
// As far as the lenses are looked for (km): beyond, the far air has them.
const float FAR = 150.0;

vec3 hash3(vec3 p) {
  p = fract(p * vec3(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yxz + 33.33);
  return -1.0 + 2.0 * fract((p.xxy + p.yxx) * p.zyx);
}
float gnoise(vec3 x) {
  vec3 i = floor(x);
  vec3 f = fract(x);
  vec3 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  float a = dot(hash3(i), f);
  float b = dot(hash3(i + vec3(1.0, 0.0, 0.0)), f - vec3(1.0, 0.0, 0.0));
  float c = dot(hash3(i + vec3(0.0, 1.0, 0.0)), f - vec3(0.0, 1.0, 0.0));
  float d = dot(hash3(i + vec3(1.0, 1.0, 0.0)), f - vec3(1.0, 1.0, 0.0));
  float e = dot(hash3(i + vec3(0.0, 0.0, 1.0)), f - vec3(0.0, 0.0, 1.0));
  float g = dot(hash3(i + vec3(1.0, 0.0, 1.0)), f - vec3(1.0, 0.0, 1.0));
  float h = dot(hash3(i + vec3(0.0, 1.0, 1.0)), f - vec3(0.0, 1.0, 1.0));
  float k = dot(hash3(i + vec3(1.0, 1.0, 1.0)), f - vec3(1.0, 1.0, 1.0));
  return mix(mix(mix(a, b, u.x), mix(c, d, u.x), u.y), mix(mix(e, g, u.x), mix(h, k, u.x), u.y), u.z);
}

// The field at q (in cells), its octaves faded where a pixel spans them (fw: a pixel's size in cells); and how much
// of its variation is left (1 near, 0 where all of it is finer than a pixel).
vec2 field(vec3 q, float fw) {
  float sum = 0.0;
  float amp = 0.5;
  float kept = 0.0;
  float total = 0.0;
  for (int i = 0; i < 5 + u_zero; i++) {
    float keep = 1.0 - smoothstep(0.25, 0.7, fw);
    sum += amp * gnoise(q) * keep;
    kept += amp * amp * keep;
    total += amp * amp;
    q = q * 2.03 + vec3(17.1, 3.7, 0.0);
    q.z *= 0.5;
    fw *= 2.03;
    amp *= 0.5;
  }
  return vec2(0.5 + 1.1 * sum, sqrt(kept / total));
}

// The pouches hanging under a storm's anvil (mammatus) at p (in pouches): how low they hang there (0 between them, 1 the
// bottom of one) and which way their side faces. Round, each its own size and place, melting into each other (no
// straight creases: cells cut at their edges looked like cobblestones), a little longer along the wind.
vec3 pouch(vec2 p) {
  p.x *= 0.8;
  p += 0.45 * vec2(gnoise(vec3(p * 0.8, 1.7)), gnoise(vec3(p * 0.8, 8.3)));
  vec2 i = floor(p);
  vec2 f = p - i;
  float sum = 0.0;
  vec2 away = vec2(0.0);
  for (int y = -1; y <= 1; y++)
    for (int x = -1; x <= 1; x++) {
      vec2 c = vec2(float(x), float(y));
      vec3 h = hash3(vec3(i + c, 5.0)) * 0.5 + 0.5;
      vec2 r = (f - c - 0.12 - 0.76 * h.xy) / (0.5 + 0.75 * h.z);
      float near = exp(-5.5 * dot(r, r));
      sum += near;
      away += near * r;
    }
  return vec3(smoothstep(0.06, 0.85, sum), away / max(sum, 0.02));
}

// Where the field is cut for a cover (it spreads about 0.5 +- 0.2): none at 0, all of it at 1.
float threshold(float cover) {
  return mix(0.82, 0.18, cover) - smoothstep(0.9, 1.0, cover) * 0.6;
}

// How much taller things in the sky are drawn than they are: as much as the projection flattens them.
float tallness() {
  return clamp((u_view.x * u_view.z) / (u_view.y * u_view.w), 1.0, 3.0);
}

// The art's flat tones on a cloud lit from the sun's side: its lit side, its body, its shaded side and base, a storm's
// dark core; its underside in the sunset's colour; the far air over it (tr: the share of its light through it).
vec3 tones(float lam, float base, float dark, float sunShows, float sunset, float tr, float toSun) {
  vec3 col = mix(u_body, u_lit, smoothstep(0.22, 0.4, lam) * sunShows);
  float shaded = max(base, smoothstep(-0.02, -0.25, lam));
  col = mix(col, u_shade, shaded * (0.55 + 0.45 * dark));
  col = mix(col, u_shade * 0.78, base * dark * 0.7);
  col = mix(col, u_sunset * 0.9, sunset * max(base, 0.35) * 0.8);
  col += u_lit * pow(max(0.0, toSun), 12.0) * sunShows * 0.35;
  return mix(u_haze, col, max(tr, 0.08));
}

// The night's lights behind the clouds here.
vec3 g_lamps = vec3(0.0);
${LAMPS_GLSL}

// The lenses, standing still: smooth, thickest at their middle, longer across than deep. And how high the line of sight
// meets them (km; 1e9: not at all).
// How far the line of sight at distance t is into a lens (km; negative: outside it), and the field there.
// A lens's half thickness where the field reads c (km).
float lensHalf(vec4 c, float share, float th) {
  float present = 1.0 - smoothstep(share - 0.004, share + 0.004, c.g);
  return present * th * pow(c.r, 0.8);
}
float lensPen(vec3 dir, float t, float pixA, float tile, float share, float h0, float th, out vec4 c) {
  vec3 p = dir * t;
  vec2 xz = (p.xz + u_lnb.xy) * vec2(1.0, 2.6);
  float lod = log2(max(1.0, t * pixA * LENS / tile));
  c = textureLod(u_lenses, xz / tile, lod);
  // Its thickness there, from how far from its middle it is (lib/cloudCells.ts lensThickness).
  float off = c.r * ${LENS_PAST.toFixed(3)};
  c.r = pow(max(0.0, 1.0 - off * off), 0.6);
  float lensTop = lensHalf(c, share, th);
  return lensTop > 1e-4 ? lensTop - abs(p.y - h0) : -1e3;
}

vec4 lensed(vec3 dir, float pixA, float toSun, out float at) {
  at = 1e9;
  float share = u_lna.z;
  if (share < 0.001 || dir.y < 0.004) return vec4(0.0);
  float h0 = u_lna.x;
  float th = u_lna.w * tallness();
  float t0 = (h0 - th) / dir.y;
  if (t0 > FAR) return vec4(0.0);
  float t1 = min((h0 + th) / dir.y, FAR);
  float tile = GRID * u_lna.y;
  float dt = (t1 - t0) / 16.0;
  float best = -1e9;
  float bt = t0;
  vec4 bc = vec4(0.0);
  bool hit = false;
  for (int i = 0; i < 16; i++) {
    float t = t0 + (float(i) + 0.5) * dt;
    vec4 c;
    float pen = lensPen(dir, t, pixA, tile, share, h0, th, c);
    if (pen > best) {
      best = pen;
      bt = t;
      bc = c;
    }
    if (pen > 0.0) {
      hit = true;
      break;
    }
  }
  // Nowhere near one.
  if (best < -th) return vec4(0.0);
  // Its surface found between the samples (else its outline and its shading come in steps): where the line of sight
  // goes in, or, passing by, the nearest it comes. Passing by between two samples that both missed, it may still go
  // through a thin part they stepped over: then in after all, its way in found as any other's (two ways of finding
  // it, two shadings, rings where the samples began or ceased to catch it: a marbled lens, the owner's no-go).
  vec4 c;
  float lo = max(t0, bt - dt);
  float hi = bt;
  if (!hit) {
    float a = lo;
    float b = min(t1, bt + dt);
    for (int i = 0; i < 5; i++) {
      float m1 = mix(a, b, 0.3333);
      float m2 = mix(a, b, 0.6667);
      if (lensPen(dir, m1, pixA, tile, share, h0, th, c) > lensPen(dir, m2, pixA, tile, share, h0, th, c)) b = m2;
      else a = m1;
    }
    float near = 0.5 * (a + b);
    best = lensPen(dir, near, pixA, tile, share, h0, th, bc);
    bt = near;
    if (best > 0.0) {
      hit = true;
      hi = near;
    }
  }
  if (hit) {
    // Seen from the ground it goes in from below: through the lens's underside, as deep as the lens is thick there
    // (its rim alone fades, however the samples fell).
    for (int i = 0; i < 6; i++) {
      float m = 0.5 * (lo + hi);
      if (lensPen(dir, m, pixA, tile, share, h0, th, c) > 0.0) hi = m;
      else lo = m;
    }
    bt = hi;
    lensPen(dir, bt, pixA, tile, share, h0, th, bc);
    best = max(best, lensHalf(bc, share, th));
  }
  float edge = max(bt * pixA * 1.5, 0.005);
  float alpha = smoothstep(-edge, edge, best);
  if (alpha < 0.002) return vec4(0.0);
  at = h0;
  float y = dir.y * bt - h0;
  vec2 sl = sunOn(h0, dot(dir.xz * bt, sunFlat()));
  float tr = through(bt, h0);
  // (Seen from below, its thin rim is lit through, its thick middle in its own shade.)
  float deep = smoothstep(0.1, 0.7, bc.r);
  vec3 col = tones(y > 0.0 ? 0.5 : mix(0.4, -0.3, deep), smoothstep(0.0, -0.6 * th, y) * deep, 0.0, u_sun.w * sl.x, sl.y, tr, toSun);
  col += g_lamps * letsThrough(1.0 - deep) * tr;
  // A crystal world's: its thin edges near the sun in pale colours, in bands round the sun (IRIS, iridescence).
  if (u_lnb.z > 0.5) {
    float deg = degrees(acos(clamp(toSun, -1.0, 1.0)));
    float near = (1.0 - smoothstep(${IRIS.full.toFixed(1)}, ${IRIS.far.toFixed(1)}, deg)) * smoothstep(${IRIS.glare.toFixed(1)}, ${IRIS.clear.toFixed(1)}, deg);
    float thin = 1.0 - smoothstep(0.15, 0.6, bc.r);
    float amount = near * thin * clamp(u_sun.w * sl.x, 0.0, 1.0) * ${IRIS.amount.toFixed(3)};
    float phase = deg / ${IRIS.band.toFixed(2)} + ${IRIS.thick.toFixed(3)} * bc.r;
    vec3 iris = 0.5 + 0.5 * cos(6.2832 * (phase + vec3(0.0, 0.33, 0.67)));
    col = mix(col, col * (0.75 + 0.5 * iris), amount);
  }
  alpha *= mix(0.75, 1.0, tr) * mix(0.62, 1.0, smoothstep(0.0, 0.6, bc.r));
  return vec4(col * alpha, alpha);
}

void main() {
  float vw = u_view.x;
  float horizon = u_view.y;
  float X = (v_pos.x - vw * 0.5) / (vw * u_view.z);
  float Y = (horizon - v_pos.y) / (horizon * u_view.w);
  float r2 = X * X + Y * Y;
  vec3 dir = vec3(2.0 * X, 2.0 * Y, 1.0 - r2) / (1.0 + r2);
  dir.xz *= u_face;
  // How far a pixel spans on a plane a kilometre up (km, across and down the screen): taken here, as in the decks'
  // loop, which leaves some out (continue), Windows takes every derivative as 0 (the far clouds broke into specks).
  vec2 ground = dir.xz / max(dir.y, 1e-4);
  vec2 spanX = dFdx(ground);
  vec2 spanY = dFdy(ground);
  // A pixel's width, as an angle (before anything is left out: derivatives need every pixel). In the test below too,
  // though never that wide: the lenses alone use it, and Windows' compiler took its derivative inside their branch,
  // beside pixels that don't run it (lenses drawn near the horizon where there were none).
  float pixA = max(length(fwidth(dir)), 1e-5);
  if (min(dir.y, 10.0 - pixA) <= 0.0005) discard;
  float toSun = dot(dir, u_sun.xyz);
  g_lamps = lampsAt(v_pos);
  vec4 acc = vec4(0.0);
  // The lenses, between the low deck and the mid one: worked out here, laid in there (inside the decks' loop, theirs
  // made the shader's compile half as long again).
  vec4 lens = vec4(0.0);
  if (u_pass == 0) {
    float lensAt;
    lens = lensed(dir, pixA, toSun, lensAt);
  }
  for (int i = 0; i < 3 + u_zero; i++) {
    // Drawn in two passes, the clouds that rise between them: the mid and high decks behind them; the low deck, at
    // their bases, behind them while it is a few scattered bits (in front, they read as smudges on the heaps), in
    // front as it closes into an overcast (which hides them).
    if (u_pass == 1 && i != 0) continue;
    float front = smoothstep(0.45, 0.85, u_a[0].y);
    float part = i == 0 ? (u_pass == 1 ? front : 1.0 - front) : 1.0;
    if (part < 0.003) continue;
    if (i == 1 && acc.a < 0.995) acc += (1.0 - acc.a) * lens;
    vec4 a = u_a[i];
    vec4 b = u_b[i];
    vec4 c = u_c[i];
    vec4 d = u_d[i];
    float cover = a.y;
    if (cover < 0.005 || acc.a > 0.995) continue;
    float t = a.x / dir.y;
    // Its light through the air between; the sun on it where it is (the planet's shadow rising at dusk).
    float tr = through(t, a.x);
    vec2 sl = sunOn(a.x, dot(dir.xz * t, sunFlat()));
    vec2 p = dir.xz * t + c.xy;
    // Into the wind's frame, longer along it (rolls, streaks), in cells.
    vec2 w = vec2(dot(p, c.zw), dot(p, vec2(-c.w, c.z)));
    vec3 q = vec3(w.x / (a.w * a.z), w.y / a.z, d.z);
    // A pixel's size in the field: its span on this deck's plane, in the wind's frame and the cells.
    vec2 cells = vec2(1.0 / (a.w * a.z), 1.0 / a.z);
    vec2 sx = a.x * spanX;
    vec2 sy = a.x * spanY;
    vec2 size = abs(vec2(dot(sx, c.zw), dot(sx, vec2(-c.w, c.z))) * cells) + abs(vec2(dot(sy, c.zw), dot(sy, vec2(-c.w, c.z))) * cells);
    float fw = max(length(size), 1e-4);
    vec2 f = field(q, fw);
    // Broad darker and lighter patches across a ceiling; a thin cover in groups there, the sky clear between (cut evenly
    // from the field it was torn scraps strewn all over).
    float blotch = gnoise(vec3(q.xy * (i == 1 ? 0.085 : 0.23), d.z * 0.5 + 9.0));
    float there = f.x + 0.42 * (1.0 - smoothstep(0.15, 0.6, cover)) * blotch;
    float thr = threshold(cover);
    float soft = b.y;
    // Detail lost to distance: the field's own variation gone, the cloud its mean (the cover) there.
    float near = smoothstep(0.15, 0.6, f.y);
    float dens = mix(cover, smoothstep(thr - soft, thr + soft, there), near);
    if (dens < 0.003) continue;
    // Tones on the cells' own pattern, even where the deck is whole (cut no lower than a broken deck's): thin lit
    // edges (where whole, the paler seams between the cells), the body, the thick base, the dark core.
    float whole = smoothstep(0.75, 1.0, cover);
    float tt = max(thr, 0.36);
    float body = smoothstep(tt + 0.02, tt + 0.08, f.x);
    float thick = smoothstep(tt + 0.12, tt + 0.2, f.x);
    float core = smoothstep(tt + 0.24, tt + 0.34, f.x);
    // Smooth decks (altostratus, a veil) keep little of their cells; far ones none (their mean).
    float shows = b.x * near;
    body = mix(0.85, body, shows);
    thick = mix(0.35 + 0.25 * whole, thick, shows);
    core = mix(0.15 * whole, core, shows);
    // (A storm's anvil is thick all over: no sun through it.)
    thick = mix(thick, 0.9, d.w);
    vec3 col = mix(mix(mix(u_body, u_lit, sl.x), u_body, 0.4 * whole), u_body, body);
    col = mix(col, u_shade, thick * b.z);
    col = mix(col, u_shade * 0.78, core * b.z * 0.8);
    col *= 1.0 + 0.12 * blotch;
    // A rain deck's base: ragged, darker fragments of scud.
    if (d.x > 0.01) {
      float scud = smoothstep(0.55, 0.75, 0.5 + 0.9 * gnoise(vec3(q.xy * 3.1, d.z * 2.0 + 4.0)));
      col = mix(col, u_shade * 0.8, scud * d.x * 0.45);
    }
    // A storm's anvil moving off: its underside in pouches, the sky's light on their bottoms, the creases between them
    // dark, a low sun on their sides; here in rows, there smooth; too far off to tell apart, its own tone.
    float lumpy = 1.0;
    if (d.w > 0.01) {
      float size = a.x * 0.2;
      vec3 m = pouch(w / size);
      float seen = d.w * (1.0 - smoothstep(0.12, 0.45, length(abs(sx) + abs(sy)) / size)) * smoothstep(-0.28, 0.12, gnoise(vec3(w / (size * 4.5), 3.0)));
      vec2 sunFlat2 = vec2(dot(u_sun.xz, c.zw), dot(u_sun.xz, vec2(-c.w, c.z)));
      float side = clamp(dot(m.yz, sunFlat2) * 2.6, -1.0, 1.0) * smoothstep(0.05, 0.4, m.x);
      lumpy = 1.0 + seen * (mix(-0.26, 0.02, m.x) + mix(0.1, 0.26, sl.y) * side * sl.x);
      // (Its own grey: a thick anvil's underside.)
      col = mix(col, u_shade, 0.75 * d.w) * lumpy;
    }
    // The sun's side: its thin edges shining (a silver lining), the body a little brighter.
    float sunward = pow(max(0.0, toSun), 10.0) * u_sun.w * sl.x;
    col += u_lit * sunward * (1.0 - thick) * 0.55;
    // At sunset the undersides take its colour, more towards its side of the sky.
    vec2 flat2 = normalize(dir.xz + 1e-5);
    vec2 sun2 = normalize(u_sun.xz + 1e-5);
    float side = 0.45 + 0.55 * max(0.0, dot(flat2, sun2));
    col = mix(col, u_sunset * (0.75 + 0.35 * (1.0 - thick)) * lumpy, sl.y * side * 0.8);
    // The moons behind it, through its thin parts (a veil is thin all over).
    col += g_lamps * letsThrough(max(1.0 - clamp(0.4 * body + 0.6 * thick, 0.0, 1.0), 0.85 * (1.0 - smoothstep(0.35, 0.8, b.w)) * (1.0 - d.w)));
    // A Titan's haze: the high deck's bands in amber.
    if (i == 2) col = mix(col, col * vec3(1.0, 0.72, 0.38) + vec3(0.1, 0.05, 0.0), u_amber);
    // The far air between: a far deck in its colour, a little of the sky behind it through it.
    col = mix(u_haze, col, max(tr, 0.08));
    float alpha = dens * b.w * mix(0.75, 1.0, tr) * part;
    acc.rgb += (1.0 - acc.a) * col * alpha;
    acc.a += (1.0 - acc.a) * alpha;
  }
  // The 22-degree halo round the sun, in a thin veil: a faint ring, reddish inside.
  if (u_pass == 0 && u_halo > 0.01 && u_sun.w > 0.01) {
    float ang = acos(clamp(toSun, -1.0, 1.0));
    float ring = exp(-pow((ang - 0.384) / 0.014, 2.0));
    vec3 hc = mix(vec3(1.0, 0.82, 0.7), vec3(1.0), smoothstep(0.37, 0.40, ang));
    acc.rgb += hc * ring * u_halo * u_sun.w * 0.22 * (1.0 - acc.a * 0.6);
    acc.a = max(acc.a, ring * u_halo * u_sun.w * 0.12);
  }
  if (u_pass == 1) acc = u_veil + acc * (1.0 - u_veil.a);
  if (acc.a < 0.002) discard;
  o = acc;
}`;

// The clouds that rise, as sprites (lib/heaps.ts places them): each cloud's shape made from its seed, in its own
// frame (x across, -1 to 1 its base's ends; y up from its flat base, 2 · its height over its width at its top): puffs
// of many sizes round its outline from one end of its base over its top to the other, rounder on a mound, a squarer
// column on a tower, its crown in a few heads pushed downwind, melted into a core and into each other in a frame
// warped by noise (the owner's: no repeated balls), a storm's anvil; its edge ragged. A tower near enough to see is a
// pile of them (lib/heaps.ts towerLobes). Lit as one mass rounding off
// towards its outline, roughened by noise, in the art's few flat tones; darker towards its flat base; its thin edges
// brighter, a silver lining when the sun is behind it.
const VS_HEAP = `#version 300 es
layout(location = 0) in vec2 a_unit;
// Per cloud (lib/heaps.ts heapSprites): its base's middle (px), half width, height (px); seed, height over width,
// distance (km), bearing; thickness, seen from below, lean downwind, anvil.
layout(location = 1) in vec4 a_box;
layout(location = 2) in vec4 a_look;
layout(location = 3) in vec4 a_more;
// Its width (km), what falls from it (0 to 1), how far below its base the ground is (in its frame), how much of it there is.
layout(location = 4) in vec4 a_km;
// The sky's box (scene px); the sun's direction (right, up, ahead); the clouds' base (km).
uniform vec4 u_box;
uniform vec4 u_sun;
uniform float u_base;
out vec2 v_q;
flat out vec4 v_a;
flat out vec4 v_b;
flat out vec3 v_sun;
// Its width (km), how far its foot lies towards the sun along the ground (km); what falls from it, how far down.
flat out vec4 v_c;
void main() {
  // Its quad holds all of it: a crown's heads rise a fifth over its top, its bulges and the noise past its outline,
  // its crown leans over (with the wind), a storm's anvil spreads. (A part of a tower hardly leans: less of the sky to
  // go through for each.)
  float top = 2.0 * a_look.y;
  bool part = a_look.y < 1.3 && (a_km.z != 0.0 || fract(a_look.x) != 0.5);
  float side = part ? 1.38 + 0.14 * top : 1.6 + 0.25 * top + 2.0 * max(0.0, a_more.w);
  vec2 q = vec2(mix(-side, side, a_unit.x), mix(part ? top * 1.2 + 0.25 : top * 1.25 + 0.6, -max(0.22, a_km.y > 0.01 ? a_km.z : 0.0), a_unit.y));
  float up = a_box.w / max(top, 1e-3);
  vec2 px = vec2(a_box.x + q.x * a_box.z, a_box.y - q.y * up);
  gl_Position = vec4((px.x - u_box.x) / u_box.z * 2.0 - 1.0, 1.0 - (px.y - u_box.y) / u_box.w * 2.0, 0.0, 1.0);
  v_q = q;
  v_a = vec4(a_look.x, a_look.y, a_look.z, a_more.y);
  v_b = vec4(a_more.x, a_more.z, a_more.w, a_km.w);
  // The sun in the cloud's own frame: across it, up, towards the eye.
  float phi = a_look.w;
  vec3 right = vec3(cos(phi), 0.0, -sin(phi));
  vec3 toEye = -vec3(sin(phi), 0.0, cos(phi));
  v_sun = vec3(dot(u_sun.xyz, right), u_sun.y, dot(u_sun.xyz, toEye));
  float l = length(u_sun.xz);
  vec2 sf = l > 1e-3 ? u_sun.xz / l : vec2(0.0, 1.0);
  float ground = sqrt(max(0.0, a_look.z * a_look.z - u_base * u_base));
  v_c = vec4(a_km.x, ground * (sin(phi) * sf.x + cos(phi) * sf.y), a_km.yz);
}`;

const FS_HEAP = `#version 300 es
precision highp float;
in vec2 v_q;
// Seed, height over width, distance (km), seen from below; thickness, lean downwind, anvil, how much of it there is.
flat in vec4 v_a;
flat in vec4 v_b;
flat in vec3 v_sun;
flat in vec4 v_c;
${ZERO_GLSL}
uniform vec3 u_lit;
uniform vec3 u_body;
uniform vec3 u_shade;
uniform vec3 u_haze;
uniform vec3 u_sunset;
uniform vec4 u_sun;
uniform float u_base;
// How much the sun shows (the overcast and an eclipse hide it), how dark the weather makes them.
uniform vec2 u_tone;
// What falls from the deep ones: how much of it is snow, how much is gone before it lands (virga).
uniform vec2 u_fall;
// The mid deck they rise into: its height (km), how much of it there is.
uniform vec2 u_mid;
out vec4 o;
${AIR_GLSL}

float hash(float n) {
  return fract(sin(n * 12.9898 + 4.1414) * 43758.5453);
}
// Without a sine: a large one loses its precision on the card, and the noise turned to streaks.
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
// Two shapes melted into one (no crease where they meet: a cloud's bulges run into each other).
float smin(float a, float b, float k) {
  float h = max(k - abs(a - b), 0.0) / k;
  return min(a, b) - h * h * k * 0.25;
}

// The cloud of the moment (set in main): its seed, its top, how it towers, its half width, its crown's lean, its
// heads, its puffs round its outline, their size, its anvil.
float g_seed;
float g_top;
float g_tower;
float g_wide;
float g_skew;
float g_heads;
float g_phase;
float g_around;
float g_grow;
float g_anvil;
float g_lean;

// Its core, an ellipse (squarer on a tower), as a distance (in the cloud's frame) and where q is in it (-1 to 1).
float core(vec2 q, out vec2 cq) {
  // (Nearly to its outline: no gap left between it and the puffs, which the shading would take for an edge.)
  vec2 ax = vec2(g_wide * 0.95, g_top * 0.96);
  cq = vec2(q.x - g_skew * q.y * 0.22, q.y) / ax;
  float pw = mix(2.0, 3.0, g_tower);
  float ce = pow(pow(abs(cq.x), pw) + pow(abs(cq.y), pw), 1.0 / pw);
  return (ce - 1.0) * min(ax.x, ax.y);
}

// Its shape as a distance (negative inside): its puffs round its outline, of many sizes, melted into its core and
// into each other; a storm's anvil.
float shape(vec2 q) {
  vec2 cq;
  float d = core(q, cq);
  // (As many as it has, 8 to 26: main's g_around; as it grows they move apart round it and the last swells out of its
  // base, else its whole outline jumped with each one more.)
  int around = int(ceil(g_around));
  for (int i = 0; i < around; i++) {
    float fi = float(i);
    float a = hash(g_seed + fi * 1.37);
    float b = hash(g_seed + fi * 2.71 + 3.0);
    // Along the outline, from its base's left end (0) over its top to its right end (1).
    float s = min(1.0, (fi + 0.2 + 0.6 * a) / g_around);
    float th = 3.14159 * (1.0 - s);
    float cx = cos(th);
    float sy = sin(th);
    float ex = sign(cx) * pow(abs(cx), mix(1.0, 0.7, g_tower));
    // (Its heads no higher than its puffs are big: past that the sky showed between them and its core.)
    float ey = pow(sy, mix(1.0, 0.6, g_tower)) * (1.0 + min(0.2, 0.2 / g_top) * sin(th * g_heads + g_phase) * sy);
    // Many sizes: a few big bulges up on its crown, smaller ones down its sides, small at its base's ends.
    float r = mix(0.1, 0.36, b * b * b) * mix(0.55, 1.0, sy) * mix(1.0, 0.75, g_tower) * g_grow * min(1.0, g_around - fi);
    vec2 edge = vec2(ex * g_wide + g_skew * ey * g_top * 0.22, ey * g_top);
    vec2 m = edge + normalize(vec2(-cx, -sy * 1.4) + 1e-4) * r * 0.75;
    m.y = max(m.y, r * 0.45);
    d = smin(d, length(q - m) - r, 0.16);
  }
  if (g_anvil > 0.01) {
    // (Its own reach and depth; spread both ways, or all downwind.)
    float far = hash(g_seed + 8.5);
    vec2 ac = vec2(g_skew * g_top * 0.22 + sign(g_lean + 1e-3) * (0.25 + 0.7 * far) * g_anvil, g_top - 0.12);
    vec2 ar = vec2(1.0 + (0.5 + 0.9 * far) * g_anvil, 0.13 + 0.1 * hash(g_seed + 9.5));
    // (Pouches hanging from its underside: each its own depth, a crease between two.)
    float px = q.x * 6.5 + 3.0 * g_phase;
    float pf = 2.0 * fract(px) - 1.0;
    float hang = 0.1 * g_anvil * sqrt(max(0.0, 1.0 - pf * pf)) * (0.25 + 0.75 * hash(g_seed + floor(px)));
    vec2 aq = q - ac;
    aq.y = aq.y < 0.0 ? min(0.0, aq.y + hang) : aq.y;
    d = smin(d, (length(aq / ar) - 1.0) * ar.y, 0.1);
  }
  return d;
}

void main() {
  g_seed = floor(v_a.x);
  // Which side of a tower this part of it is on (-1 to 1; 0 a cloud of its own): the whole of it is lit as one.
  float across = clamp((v_a.x - g_seed - 0.5) / 0.49, -1.0, 1.0);
  // Where its noise is read: a place of its own, near the origin (the noise keeps its precision there).
  vec2 at = vec2(mod(g_seed, 31.0), mod(g_seed * 7.0, 37.0)) * 1.7;
  float tall = v_a.y;
  g_top = 2.0 * tall;
  g_tower = smoothstep(0.75, 2.0, tall);
  g_wide = mix(0.92, 0.62, g_tower) * (0.85 + 0.3 * hash(g_seed + 0.5));
  g_skew = (hash(g_seed + 1.5) - 0.5) * 0.5 + v_b.y * 0.4;
  g_heads = 2.0 + floor(hash(g_seed + 2.5) * 3.0);
  g_phase = hash(g_seed + 3.5) * 6.2832;
  // (A part of a tower has fewer: there are many of it.)
  g_around = clamp(8.0 + 8.0 * tall, 8.0, 26.0) * (across != 0.0 || v_c.w != 0.0 ? 0.62 : 1.0);
  g_grow = min(1.0, 0.45 + 0.7 * tall);
  g_anvil = max(0.0, v_b.z);
  g_lean = v_b.y;
  vec2 q = v_q;
  float fw = max(length(fwidth(q)), 1e-4);
  // The finer noise only where a pixel is smaller than it (a far cloud would only speckle).
  float fine = 1.0 - smoothstep(0.015, 0.06, fw);
  // The frame warped a little: no bulge a true circle.
  vec2 w = q + (vec2(fbm(q * 1.6 + at), fbm(q * 1.6 + at + 5.2)) - 0.5) * 0.3;
  float sdf = shape(w);
  // Which way its outline faces there (outwards), from the shape round it.
  float e = 0.05;
  vec2 g = vec2(shape(w + vec2(e, 0.0)) - sdf, shape(w + vec2(0.0, e)) - sdf);
  g /= max(length(g), 1e-4);
  // Deep inside its core: nothing there is an edge (the shape's small pockets would shade, ragg or thin it as one).
  vec2 cw;
  float inner = smoothstep(-0.03, -0.15, core(w, cw));
  // Its edge ragged, cauliflower and wisps (at its edge only: no holes inside it).
  float ragged = (fbm(q * 3.1 + at) - 0.5) * 0.1 + (fbm(q * 8.3 + at * 1.3) - 0.5) * 0.04 * fine;
  sdf += ragged * smoothstep(-0.3, -0.08, sdf) * (1.0 - inner);
  // Its flat base, a little curled up at its ends; a tower's upper part has none: its foot fades into what stands in
  // front of it.
  bool upper = v_c.z <= 0.01 && v_c.w > 0.001;
  float foot = upper ? smoothstep(0.0, 0.5, q.y / max(g_top, 0.45) + 0.16 * (fbm(q * 2.6 + at + 9.0) - 0.47)) : 1.0;
  // (No straight cut, the owner's: it sags here and is worn there, curls up towards its ends, and frays into the air
  // below; a small one's less.)
  float wide = mix(0.45, 1.0, smoothstep(0.3, 2.2, v_c.x)) * min(1.0, g_top);
  float under = (0.03 + 0.14 * wide) * q.x * q.x + wide * (0.42 * (fbm(vec2(q.x * 1.7, 3.0) + at) - 0.47) + 0.2 * (fbm(vec2(q.x * 6.0, 9.0) + at) - 0.47));
  if (!upper) {
    sdf = max(sdf, under - q.y);
    foot = smoothstep(-0.01, 0.01 + 0.26 * wide, q.y - under);
  }
  float alpha = smoothstep(fw * 1.3, -fw * 1.3, sdf) * foot;
  // What falls from it, down to the ground: a veil in fine streaks, trailing as the wind drops towards the ground, gone
  // partway in dry air.
  float rain = 0.0;
  if (v_c.z > 0.01 && q.y < 0.4) {
    float down = clamp(-q.y / max(v_c.w, 0.05), 0.0, 1.0);
    float x = q.x - v_b.y * 0.3 * down;
    float wide = vnoise(vec2(x * 2.6, down * 1.4) + at);
    float streaks = vnoise(vec2(x * 15.0, down * 2.2) + at);
    // (From inside its base, behind it, so that none starts with an edge; its sides soft, thinner as it falls.)
    rain = v_c.z * smoothstep(0.4, 0.0, q.y) * mix(1.0, 0.6, down) * smoothstep(0.95, 0.05, abs(x) + 0.6 * (wide - 0.5)) * mix(1.0, 0.75 + 0.5 * streaks, fine * (1.0 - 0.7 * u_fall.x));
    rain *= 0.5 * (1.0 - u_fall.y * smoothstep(0.2, 0.85, down + 0.4 * (wide - 0.5)));
  }
  if (max(alpha, rain) < 0.003) discard;
  vec3 sun = normalize(v_sun + 1e-5);
  // Its facing: the whole heap's mass (its core's), rounding off towards its outline (a soft bulge, not a ball a
  // puff), roughened by the noise.
  vec2 cq;
  core(q, cq);
  vec3 whole = normalize(vec3(cq * 0.8, max(0.3, sqrt(max(0.0, 1.0 - dot(cq, cq))))));
  float edge = (1.0 - smoothstep(0.0, 0.3, -sdf)) * (1.0 - inner);
  vec3 pillow = normalize(vec3(g * edge * 1.3, 1.0));
  float n0 = fbm(q * 2.2 + at + 3.1);
  vec2 bump = vec2(fbm(q * 2.2 + at + vec2(3.16, 0.0)) - n0, fbm(q * 2.2 + at + vec2(3.1, 0.06)) - n0) / 0.06;
  vec3 nrm = normalize(whole * 0.55 + pillow * 0.75 - vec3(clamp(bump * 0.05, -0.25, 0.25) * fine, 0.0));
  if (upper || across != 0.0) nrm = normalize(nrm + vec3(1.15 * across, 0.15, 0.35));
  float lam = dot(nrm, sun);
  // How high this part of it is (km): the planet's shadow takes its base first at dusk; the air between.
  float hkm = u_base + max(q.y, 0.0) * v_c.x * 0.5 + (v_c.z > 0.01 ? 0.0 : abs(v_c.w));
  vec2 sl = sunOn(hkm, v_c.y);
  float tr = through(v_a.z, hkm);
  // (What rises past the mid deck is hidden behind it, seen from below.)
  alpha *= 1.0 - u_mid.y * smoothstep(0.85, 1.15, hkm / u_mid.x);
  float shows = u_tone.x * sl.x;
  float dark = u_tone.y;
  // A thin cloud is white through (the light scattered in it); a thick one's shade deep, its base grey.
  float thick = v_b.x;
  float deep = mix(0.3, 1.0, thick);
  // The art's flat tones, softly: its sunlit side, its body, its shaded side.
  vec3 col = mix(u_body, u_lit, smoothstep(0.05, 0.35, lam) * shows);
  col = mix(mix(u_lit, u_body, mix(1.0, 0.5, sl.x)), col, deep);
  col = mix(col, u_shade, smoothstep(-0.05, -0.4, lam) * (0.55 + 0.45 * dark) * deep * mix(0.5, 1.0, sl.x));
  // Darker towards its flat base (more of it seen from below), darker in a storm.
  float base = smoothstep(0.45 + 0.3 * v_a.w, 0.0, q.y / max(g_top, 0.45));
  base *= base;
  // (A tower's upper part: only in the shade of what it stands behind. A deep cloud's own shade fills its lowest
  // kilometre, whatever part of it that is.)
  col = mix(col, u_shade * mix(1.0, 0.78, dark), base * (upper ? 0.45 : 0.85) * deep);
  float low = 0.0;
  if (across != 0.0 || upper) {
    // (A shallow one's, the foot of it.)
    low = (1.0 - smoothstep(0.0, 0.1 + 1.2 * thick * thick, hkm - u_base + 0.25 * thick * (n0 - 0.47))) * thick;
    col = mix(col, u_shade * mix(0.88, 0.72, dark), 0.85 * low * low);
  }
  // Its thin edges brighter (the light through them); a silver lining with the sun behind it.
  // (None inside its own shade, nor on a part in front of the rest of it: each would stand out as a pebble.)
  float rim = smoothstep(-0.08, 0.0, sdf) * (1.0 - inner) * (upper ? 0.4 : 1.0) * (1.0 - min(1.0, 1.6 * low)) * (1.0 + min(0.0, v_b.z));
  float behind = smoothstep(0.0, -0.6, sun.z) * shows;
  col = mix(col, u_lit * 1.08, rim * (0.2 * mix(0.3, 1.0, sl.x) + 0.6 * behind) * (1.0 - base));
  // The sunset's colour on its sunlit side and its underside (the low sun under it), its shaded side cooler.
  float warm = max(smoothstep(-0.05, 0.3, lam), base * 0.7);
  col = mix(col, u_sunset, sl.y * u_tone.x * mix(0.25, 0.85, warm));
  // The far air between: its colour over it, and past a point the cloud lost in it.
  col = mix(u_haze, col, tr);
  alpha *= smoothstep(0.0, 0.3, tr) * mix(0.8, 1.0, max(smoothstep(-0.02, -0.14, sdf), inner)) * v_b.w;
  rain *= smoothstep(0.0, 0.3, tr) * v_b.w;
  vec3 veil = mix(u_haze * mix(0.8, 0.95, u_fall.x), mix(u_shade * 0.78, u_body, 0.55 * u_fall.x), tr * 0.85);
  o = vec4(col * alpha + veil * rain * (1.0 - alpha), alpha + rain * (1.0 - alpha));
}`;

/** How far into a cloud the light behind it comes through its edge, in heights of the sky. */
const RIM = 0.018;

// One picture of the clouds fading into the next.
const VS_FADE = `#version 300 es
layout(location = 0) in vec2 a_unit;
out vec2 v_uv;
void main() {
  v_uv = a_unit;
  gl_Position = vec4(a_unit * 2.0 - 1.0, 0.0, 1.0);
}`;
const FS_FADE = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_from;
uniform sampler2D u_to;
uniform float u_share;
// The sky's box, px.
uniform vec2 u_box;
out vec4 o;
${LAMPS_GLSL}
vec4 clouds(vec2 uv) { return mix(texture(u_from, uv), texture(u_to, uv), u_share); }
void main() {
  o = clouds(v_uv);
  if (u_lampCount == 0 || o.a < 0.004) return;
  // The night's lights behind the clouds as they stand together, shining through their thin edges: how much of what is round a place is cloud.
  vec3 lamps = lampsAt(vec2(v_uv.x, 1.0 - v_uv.y) * u_box);
  if (max(lamps.r, max(lamps.g, lamps.b)) < 0.004) return;
  float round_ = 0.0;
  for (int i = 0; i < 10; i++) {
    float a = float(i) * 2.39996;
    round_ += clouds(v_uv + vec2(cos(a), sin(a)) * sqrt((float(i) + 0.5) / 10.0) * ${RIM.toFixed(3)} * u_lampSky / u_box).a;
  }
  o.rgb = min(o.rgb + lamps * o.a * (0.05 + 0.95 * smoothstep(0.0, 0.5, 1.0 - 0.1 * round_)), vec3(o.a));
}`;

/** What a frame draws with: the decks, the light's colours (CSS colours), the sun's direction and how much it shows. */
export type DeckFrame = {
  decks: Decks;
  colors: { lit: string; body: string; shade: string; haze: string; sunset: string };
  /** The sun's direction (right, up, ahead) and how much of it shows (0 to 1: the overcast, an eclipse). */
  sun: [number, number, number, number];
  /** The night's lights behind them (lib/cloudLamps.ts). */
  lamps?: readonly CloudLamp[];
  /** The sky behind the gate's view instead (the rising camera's trial, src/tuner/camera/): the same clouds, seen the other way. */
  behind?: boolean;
  /** The planet's radius, km: the shadow it casts on the clouds at dusk. */
  planet: number;
  /** The overcast's veil over them (a CSS colour, its opacity): drawn here, over the decks, under the clouds. */
  veil?: { color: string; opacity: number };
};

/**
 * How much of the sunset's colour a deck at `height` km takes with the sun at `altitude` degrees: from a few degrees
 * up to a little below the horizon, the higher decks longer (they still see the sun after the ground has lost it).
 */
export function sunsetOn(height: number, altitude: number, planet = 6371): number {
  // The sun's depression below which a deck at that height is in the planet's shadow (`planet`: its radius, km;
  // degrees): a small world's clouds catch the sun longer after it has set.
  const below = (Math.acos(planet / (planet + height)) * 180) / Math.PI;
  const rise = Math.min(1, Math.max(0, (altitude + below) / Math.max(0.5, below)));
  const fall = 1 - Math.min(1, Math.max(0, (altitude - 2) / 10));
  return rise * fall;
}

type Rgb = { r: number; g: number; b: number };
/**
 * The clouds' colours in the light of the moment: their body; their undersides in their own shadow, bluer with the
 * sky's light; their tops in the sun. At sunset the undersides take the low sun's colour, as the decks' do (`sunsetOn`).
 * `altitude`: the sun's, degrees; `hidden`: how much of it is (0 to 1); `planet`: its radius, km.
 */
export function cloudColors(look: Pick<SkyLook, 'cloud' | 'horizon' | 'light' | 'sun'>, sun: { altitude: number; hidden: number; planet?: number } | null): { lit: Rgb; body: Rgb; shade: Rgb } {
  const { cloud, horizon, light } = look;
  const lift = (c: Rgb, k: number): Rgb => ({ r: Math.min(255, c.r * k), g: Math.min(255, c.g * k), b: Math.min(255, c.b * k) });
  const mix = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t });
  const dusk = sun ? sunsetOn(1.5, sun.altitude, sun.planet) * (1 - Math.min(1, sun.hidden)) : 0;
  const [sr, sg, sb] = parseColor(look.sun.cast);
  const sunset: Rgb = { r: sr * 255, g: sg * 255, b: sb * 255 };
  const air: Rgb = { r: (horizon.r * light.r) / 255, g: (horizon.g * light.g) / 255, b: (horizon.b * light.b) / 255 };
  return {
    body: mix(cloud, sunset, 0.25 * dusk),
    shade: mix(mix(lift(cloud, 0.7), air, 0.25), lift(sunset, 0.85), 0.55 * dusk),
    lit: mix(lift(cloud, 1.14), lift(light, 1), 0.2),
  };
}

/** Whether there is anything of the clouds to draw. */
const cloudy = (decks: Decks, veil: DeckFrame['veil']) =>
  [decks.low, decks.mid, decks.high].some((d) => d.cover > 0.005) || decks.halo > 0.01 || (veil?.opacity ?? 0) > 0.003 || decks.convection.share > 0.0005 || decks.lenses.share > 0.001;

type Picture = { tex: WebGLTexture; fbo: WebGLFramebuffer };

/** The decks on their canvas: `place` when the scene's size changes, `draw` on each beat. */
/** How much of the time moved by hand their shapes go through too (all of it, they boiled). */
const AGES = 0.35;

export class DeckRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  // Its two programs (lib/glProgram.ts), each asked for when a frame first needs it, after what the scene's first
  // frame needs (the renderers ask for theirs as they are made, the decks at their first draw): the decks' with
  // anything of a deck, a lens, the halo or the veil to draw, the heaped clouds' with heaped clouds (a clear sky never
  // compiles them). Drawn once ready, nothing before.
  private decksRef: ProgramRef | null = null;
  private heapsRef: ProgramRef | null = null;
  private fadeRef: ProgramRef | null = null;
  private program: WebGLProgram | null = null;
  private u: Record<string, WebGLUniformLocation | null> = {};
  private vao: WebGLVertexArrayObject;
  private lenses: WebGLTexture;
  private heaps: WebGLProgram | null = null;
  private hu: Record<string, WebGLUniformLocation | null> = {};
  private heapVao: WebGLVertexArrayObject;
  private heapBuffer: WebGLBuffer;
  private box = { w: 1, h: 1, vw: 1, horizon: 1 };
  private start = performance.now();
  /** The last picture and the one it fades into, from `from` to `until` (ms), drawn as the clouds will be at `moment`. */
  private pictures: [Picture, Picture] | null = null;
  private from = 0;
  private until = -Infinity;
  private moment = -Infinity;
  /** The fade as last laid, and when; the light the last picture was drawn in. */
  private laid = { share: -1, at: -Infinity };
  private light: number[] = [];
  /** The clouds' numbers, following the weather's (lib/glide.ts), and what was picked by hand when they last jumped to them. */
  private glide: Glide<Decks> | null = null;
  private picked = -1;
  /** How far the wind has carried the low, mid and high decks and the clouds that rise. */
  private carried = new Carried(4);
  /** The time moved by hand (lib/rush.ts): what their next picture has to go through of it, what they have so far (s); the last beat (ms). */
  private run = 0;
  private ran = 0;
  private beat = NaN;
  private shown = false;
  /** Each picture drawn in so many strips, one a beat, ahead of when it is needed (1: whole, when it is): a big sky's then never holds a beat up. */
  strips = 1;
  /** The picture being drawn so, its strips left. */
  private making: { into: Picture; moment: number; left: number; paint: (strip: number) => void } | null = null;
  private spare: Picture | null = null;
  still = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  static create(target: HTMLCanvasElement | Surface): DeckRenderer | null {
    const surface = surfaceFor(target);
    if (!surface) return null;
    try {
      return new DeckRenderer(surface);
    } catch {
      return null;
    }
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    const gl = surface.gl;
    this.gl = gl;
    const unit = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, unit);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    // The clouds' sprites: the same square, and each cloud's numbers once per instance.
    this.heapVao = gl.createVertexArray()!;
    gl.bindVertexArray(this.heapVao);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    this.heapBuffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.heapBuffer);
    for (let k = 0; k < 4; k++) {
      gl.enableVertexAttribArray(1 + k);
      gl.vertexAttribPointer(1 + k, 4, gl.FLOAT, false, HEAP_FLOATS * 4, k * 16);
      gl.vertexAttribDivisor(1 + k, 1);
    }
    gl.bindVertexArray(null);
    // The lenses' field: tiled, smoothed with distance (its smaller copies). As it is: its alpha is no cover (the shared
    // context's unpacking may be set for the gate's pictures).
    const premultiplied = gl.getParameter(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL) as boolean;
    const flipped = gl.getParameter(gl.UNPACK_FLIP_Y_WEBGL) as boolean;
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    this.lenses = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.lenses);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, LENS_SIZE, LENS_SIZE, 0, gl.RGBA, gl.UNSIGNED_BYTE, lensCells());
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.REPEAT);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, premultiplied);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, flipped);
  }

  /** One of its programs will never be ready (lib/glProgram.ts said why): the scene goes back to the browser's drawing. */
  get failed(): boolean {
    return !!this.decksRef?.failed || !!this.heapsRef?.failed || !!this.fadeRef?.failed;
  }

  /** The sky's box: the scene `width` wide, down to the horizon; the view `vw` wide (the projection's). */
  place(width: number, horizon: number, vw: number, dpr: number) {
    this.box = { w: width, h: Math.ceil(horizon) + 2, vw, horizon };
    // Half the screen's resolution: the clouds are soft, and every pixel is a few octaves of noise for three decks.
    const scale = Math.max(0.5, dpr * 0.5);
    this.surface.place(Math.max(1, Math.round(width * scale)), Math.max(1, Math.round(this.box.h * scale)), { x: 0, y: 0, w: width, h: this.box.h });
    this.freePictures();
  }

  private freePictures() {
    for (const p of [...(this.pictures ?? []), ...(this.spare ? [this.spare] : [])]) {
      this.gl.deleteFramebuffer(p.fbo);
      this.gl.deleteTexture(p.tex);
    }
    this.pictures = null;
    this.spare = null;
    this.making = null;
    this.until = -Infinity;
    this.shown = false;
  }

  private newPicture(): Picture {
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, this.surface.width, this.surface.height);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    return { tex, fbo };
  }

  /**
   * Draws the clouds at `now` (ms). `picked`: goes up as something is picked by hand (another world, another weather,
   * another moment), shown at once; else they follow the weather's numbers gently. `rush`: the time as it is moved by
   * hand, the clouds going along (lib/rush.ts).
   */
  draw(now: number, frame: DeckFrame, picked = 0, rush: Rush | null = null) {
    const gl = this.gl;
    if (gl.isContextLost()) return;
    this.glide ??= new Glide(frame.decks);
    if (picked !== this.picked) {
      this.picked = picked;
      this.glide.jump(frame.decks);
      this.until = -Infinity;
      this.shown = false;
    }
    if (!cloudy(frame.decks, frame.veil) && !cloudy(this.glide.now, frame.veil)) {
      this.glide.jump(frame.decks);
      if (this.pictures) {
        this.surface.bind();
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        this.freePictures();
      }
      return;
    }
    this.decksRef ??= requestProgram(gl, VS, FS);
    this.fadeRef ??= requestProgram(gl, VS_FADE, FS_FADE);
    const decks = this.decksRef.get();
    const fade = this.fadeRef.get();
    if (!decks || !fade) return;
    this.program = decks.program;
    this.u = decks.u;
    this.pictures ??= [this.newPicture(), this.newPicture()];
    const speed = deckSpeed(this.glide.now, (this.box.horizon * UP) / 2);
    const dt = Number.isFinite(this.beat) ? Math.min(0.25, Math.max(0, (now - this.beat) / 1000)) : 0;
    this.beat = now;
    const run = rush && !this.still ? rush.step(dt, rushMost(speed)) : 0;
    if (run !== 0) {
      // (A picture at every beat meanwhile.)
      this.run += run;
      this.until = -Infinity;
      this.shown = false;
    }
    if (now >= this.until) {
      // The last picture shows whole: the next one, for when it will. (The first of all for now, shown at once; sooner
      // while the light changes fast.)
      const light = (['lit', 'body', 'haze'] as const).flatMap((k) => parseColor(frame.colors[k]).slice(0, 3));
      const turned = this.shown ? Math.max(0, ...light.map((v, i) => Math.abs(v - (this.light[i] ?? v)))) : 0;
      const next = turned > 0.02 ? Math.max(66, (this.until - this.from) * (0.02 / turned)) : Infinity;
      const ahead = this.shown ? Math.min(next, pictureMs(speed)) : 0;
      this.light = light;
      // (Begun in strips: its last ones now. Not if what it was begun for was cut short.)
      const made = this.shown ? this.making : null;
      this.making = null;
      const until = made ? Math.max(now + 33, made.moment) : now + ahead;
      if (made) {
        while (made.left > 0) made.paint(--made.left);
        this.spare = this.pictures[0];
        this.pictures = [this.pictures[1], made.into];
      } else {
        this.pictures = [this.pictures[1], this.pictures[0]];
        this.picture(this.pictures[1], until, frame)();
      }
      this.from = now;
      this.until = until;
      this.laid.share = -1;
      this.shown = true;
    } else if (this.strips > 1 && this.shown) {
      if (!this.making) {
        const into = (this.spare ??= this.newPicture());
        const moment = this.until + pictureMs(speed);
        this.making = { into, moment, left: this.strips, paint: this.picture(into, moment, frame) };
      }
      if (this.making.left > 0) this.making.paint(--this.making.left);
    }
    const share = this.until > this.from ? Math.min(1, (now - this.from) / (this.until - this.from)) : 1;
    if (share === this.laid.share || (this.laid.share >= 0 && share < 1 && now - this.laid.at < fadeMs(speed))) return;
    this.laid = { share, at: now };
    this.surface.bind();
    gl.disable(gl.BLEND);
    gl.useProgram(fade.program);
    this.pictures.forEach((p, i) => {
      gl.activeTexture(i === 0 ? gl.TEXTURE0 : gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, p.tex);
    });
    gl.uniform1i(fade.u.u_from!, 0);
    gl.uniform1i(fade.u.u_to!, 1);
    gl.uniform1f(fade.u.u_share!, share);
    gl.uniform2f(fade.u.u_box!, this.box.w, this.box.h);
    this.setLamps(fade.u, frame);
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
    gl.activeTexture(gl.TEXTURE0);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  }

  private setLamps(u: Record<string, WebGLUniformLocation | null>, { lamps = [] }: DeckFrame) {
    const gl = this.gl;
    gl.uniform1i(u.u_lampCount!, lamps.length);
    gl.uniform1f(u.u_lampSky!, this.box.horizon);
    if (lamps.length === 0) return;
    gl.uniform3fv(u.u_lampAt!, lamps.flatMap((l) => [l.x, l.y, l.r]));
    gl.uniform3fv(u.u_lampLight!, lamps.flatMap((l) => [l.color.r, l.color.g, l.color.b].map((c) => (c / 255) * l.strength)));
  }

  /** The clouds as they will be at `moment` (ms), to draw into a picture: whole, or a strip of it. */
  private picture(into: Picture, moment: number, frame: DeckFrame): (strip?: number) => void {
    const gl = this.gl;
    const since = Number.isFinite(this.moment) ? Math.max(0, (moment - this.moment) / 1000) : 0;
    this.moment = moment;
    const shown = this.glide!.step(frame.decks, since);
    const list: Deck[] = [shown.low, shown.mid, shown.high];
    const veil = frame.veil && frame.veil.opacity > 0.003 ? frame.veil : null;
    const { convection, lenses } = shown;
    // Each deck carried by its wind since the last picture (its wind may change from moment to moment).
    this.ran += this.run;
    const t = this.still ? 0 : (moment - this.start) / 1000 + AGES * this.ran;
    if (!this.still) this.carried.to(moment, [...list, convection].map((d) => d.wind), this.run);
    this.run = 0;
    const by = this.carried.by.map((b) => [b[0], b[1]] as const);
    let sprites: Float32Array | null = null;
    return (strip) => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, into.fbo);
    gl.viewport(0, 0, this.surface.width, this.surface.height);
    // (The state a draw starts from: the scene's other renderers draw in this context too.)
    for (const test of [gl.DEPTH_TEST, gl.STENCIL_TEST, gl.SCISSOR_TEST, gl.CULL_FACE]) gl.disable(test);
    if (strip !== undefined) {
      const row = (i: number) => Math.round((i / this.strips) * this.surface.height);
      gl.enable(gl.SCISSOR_TEST);
      gl.scissor(0, row(strip), this.surface.width, row(strip + 1) - row(strip));
    }
    gl.colorMask(true, true, true, true);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(this.program);
    gl.uniform4f(this.u.u_box!, 0, 0, this.box.w, this.box.h);
    gl.uniform4f(this.u.u_view!, this.box.vw, this.box.horizon, ACROSS, UP);
    gl.uniform1f(this.u.u_face!, frame.behind ? -1 : 1);
    const a: number[] = [];
    const b: number[] = [];
    const c: number[] = [];
    const dd: number[] = [];
    list.forEach((d, i) => {
      const angle = Math.atan2(d.wind[1], d.wind[0]);
      a.push(d.height, d.cover, d.cell, d.stretch);
      b.push(d.lumps, d.soft, d.dark, d.opacity);
      c.push(...by[i]!, Math.cos(angle), Math.sin(angle));
      // The field changes slowly: a cell grows or goes in a few minutes.
      dd.push(d.ragged, 0, t / (240 + 60 * i) + i * 7.3, d.pouches);
    });
    gl.uniform4fv(this.u.u_a!, a);
    gl.uniform4fv(this.u.u_b!, b);
    gl.uniform4fv(this.u.u_c!, c);
    gl.uniform4fv(this.u.u_d!, dd);
    const colors = Object.fromEntries((['lit', 'body', 'shade', 'haze', 'sunset'] as const).map((k) => [k, parseColor(frame.colors[k]).slice(0, 3)]));
    for (const [k, v] of Object.entries(colors)) gl.uniform3fv(this.u[`u_${k}`]!, v);
    gl.uniform4f(this.u.u_sun!, ...frame.sun);
    this.setLamps(this.u, frame);
    const air = shown.air;
    gl.uniform4f(this.u.u_airA!, air.gas, air.gasScale, air.dust, air.dustScale);
    gl.uniform4f(this.u.u_airB!, air.weather, air.weatherScale, frame.planet, 0);
    gl.uniform1f(this.u.u_halo!, shown.halo);
    const [vr, vg, vb, va] = veil ? parseColor(veil.color) : [0, 0, 0, 0];
    const v = va * (veil?.opacity ?? 0);
    gl.uniform4f(this.u.u_veil!, vr * v, vg * v, vb * v, v);
    // The lenses where they stand.
    gl.uniform4f(this.u.u_lna!, lenses.height, lenses.cell, lenses.share, lenses.thick);
    gl.uniform4f(this.u.u_lnb!, lenses.origin[0], lenses.origin[1], lenses.iris ? 1 : 0, 0);
    gl.uniform1f(this.u.u_amber!, shown.amber);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.lenses);
    gl.uniform1i(this.u.u_lenses!, 0);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.bindVertexArray(this.vao);
    // The decks behind the clouds that rise...
    gl.uniform1i(this.u.u_pass!, 0);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    // ... the clouds, far to near, carried by the low wind from where this planet's field starts ...
    const cv = convection;
    const off = by[3]!;
    // (They rise over the low deck: as it closes it hides them. Drawn through it they were ghosts.)
    const hidden = Math.min(1, Math.max(0, (shown.low.cover * shown.low.opacity - 0.55) / 0.33));
    const fresh = sprites === null;
    sprites ??= heapSprites(cv, [cv.origin[0] + off[0], cv.origin[1] + off[1]], { vw: this.box.vw, horizon: this.box.horizon, width: this.box.w, across: ACROSS, up: UP, behind: !!frame.behind }, air, 1 - hidden * hidden * (3 - 2 * hidden));
    if (sprites.length > 0) this.heapsRef ??= requestProgram(gl, VS_HEAP, FS_HEAP);
    const heaps = sprites.length > 0 ? this.heapsRef!.get() : null;
    if (heaps) {
      this.heaps = heaps.program;
      this.hu = heaps.u;
      gl.useProgram(this.heaps);
      gl.uniform4f(this.hu.u_box!, 0, 0, this.box.w, this.box.h);
      gl.uniform4f(this.hu.u_sun!, ...frame.sun);
      for (const [k, v] of Object.entries(colors)) gl.uniform3fv(this.hu[`u_${k}`]!, v);
      gl.uniform2f(this.hu.u_tone!, frame.sun[3], cv.dark);
      gl.uniform2f(this.hu.u_fall!, cv.snow, cv.virga);
      const closing = Math.min(1, Math.max(0, (shown.mid.cover * shown.mid.opacity - 0.35) / 0.45));
      gl.uniform2f(this.hu.u_mid!, Math.max(0.1, shown.mid.height), closing);
      gl.uniform1f(this.hu.u_base!, cv.base);
      gl.uniform4f(this.hu.u_airA!, air.gas, air.gasScale, air.dust, air.dustScale);
      gl.uniform4f(this.hu.u_airB!, air.weather, air.weatherScale, frame.planet, 0);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.heapBuffer);
      if (fresh) gl.bufferData(gl.ARRAY_BUFFER, sprites, gl.DYNAMIC_DRAW);
      gl.bindVertexArray(this.heapVao);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, sprites.length / HEAP_FLOATS);
      gl.useProgram(this.program);
      gl.bindVertexArray(this.vao);
    }
    // ... and the low deck in front of them (it lies at their bases), the overcast's veil over all.
    gl.uniform1i(this.u.u_pass!, 1);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
    if (strip !== undefined) gl.disable(gl.SCISSOR_TEST);
    };
  }

  dispose() {
    if (!this.gl.isContextLost()) {
      this.freePictures();
      this.gl.deleteTexture(this.lenses);
      this.gl.deleteVertexArray(this.vao);
      this.gl.deleteVertexArray(this.heapVao);
      this.gl.deleteBuffer(this.heapBuffer);
      // (Its programs stay the context's: lib/glProgram.ts, for the next renderer that asks.)
    }
    releaseSurface(this.surface);
  }
}
