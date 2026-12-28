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
// What shows of a surface from close by alone (the owner, 2026-12-28: "make them better resolution (some look a blurry from close right now)"): its grain, a few pixels wide however near one comes, down
// to half a millimetre, each size of it in its own place as the next one comes or goes. How it slopes, how high it is there about its mean. None from farther than one tells it from.
struct Close_ {
  slope: vec3f,
  high: f32,
}
fn close_(p: vec3f, px: f32) -> Close_ {
  let there: f32 = smoothstep(0.0050, 0.0020, px);
  if (there <= 0.0) {
    return Close_(vec3f(0.0), 0.0);
  }
  let size: f32 = log2(max(2.6 * px, 0.0005) / 0.0005);
  let k: f32 = floor(size);
  let t: f32 = size - k;
  let wide: f32 = 0.0005 * exp2(k);
  let a: vec3f = skinSlant_(p);
  let one: vec4f = metalNoise_(a / wide + 17.0 * k);
  let two: vec4f = metalNoise_(a / (2.0 * wide) + 17.0 * k + 17.0);
  let four: vec4f = metalNoise_(a / (4.0 * wide) + 17.0 * k + 34.0);
  let g: vec4f = 0.5 * ((1.0 - t) * one + two + t * four);
  return Close_(g.xyz * there, (g.w - 0.5) * there);
}
// Metal that was worked and has aged: satin where it is clean, duller and of another tone (`dull`) in soft patches, scratched and rubbed as the gate is, its plate's edges bare.
// `rough`: how rough it is clean, and dull.
fn worked_(col: vec3f, n: vec3f, p: vec3f, m: Metal_, rim: SkinRim_, w: SkinWays_, px: f32, dull: vec3f, rough: vec2f) -> Skin_ {
  let a: vec3f = skinSlant_(p);
  let small: f32 = mix(0.5, metalNoise_(a * 31.0 + 9.0).w, smoothstep(0.02, 0.008, px));
  let by: Close_ = close_(p, px);
  // (Its patches' edges worn by its grain, not blurred.)
  let old: f32 = smoothstep(0.40, 0.68, 0.46 * metalNoise_(a * 2.7 + 2.0).w + 0.34 * metalNoise_(a * 8.3 + 5.0).w + 0.20 * small + 0.12 * by.high);
  var tone: vec3f = col * mix(vec3f(1.05), dull, old) * (1.0 + 0.6 * (m.tones_ - 1.0)) * (1.0 + 0.24 * by.high) * (1.0 - 0.38 * rim.dirt);
  tone = mix(tone, col * 1.40, 0.7 * rim.bare);
  let how: f32 = clamp(mix(rough.x, rough.y, old) - 0.14 * (m.rubs_ - RUBBED_) + 0.14 * rim.dirt - 0.05 * rim.bare + 0.12 * by.high, 0.14, 0.9);
  let out: vec3f = normalize(metalOut_(n, 0.9 * m.slope + 0.05 * by.slope) + w.along * rim.lean.x + w.up * rim.lean.y);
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
  let lean: vec2f = -0.55 * side.yz * round_ * round_ * (1.0 - g) * near + 0.03 * (a.own - 0.5) * smoothstep(0.12, 0.03, px);
  return Inlay_(1.0 + 0.10 * (a.own.y - 0.5), g, vec2f(0.94 * lean.x - 0.34 * lean.y, 0.34 * lean.x + 0.94 * lean.y), 1.0 - round_ * round_, mix(0.5, a.own.x, 0.35));
}
// Strokes four abreast that run on and on, bending round one another, over one bundle and under the next: on its other gold (the owner, 2026-12-28: "rework too, so they're more seamless, and less
// "rugged""). Squares 0.4 wide, four strokes over each of their sides, wherever they go within: round two of its corners, the one over the other, or straight over it. So each stroke goes on in the next
// square, and ends nowhere but under another's edge, at a groove. The gold is one smooth sheet, its strokes flat, rounded over by their grooves alone.
fn inlay_(l: vec2f, px: f32) -> Inlay_ {
  // (Aslant over the inlay, drawn out a little here and there: no net is seen.)
  let turned: vec2f = vec2f(0.80 * l.x + 0.60 * l.y, 0.80 * l.y - 0.60 * l.x);
  let p: vec2f = (turned + 0.040 * sin(vec2f(4.1, 3.3) * turned.yx + 1.7 * sin(vec2f(1.9, 2.3) * turned + vec2f(0.4, 2.1)))) / 0.40;
  let i: vec2f = floor(p);
  let f: vec2f = p - i;
  let own: vec3f = strandsGo_(i);
  var far: f32 = 0.0;
  var way: vec2f = vec2f(1.0, 0.0);
  var edge: vec3f = vec3f(9.0, 1.0, 0.0);
  var to: f32 = 0.0;
  if (own.x > 0.5) {
    let up: bool = own.y > 0.5;
    to = select(f.y, f.x, up);
    way = select(vec2f(0.0, 1.0), vec2f(1.0, 0.0), up);
  } else {
    let over: vec2f = f - own.yz;
    let under: vec2f = f - 1.0 + own.yz;
    let r: f32 = length(over);
    let on_: vec2f = select(under, over, r < 1.0);
    to = length(on_);
    way = on_ / max(to, 1e-4);
    if (r >= 1.0) {
      edge = vec3f(r - 1.0, -over / r);
    }
  }
  let t: f32 = fract(4.0 * to);
  far = 0.25 * min(t, 1.0 - t);
  way *= sign(t - 0.5);
  // (The edges of what lies over the two next squares, where they come to their sides.)
  let s: vec2f = select(vec2f(-1.0), vec2f(1.0), f > vec2f(0.5));
  let beside: vec3f = strandEdge_(f, s.x, strandsGo_(i + vec2f(s.x, 0.0)));
  let above: vec3f = strandEdge_(f.yx, s.y, strandsGo_(i + vec2f(0.0, s.y)).xzy);
  edge = select(edge, beside, beside.x < edge.x);
  edge = select(edge, above.xzy, above.x < edge.x);
  if (edge.x < far) {
    far = edge.x;
    way = edge.yz;
  }
  far *= 0.40;
  let g: f32 = grooved_(far, 0.0075, px);
  let near: f32 = smoothstep(0.02, 0.006, px);
  let round_: f32 = smoothstep(0.024, 0.006, far);
  way = vec2f(0.80 * way.x - 0.60 * way.y, 0.80 * way.y + 0.60 * way.x);
  return Inlay_(1.0, g, 0.50 * way * round_ * round_ * (1.0 - g) * near, 1.0 - round_ * round_, 0.5);
}
// How the strokes of a square go: straight over it (x, 1), up it (y, 1) or along it; or round a corner (y, z), over those round the one across.
fn strandsGo_(i: vec2f) -> vec3f {
  let own: vec2f = inlayHash_(i + 3.7);
  if (own.x < 0.36) {
    return vec3f(1.0, step(0.5, own.y), 1.0 - step(0.5, own.y));
  }
  return vec3f(0.0, step(0.68, own.x), step(0.5, own.y));
}
// How near a place is to the edge of what lies over the next square, on side `s` of its own, and the way there: `go`, how that one's strokes go, the first of the two the one over that side.
fn strandEdge_(f: vec2f, s: f32, go: vec3f) -> vec3f {
  if (go.x > 0.5) {
    // (Straight, along that side.)
    return vec3f(select(9.0, select(f.x, 1.0 - f.x, s > 0.0), go.y > 0.5), s, 0.0);
  }
  // (Round a corner across from it: it but touches that side.)
  let to: vec2f = f - vec2f(s + go.y, go.z);
  let r: f32 = length(to);
  return vec3f(select(9.0, r - 1.0, (go.y > 0.5) == (s > 0.0)), -to / max(r, 1e-4));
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
  let by: Close_ = close_(p, px);
  // (Pits: some a finger wide, more as wide as a grain of rice; their edges as crisp as a pixel lets them be.)
  let there: f32 = smoothstep(0.013, 0.005, px);
  var pit: f32 = 0.0;
  var slope: vec3f = m.slope + 0.05 * by.slope;
  if (there > 0.0) {
    let wide: vec4f = metalNoise_(a * 27.0 + 6.0);
    let fine: vec4f = metalNoise_(a.yzx * 83.0 + 1.0);
    let near: f32 = smoothstep(0.005, 0.002, px);
    let one: f32 = smoothstep(0.86 - clamp(38.0 * px, 0.03, 0.10), 0.88 + clamp(38.0 * px, 0.03, 0.10), wide.w) * there;
    let two: f32 = smoothstep(0.84 - clamp(115.0 * px, 0.03, 0.11), 0.86 + clamp(115.0 * px, 0.03, 0.11), fine.w) * near;
    pit = max(one, 0.8 * two);
    slope += (0.035 * there - 0.07 * one) * wide.xyz - 0.06 * two * fine.zxy;
  }
  let tint: vec3f = mix(vec3f(1.0), vec3f(1.13, 1.02, 0.86), 0.62 * ochre) * mix(vec3f(1.0), vec3f(0.88, 0.91, 1.08), 0.55 * violet);
  let light: f32 = (0.90 + 0.20 * pale) * (1.0 + 0.55 * (m.tones_ - 1.0)) * (1.0 + 0.14 * run_ * steep) * (1.0 - 0.17 * pit) * (1.0 + 0.24 * by.high);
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
// An inlay's old gold: each plate hardly of a hue of its own, a little greener or redder; brown in its grooves.
fn agedGold_(col: vec3f, g: Inlay_, s: Skin_) -> Skin_ {
  let hue: vec3f = mix(vec3f(1.06, 0.98, 0.90), vec3f(0.95, 1.02, 1.04), g.own);
  let low: f32 = 1.0 - g.high;
  return Skin_(mix(s.col * g.tone * hue * (1.0 - 0.20 * low * low), col * vec3f(0.24, 0.19, 0.14), 0.92 * g.groove), s.n, mix(s.rough, 0.8, g.groove), s.metal * (1.0 - g.groove), (1.0 - 0.75 * g.groove) * (1.0 - 0.35 * low * low), 1.0 - 0.5 * g.groove);
}
