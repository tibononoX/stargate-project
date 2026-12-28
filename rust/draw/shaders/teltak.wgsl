//! uses: metal, noised

// The Tel'tak's paints (forms::teltak, docs/TELTAK_PLAN.md): its stone of a hull, the gold of its inlays, the signs in its side windows, and how any metal of it is worn; its inside's own
// are in teltak_room.wgsl, the light on them all in teltak_lit.wgsl. The gold's pattern and the signs are the game's own, of straight strokes only. `l`: where on its sheet, `px`: how
// wide a pixel is there: the hull's in the pictures' unit, 1.296 m (forms::teltak::shape::SCALE), its inside's in metres.

// What a place of a surface is, its detail worked out: its colour, the way out of it, how rough it is, how much of it is bare metal, how much of the light all round comes to it (less in
// a hollow), how much of a lamp's or of the star's (less behind what stands out).
struct Skin_ {
  col: vec3f,
  n: vec3f,
  rough: f32,
  metal: f32,
  open: f32,
  lit: f32,
}
// A face's own two ways, along what is laid on it and up it, in the ship's frame: how far one is taken by a step of one there.
struct SkinWays_ {
  along: vec3f,
  up: vec3f,
}
fn waysOf_(p: vec3f, l: vec2f) -> SkinWays_ {
  let px: vec3f = dpdx(p);
  let py: vec3f = dpdy(p);
  let lx: vec2f = dpdx(l);
  let ly: vec2f = dpdy(l);
  let turned: f32 = lx.x * ly.y - lx.y * ly.x;
  let one: f32 = select(1.0 / turned, 0.0, abs(turned) < 1e-14);
  return SkinWays_((px * ly.y - py * lx.y) * one, (py * lx.x - px * ly.x) * one);
}
// How far one goes on a face, by its own two ways, for each metre out of it or into it along `d`.
fn shifts_(w: SkinWays_, d: vec3f, n: vec3f) -> vec2f {
  return vec2f(dot(d, w.along) / max(dot(w.along, w.along), 1e-9), dot(d, w.up) / max(dot(w.up, w.up), 1e-9)) / max(dot(d, n), 0.22);
}
// A place turned aslant, before a noise is asked of it: along that one's own grid its patches were blocks.
fn skinSlant_(p: vec3f) -> vec3f {
  return vec3f(0.80 * p.x + 0.60 * p.y, 0.48 * p.y - 0.64 * p.x + 0.60 * p.z, 0.80 * p.z - 0.36 * p.y + 0.48 * p.x);
}

// What a lamp gives back off a rough face, against what falls square on it: the narrower and the brighter the smoother that is.
fn lobe_(n: vec3f, v: vec3f, to: vec3f, rough: f32) -> f32 {
  let h: vec3f = normalize(v + to);
  let a: f32 = rough * rough;
  let nh: f32 = max(dot(n, h), 0.0);
  let vh: f32 = max(dot(v, h), 0.0);
  let d: f32 = nh * nh * (a * a - 1.0) + 1.00001;
  return max(dot(n, to), 0.0) * a * a / (4.0 * d * d * max(vh * vh, 0.1) * (a + 0.5));
}
// How much of what is all round it a face gives back: `f0` looked at square, all of it along it, less where it is rough.
fn mirrors_(f0: vec3f, rough: f32, nv: f32) -> vec3f {
  let r: vec4f = rough * vec4f(-1.0, -0.0275, -0.572, 0.022) + vec4f(1.0, 0.0425, 1.04, -0.04);
  let a: f32 = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
  return f0 * (r.z - 1.04 * a) + r.w + 1.04 * a;
}
// As rough as it is, and as much more as a pixel holds of its bends: no spark comes and goes from afar.
fn rougher_(rough: f32, n: vec3f) -> f32 {
  let x: vec3f = dpdx(n);
  let y: vec3f = dpdy(n);
  let a: f32 = rough * rough;
  return sqrt(sqrt(min(a * a + min(0.5 * (dot(x, x) + dot(y, y)), 0.18), 1.0)));
}

