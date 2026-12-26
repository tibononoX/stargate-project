//! uses: falls, mirrored

// The metal the gate and its DHD are cast in (the owner, 2026-12-25: "improve the gate's textures and the DHD texture too"), as the show's stills and the replica's
// photographs have it: rubbed paler in soft swipes that go each its own way and fade out, a cast grain that catches the light, and the jumper's dull gloss. In tones alone, never a colour of its own; no line is drawn: a scratch would end in the middle of the stone. All of it is its mean
// where a pixel is too wide for it, so that from afar they are as light as they were.

fn metalHash_(p: vec3f) -> f32 {
  var q: vec3f = fract(p * vec3f(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yxz + 33.33);
  return fract((q.x + q.y) * q.z);
}
// A noise, 0 to 1 (w), and how it slopes (xyz).
fn metalNoise_(p: vec3f) -> vec4f {
  let i: vec3f = floor(p);
  let f: vec3f = fract(p);
  let u: vec3f = f * f * (3.0 - 2.0 * f);
  let d: vec3f = 6.0 * f * (1.0 - f);
  let a: f32 = metalHash_(i);
  let b: f32 = metalHash_(i + vec3f(1.0, 0.0, 0.0));
  let c: f32 = metalHash_(i + vec3f(0.0, 1.0, 0.0));
  let e: f32 = metalHash_(i + vec3f(1.0, 1.0, 0.0));
  let g: f32 = metalHash_(i + vec3f(0.0, 0.0, 1.0));
  let h: f32 = metalHash_(i + vec3f(1.0, 0.0, 1.0));
  let j: f32 = metalHash_(i + vec3f(0.0, 1.0, 1.0));
  let k: f32 = metalHash_(i + vec3f(1.0, 1.0, 1.0));
  let x0: f32 = mix(a, b, u.x);
  let x1: f32 = mix(c, e, u.x);
  let x2: f32 = mix(g, h, u.x);
  let x3: f32 = mix(j, k, u.x);
  let y0: f32 = mix(x0, x1, u.y);
  let y1: f32 = mix(x2, x3, u.y);
  let widthways_: f32 = mix(mix(b - a, e - c, u.y), mix(h - g, k - j, u.y), u.z);
  let up: f32 = mix(x1 - x0, x3 - x2, u.z);
  return vec4f(d * vec3f(widthways_, up, y1 - y0), mix(y0, y1, u.z));
}

// What a place of it is like: how light against its mean, 1 as it is; how much it is rubbed, 0 to 1; the slope of its grain.
struct Metal_ {
  tones_: f32,
  rubs_: f32,
  slope: vec3f,
}

// One way it was rubbed: broad swipes along `way` (on its face), a little bent, in streaks two fingers wide, finer ones, ones a millimetre wide, each fading out.
fn swiped_(p: vec3f, way: vec2f, px: f32) -> f32 {
  let bend_: f32 = 0.16 * metalNoise_(p * 1.9 + 40.0).w;
  let q: vec3f = vec3f(dot(p.xy, way), dot(p.xy, vec2f(-way.y, way.x)) + bend_, p.z);
  let where_: f32 = smoothstep(0.53, 0.88, metalNoise_(q * vec3f(3.1, 5.3, 5.0)).w);
  if (where_ <= 0.0) {
    return 0.0;
  }
  let broad: f32 = mix(0.5, metalNoise_(q * vec3f(10.0, 46.0, 46.0) + 7.3).w, smoothstep(0.014, 0.007, px));
  var hairs_: f32 = 0.5;
  if (px < 0.0035) {
    hairs_ = mix(0.5, metalNoise_(q * vec3f(24.0, 230.0, 230.0) + 3.1).w, smoothstep(0.0035, 0.0016, px));
  }
  var hair: f32 = 0.5;
  if (px < 0.0011) {
    hair = mix(0.5, metalNoise_(q * vec3f(60.0, 820.0, 820.0) + 5.9).w, smoothstep(0.0011, 0.0005, px));
  }
  return where_ * smoothstep(0.30, 0.72, 0.42 * broad + 0.34 * hairs_ + 0.24 * hair);
}

// How much of it is rubbed on the whole: what its tone is told against, so that it is as light as it was.
const RUBBED_: f32 = 0.18;
// At `p`, m, in a frame its texture keeps to; a pixel there `px` m wide.
fn metal_(p: vec3f, px: f32) -> Metal_ {
  // (Three ways, none square to another: crossed at right angles they were a weave.)
  var swipes: f32 = swiped_(p, vec2f(0.8829, 0.4695), px);
  swipes = max(swipes, 0.9 * swiped_(p + 11.7, vec2f(-0.2588, 0.9659), px));
  swipes = max(swipes, 0.8 * swiped_(p + 23.9, vec2f(0.6018, -0.7986), px));
  // (Smudges, where it was gone over again and again.)
  let small: f32 = mix(0.5, metalNoise_(p * 37.0 + 8.0).w, smoothstep(0.02, 0.008, px));
  // (Its cast grain: a centimetre and a half, some millimetres, one, half a one: as fine as one can come near.)
  let there: f32 = smoothstep(0.014, 0.006, px);
  var coarse: vec4f = vec4f(0.0, 0.0, 0.0, 0.5);
  if (there > 0.0) {
    coarse = metalNoise_(p * 61.0 + 2.9);
  }
  let near: f32 = smoothstep(0.004, 0.0018, px);
  var grit_: vec4f = vec4f(0.0, 0.0, 0.0, 0.5);
  if (near > 0.0) {
    grit_ = 0.6 * metalNoise_(p * 190.0) + 0.4 * metalNoise_(p.yzx * 410.0 + 9.0).zxyw;
  }
  let close: f32 = smoothstep(0.0012, 0.0005, px);
  var pores: vec4f = vec4f(0.0, 0.0, 0.0, 0.5);
  if (close > 0.0) {
    pores = 0.6 * metalNoise_(p * 900.0 + 4.0) + 0.4 * metalNoise_(p.zxy * 1900.0 + 6.0).yzxw;
  }
  // (Their edges worn by that grain, not blurred.)
  let worn: f32 = 0.10 * (coarse.w - 0.5) * there + 0.14 * (grit_.w - 0.5) * near + 0.10 * (pores.w - 0.5) * close;
  let smudge: f32 = smoothstep(0.50, 0.74, 0.4 * metalNoise_(p * 6.1 + 31.0).w + 0.3 * metalNoise_(p * 15.7 + 3.0).w + 0.3 * small + worn);
  let rubs_: f32 = 1.0 - (1.0 - 0.85 * swipes) * (1.0 - 0.5 * smudge);
  let cloud: f32 = 0.6 * metalNoise_(p * 3.4 + 5.7).w + 0.4 * metalNoise_(p * 8.9 + 1.3).w;
  let tones_: f32 = 1.0 + 0.22 * (cloud - 0.5) + 0.52 * (rubs_ - RUBBED_) + 0.12 * (coarse.w - 0.5) * there + 0.22 * (grit_.w - 0.5) * near + 0.26 * (pores.w - 0.5) * close;
  return Metal_(tones_, rubs_, 0.04 * coarse.xyz * there + 0.07 * grit_.xyz * near + 0.09 * pores.xyz * close);
}

// The DHD's bronze, as on the photographs of the owner's of 2026-12-25: near black, with soft golden brown clouds a hand or two wide blown over it, hardly rubbed,
// smoother than the gate. What it makes of a colour; its slope.
struct Bronze_ {
  tint: vec3f,
  slope: vec3f,
}
fn bronze_(p: vec3f, px: f32) -> Bronze_ {
  // (Aslant, each size its own way: along the noise's own grid they were blocks. Never from one tone to the other at an edge: it was a camouflage.)
  let a: vec3f = vec3f(0.80 * p.x + 0.60 * p.y, 0.48 * p.y - 0.64 * p.x + 0.60 * p.z, 0.80 * p.z - 0.36 * p.y + 0.48 * p.x);
  let b: vec3f = vec3f(0.36 * p.x - 0.80 * p.y + 0.48 * p.z, 0.93 * p.x + 0.36 * p.y, 0.86 * p.z + 0.50 * p.y);
  let blown: f32 = 0.45 * metalNoise_(a * 4.1 + 13.0).w + 0.35 * metalNoise_(b * 7.3 + 2.0).w + 0.20 * metalNoise_(a * 16.0 + 6.0).w;
  let there: f32 = smoothstep(0.014, 0.005, px);
  var coarse: vec4f = vec4f(0.0, 0.0, 0.0, 0.5);
  if (there > 0.0) {
    coarse = metalNoise_(p * 61.0 + 2.9);
  }
  let near: f32 = smoothstep(0.006, 0.002, px);
  var grit_: vec4f = vec4f(0.0, 0.0, 0.0, 0.5);
  if (near > 0.0) {
    grit_ = metalNoise_(p * 240.0);
  }
  let close: f32 = smoothstep(0.0012, 0.0005, px);
  var pores: vec4f = vec4f(0.0, 0.0, 0.0, 0.5);
  if (close > 0.0) {
    pores = 0.6 * metalNoise_(p * 900.0 + 4.0) + 0.4 * metalNoise_(p.zxy * 1900.0 + 6.0).yzxw;
  }
  let golden: f32 = smoothstep(0.24, 0.84, blown + 0.14 * (coarse.w - 0.5) * there + 0.14 * (grit_.w - 0.5) * near + 0.10 * (pores.w - 0.5) * close);
  let rubs_: f32 = 0.6 * swiped_(p + 5.1, vec2f(0.8829, 0.4695), px);
  let tones_: f32 = 1.0 + 0.16 * (rubs_ - 0.06) + 0.08 * (coarse.w - 0.5) * there + 0.16 * (grit_.w - 0.5) * near + 0.20 * (pores.w - 0.5) * close;
  return Bronze_(mix(vec3f(0.66, 0.65, 0.65), vec3f(1.46, 1.26, 1.02), golden) * tones_, 0.05 * coarse.xyz * there + 0.08 * grit_.xyz * near + 0.08 * pores.xyz * close);
}

// The way out of it with its grain (`slope` in the same frame as `n`).
fn metalOut_(n: vec3f, slope: vec3f) -> vec3f {
  return normalize(n - (slope - n * dot(slope, n)));
}

// Its light, as the jumper's paint has its own (made/flora.wgsl `paint_ship`; the owner, 2026-12-25: "the way the jumper reflects light isn't the same as the
// rest"): the sky's as much as it looks up, the lit ground's as much as it looks down, the strongest light's where it falls; and a dull gloss of that light and of the
// sky, `gloss` times the jumper's. `c`: what it reflects; `open_`, `sky_`: how much of the strongest light and of the sky comes to it.
fn metalLit_(l: Falls_, at: vec3f, eye: vec3f, c: vec3f, n: vec3f, open_: f32, sky_: f32, gloss: f32) -> vec3f {
  let v: vec3f = normalize(eye - at);
  let nl: f32 = dot(n, l.to);
  let allround_: vec3f = (l.ambient * (0.5 + 0.5 * n.y) + l.ground * (0.5 - 0.5 * n.y)) * sky_;
  let glint: vec3f = l.direct * 0.07 * pow(max(dot(n, normalize(v + l.to)), 0.0), 36.0) * step(0.0, nl) * open_;
  // (The ground through its own colour: whole, as the hull has it, every round edge of the dark DHD was outlined in the moss's green, the owner's picture of 2026-12-25.)
  let to: vec3f = reflect(-v, n);
  let mirrored: vec3f = mix(c * l.ground, overSeen_(l, at, to, skyRough_(to, l.ambient)), smoothstep(-0.04, 0.04, to.y)) * sky_;
  return c * (allround_ + l.direct * max(nl, 0.0) * open_) + gloss * (glint + mirrored * 0.25 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0));
}