// A plate's edges, of one so long and so high: its rim rubbed bare, here more, there hardly; the dirt that stays just within; which way it is rounded there.
struct SkinRim_ {
  bare: f32,
  dirt: f32,
  lean: vec2f,
}
fn rim_(l: vec2f, size: vec2f, p: vec3f, px: f32) -> SkinRim_ {
  if (size.x > 900.0) {
    return SkinRim_(0.0, 0.0, vec2f(0.0));
  }
  let a: vec2f = min(l, size - l);
  let e: f32 = max(min(a.x, a.y), 0.0);
  let to: vec2f = select(vec2f(0.0, sign(l.y - 0.5 * size.y)), vec2f(sign(l.x - 0.5 * size.x), 0.0), a.x < a.y);
  // (None on what is no wider than its own rim.)
  let whole: f32 = smoothstep(0.012, 0.035, min(size.x, size.y));
  let own: f32 = metalNoise_(p * 5.3 + 2.0).w;
  let fine: f32 = mix(0.5, metalNoise_(p * 47.0).w, smoothstep(0.016, 0.006, px));
  let wide: f32 = mix(0.0010, 0.0052, own * own) * (0.5 + fine);
  let bare: f32 = smoothstep(wide + 0.5 * px, 0.4 * wide - 0.5 * px, e) * min(1.0, 1.6 * wide / px) * whole;
  let dirt: f32 = smoothstep(0.034, 0.003, e) * (0.35 + 0.9 * own * fine) * smoothstep(0.020, 0.006, px) * (1.0 - bare) * whole;
  return SkinRim_(bare, dirt, to * 0.55 * smoothstep(0.0050, 0.0, e) * smoothstep(0.0045, 0.0018, px) * whole);
}
// Metal that was worked and has aged: satin where it is clean, duller and of another tone (`dull`) in soft patches, scratched and rubbed as the gate is, its plate's edges bare.
// `rough`: how rough it is clean, and dull.
fn worked_(col: vec3f, n: vec3f, p: vec3f, m: Metal_, rim: SkinRim_, w: SkinWays_, px: f32, dull: vec3f, rough: vec2f) -> Skin_ {
  let a: vec3f = skinSlant_(p);
  let small: f32 = mix(0.5, metalNoise_(a * 31.0 + 9.0).w, smoothstep(0.02, 0.008, px));
  let old: f32 = smoothstep(0.38, 0.72, 0.46 * metalNoise_(a * 2.7 + 2.0).w + 0.34 * metalNoise_(a * 8.3 + 5.0).w + 0.20 * small);
  var tone: vec3f = col * mix(vec3f(1.05), dull, old) * (1.0 + 0.6 * (m.tones_ - 1.0)) * (1.0 - 0.38 * rim.dirt);
  tone = mix(tone, col * 1.40, 0.7 * rim.bare);
  let how: f32 = clamp(mix(rough.x, rough.y, old) - 0.14 * (m.rubs_ - RUBBED_) + 0.14 * rim.dirt - 0.05 * rim.bare, 0.16, 0.9);
  let out: vec3f = normalize(metalOut_(n, 0.9 * m.slope) + w.along * rim.lean.x + w.up * rim.lean.y);
  return Skin_(tone, out, how, mix(0.92, 0.62, old) * (1.0 - 0.3 * rim.dirt), 1.0 - 0.3 * rim.dirt, 1.0);
}

// What a pixel of an inlay is: its colour's share, how far it is a groove, which way its face leans on its sheet, how high it stands there, 0 to 1, a number of its plate's own.
struct Inlay_ {
  tone: f32,
  groove: f32,
  lean: vec2f,
  high: f32,
  own: f32,
}

fn inlayHash_(p: vec2f) -> vec2f {
  let q: vec3f = fract(vec3f(p.xyx) * vec3f(0.1031, 0.1030, 0.0973));
  let r: vec3f = q + dot(q, q.yzx + 33.33);
  return fract((r.xx + r.yz) * r.zy);
}
// A side of a plate: how far in from it a place is, m; the way in from it.
fn inlaySide_(p: vec2f, a: vec2f, b: vec2f) -> vec3f {
  let w: vec2f = normalize(b - a);
  let n: vec2f = vec2f(-w.y, w.x);
  return vec3f(dot(p - a, n), n);
}
// The three-cornered plate a place is on: its three sides, two numbers of its own.
struct InlayPlate_ {
  a: vec3f,
  b: vec3f,
  c: vec3f,
  own: vec2f,
}
// The corners of a net of longish squares, each moved a little; no more than leaves both halves of every square the right way round.
fn inlayCorner_(i: vec2f) -> vec2f {
  return (i + 0.24 * (2.0 * inlayHash_(i) - 1.0)) * vec2f(0.66, 0.40);
}
// Each square is cut from corner to corner, one way or the other.
fn inlayPlate_(p: vec2f) -> InlayPlate_ {
  let i: vec2f = floor(p / vec2f(0.66, 0.40));
  for (var k: i32 = 0; k < 9; k++) {
    let g: vec2f = i + vec2f(f32(k % 3 - 1), f32(k / 3 - 1));
    let a: vec2f = inlayCorner_(g);
    let b: vec2f = inlayCorner_(g + vec2f(1.0, 0.0));
    let c: vec2f = inlayCorner_(g + vec2f(1.0, 1.0));
    let d: vec2f = inlayCorner_(g + vec2f(0.0, 1.0));
    let own: vec2f = inlayHash_(g + 71.7);
    let rising: bool = own.x < 0.5;
    let q: vec2f = select(d, c, rising);
    let r: vec2f = select(b, a, rising);
    let one: InlayPlate_ = InlayPlate_(inlaySide_(p, a, b), inlaySide_(p, b, q), inlaySide_(p, q, a), fract(own * 7.31));
    if (min(one.a.x, min(one.b.x, one.c.x)) >= 0.0) {
      return one;
    }
    let other: InlayPlate_ = InlayPlate_(inlaySide_(p, r, c), inlaySide_(p, c, d), inlaySide_(p, d, r), fract(own * 13.7));
    if (min(other.a.x, min(other.b.x, other.c.x)) >= 0.0) {
      return other;
    }
  }
  return InlayPlate_(vec3f(0.0, 1.0, 0.0), vec3f(0.0, 1.0, 0.0), vec3f(0.0, 1.0, 0.0), vec2f(0.5));
}
// A groove so wide, m, its border so far off; no thinner than a pixel, but then as much fainter.
fn grooved_(far: f32, wide: f32, px: f32) -> f32 {
  let w: f32 = max(wide, 0.6 * px);
  return smoothstep(w + 0.6 * px, max(w - 0.6 * px, 0.0), far) * min(1.0, wide / w);
}
// Three-cornered plates parted by thin grooves, as leaded glass: on its back, along its ridge, on its nose. Each lies a little aslant, as set by hand, and is rounded to its edges.
fn leaded_(l: vec2f, px: f32) -> Inlay_ {
  let p: vec2f = vec2f(0.94 * l.x + 0.34 * l.y, 0.94 * l.y - 0.34 * l.x) / 1.35;
  let a: InlayPlate_ = inlayPlate_(p);
  var side: vec3f = a.a;
  if (a.b.x < side.x) {
    side = a.b;
  }
  if (a.c.x < side.x) {
    side = a.c;
  }
  let deep: f32 = side.x * 1.35;
  let g: f32 = grooved_(deep, 0.013, px);
  let near: f32 = smoothstep(0.02, 0.006, px);
  let round_: f32 = smoothstep(0.075, 0.010, deep);
  let lean: vec2f = -0.55 * side.yz * round_ * round_ * (1.0 - g) * near + 0.09 * (a.own - 0.5) * smoothstep(0.12, 0.03, px);
  return Inlay_(1.0 + 0.30 * (a.own.y - 0.5), g, vec2f(0.94 * lean.x - 0.34 * lean.y, 0.34 * lean.x + 0.94 * lean.y), 1.0 - round_ * round_, a.own.x);
}
// Rounds of bent strokes one over another, straight bars across them: on its other gold. Each stroke stands out rounded, a groove between two.
fn inlay_(l: vec2f, px: f32) -> Inlay_ {
  let i: vec2f = floor(l / 0.56);
  var first: f32 = -1.0;
  var far: f32 = 1.0;
  var way: vec2f = vec2f(1.0, 0.0);
  var tone: f32 = 0.5;
  // (The uppermost round that reaches here: six strokes, one round the other.)
  for (var k: i32 = 0; k < 9; k++) {
    let g: vec2f = i + vec2f(f32(k % 3 - 1), f32(k / 3 - 1));
    let own: vec2f = inlayHash_(g + 3.7);
    let to: vec2f = l - (g + 0.5 + 0.30 * (own - 0.5)) * 0.56;
    let r: f32 = length(to);
    let own1: f32 = fract(own.x * 9.13 + own.y * 5.71);
    // (One half of each lies over all others, its other half under them: no whole round is seen, only bows.)
    let faces: f32 = 6.2832 * fract(own1 * 17.3);
    let over: f32 = own1 + select(0.0, 1.0, dot(to, vec2f(cos(faces), sin(faces))) > 0.03);
    if (r < 0.60 && over > first) {
      first = over;
      let t: f32 = fract(r / 0.09);
      far = min(t, 1.0 - t) * 0.09;
      way = to / max(r, 1e-4) * sign(t - 0.5);
      tone = fract(own1 * 7.7 + 0.31 * floor(r / 0.09));
    }
  }
  // (The bars over them, one in most squares of a wider net, leaning one way or the other: two that meet make an arrow's head.)
  let j: vec2f = floor(l / vec2f(0.62, 0.74));
  first = -1.0;
  for (var k: i32 = 0; k < 9; k++) {
    let g: vec2f = j + vec2f(f32(k % 3 - 1), f32(k / 3 - 1));
    let own: vec2f = inlayHash_(g + 41.3);
    let over: f32 = fract(own.x * 5.3 + own.y * 8.9);
    if (over < 0.30) { continue; }
    let turn: f32 = select(select(1.5708, 0.72, own.x < 0.66), 2.42, own.x < 0.36) + 0.16 * (own.y - 0.5);
    let to: vec2f = l - (g + 0.5 + 0.2 * (own.yx - 0.5)) * vec2f(0.62, 0.74);
    let c: vec2f = vec2f(cos(turn), sin(turn));
    let q: vec2f = vec2f(dot(to, c), dot(to, vec2f(-c.y, c.x)));
    let edge: vec2f = vec2f(0.42, 0.052) - abs(q);
    if (min(edge.x, edge.y) > 0.0 && over > first) {
      first = over;
      far = min(edge.x, edge.y);
      way = select(c * sign(q.x), vec2f(-c.y, c.x) * sign(q.y), edge.y < edge.x);
      tone = 0.8;
    }
  }
  let g1: f32 = grooved_(far, 0.009, px);
  // (Round from its crown to its groove, as a cord is.)
  let off: f32 = clamp(1.0 - far / 0.046, 0.0, 1.0);
  let lean: f32 = 0.85 * off * off * (1.0 - g1) * smoothstep(0.02, 0.006, px);
  return Inlay_(1.0 + 0.20 * (tone - 0.5), g1, lean * way, sqrt(max(1.0 - off * off, 0.0)), tone);
}
// The signs in its side windows: strokes along and across, on a net, two in three of them there; how much one is there.
fn signs_(l: vec2f, px: f32) -> f32 {
  let p: vec2f = l / 0.052;
  let i: vec2f = floor(p);
  let f: vec2f = p - i;
  let here: vec2f = inlayHash_(i);
  let right: vec2f = inlayHash_(i + vec2f(1.0, 0.0));
  let over: vec2f = inlayHash_(i + vec2f(0.0, 1.0));
  var far: f32 = 1.0;
  if (here.x < 0.62) { far = min(far, f.y); }
  if (over.x < 0.62) { far = min(far, 1.0 - f.y); }
  if (here.y < 0.62) { far = min(far, f.x); }
  if (right.y < 0.62) { far = min(far, 1.0 - f.x); }
  return mix(0.38, 1.0 - smoothstep(0.16, 0.16 + max(0.08, px / 0.035), far), smoothstep(0.045, 0.015, px));
}
// How far down its bars one looks into a side window, whose signs stand out of a dark pane: 0 on a bar's top, up to 1 on the pane. `look`: how far one goes on it for each metre in.
const BARS_: f32 = 0.030;
fn barsDeep_(l: vec2f, px: f32, look: vec2f) -> f32 {
  for (var k: i32 = 0; k < 6; k++) {
    let t: f32 = f32(k) / 6.0;
    if (signs_(l + look * BARS_ * t, px) > 0.5) {
      return t;
    }
  }
  return 1.0;
}
// The hull's stone of a metal (the owner, 2026-12-27: "more detailed... right now it looks too "cartoony""): soft patches metres wide, paler here, a little ochre there, a blue violet
// elsewhere, never an edge to one; streaks down its steep sides; rubbed and scratched as the gate is; pitted.
fn hullStone_(col: vec3f, n: vec3f, p: vec3f, m: Metal_, px: f32) -> Skin_ {
  let a: vec3f = skinSlant_(p);
  let pale: f32 = smoothstep(0.36, 0.66, 0.44 * metalNoise_(a * 0.23 + 1.0).w + 0.34 * metalNoise_(a * 0.71 + 3.0).w + 0.22 * metalNoise_(a * 2.1 + 11.0).w);
  let ochre: f32 = smoothstep(0.48, 0.74, 0.6 * metalNoise_(a * 0.37 + 21.0).w + 0.4 * metalNoise_(a * 1.3 + 4.0).w);
  let violet: f32 = smoothstep(0.50, 0.76, 0.6 * metalNoise_(a * 0.29 + 37.0).w + 0.4 * metalNoise_(a * 0.97 + 15.0).w);
  let steep: f32 = 1.0 - abs(n.y);
  let run_: f32 = metalNoise_(vec3f(2.9 * a.x, 0.31 * p.y, 2.9 * a.z) + 7.0).w + 0.5 * metalNoise_(vec3f(9.7 * a.x, 0.7 * p.y, 9.7 * a.z) + 2.0).w - 0.75;
  // (Pits: some a finger wide, more as wide as a grain of rice.)
  let there: f32 = smoothstep(0.013, 0.005, px);
  var pit: f32 = 0.0;
  var slope: vec3f = m.slope;
  if (there > 0.0) {
    let wide: vec4f = metalNoise_(a * 27.0 + 6.0);
    let fine: vec4f = metalNoise_(a.yzx * 83.0 + 1.0);
    let near: f32 = smoothstep(0.005, 0.002, px);
    let one: f32 = smoothstep(0.78, 0.97, wide.w) * there;
    let two: f32 = smoothstep(0.74, 0.96, fine.w) * near;
    pit = max(one, 0.8 * two);
    slope += (0.035 * there - 0.07 * one) * wide.xyz - 0.06 * two * fine.zxy;
  }
  let tint: vec3f = mix(vec3f(1.0), vec3f(1.13, 1.02, 0.86), 0.62 * ochre) * mix(vec3f(1.0), vec3f(0.88, 0.91, 1.08), 0.55 * violet);
  let light: f32 = (0.90 + 0.20 * pale) * (1.0 + 0.55 * (m.tones_ - 1.0)) * (1.0 + 0.14 * run_ * steep) * (1.0 - 0.17 * pit);
  let rough: f32 = clamp(0.58 - 0.09 * (m.rubs_ - RUBBED_) - 0.08 * (pale - 0.5) + 0.1 * pit, 0.44, 0.9);
  return Skin_(col * tint * light, metalOut_(n, slope), rough, 0.26, 1.0 - 0.2 * pit, 1.0);
}
// A line that stands out of the hull, round over: so far from its middle, -1 to 1, so wide a pixel is against half its width.
fn skinRidge_(s: Skin_, across: f32, up: vec3f, px: f32) -> Skin_ {
  let x: f32 = clamp(across, -1.0, 1.0);
  let near: f32 = smoothstep(1.2, 0.3, px);
  let n: vec3f = normalize(s.n * (1.0 - 0.55 * x * x * near) + normalize(up) * 0.85 * x * near);
  // (Rubbed bare along its crown, dark where it meets the hull.)
  let foot: f32 = smoothstep(0.62, 1.0, abs(x)) * near;
  return Skin_(s.col * mix(1.0, 1.12 - 0.42 * foot, near), n, s.rough - 0.08 * near * (1.0 - x * x), s.metal, s.open * (1.0 - 0.55 * foot), 1.0);
}
// An inlay's old gold: each plate or stroke of a hue of its own, a little greener or redder, dark in its grooves.
fn agedGold_(col: vec3f, g: Inlay_, s: Skin_) -> Skin_ {
  let hue: vec3f = mix(vec3f(1.06, 0.98, 0.90), vec3f(0.95, 1.02, 1.04), g.own);
  let low: f32 = 1.0 - g.high;
  return Skin_(mix(s.col * g.tone * hue * (1.0 - 0.34 * low * low), col * vec3f(0.20, 0.18, 0.16), 0.9 * g.groove), s.n, mix(s.rough, 0.8, g.groove), s.metal * (1.0 - g.groove), (1.0 - 0.75 * g.groove) * (1.0 - 0.35 * low * low), 1.0 - 0.5 * g.groove);
}
