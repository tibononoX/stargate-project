//! uses: metal, noised

// The Tel'tak's paints (forms::teltak, docs/TELTAK_PLAN.md): its stone of a hull, the gold of its inlays, the signs in its side windows, its inside and the light there. The gold's pattern and the
// signs are the game's own, of straight strokes only. `l`: where on its sheet, `px`: how wide a pixel is there: the hull's in the pictures' unit, 1.32 m
// (forms::teltak::shape::SCALE), its inside's in metres.

// What a pixel of an inlay is: its colour's share, how far it is a groove, which way its face leans on its sheet.
struct Inlay_ {
  tone: f32,
  groove: f32,
  lean: vec2f,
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
// Three-cornered plates parted by thin grooves, as leaded glass: on its back, along its ridge, on its nose.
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
  let lean: vec2f = -0.45 * side.yz * smoothstep(0.05, 0.015, deep) * (1.0 - g) * smoothstep(0.02, 0.006, px);
  return Inlay_(1.0 + 0.30 * (a.own.y - 0.5), g, vec2f(0.94 * lean.x - 0.34 * lean.y, 0.34 * lean.x + 0.94 * lean.y));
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
  let g1: f32 = grooved_(far, 0.010, px);
  let round1: f32 = smoothstep(0.040, 0.012, far) * (1.0 - g1) * smoothstep(0.02, 0.006, px);
  return Inlay_(1.0 + 0.20 * (tone - 0.5), g1, 0.50 * way * round1);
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
// The writing on the gold inside: signs one under another in upright bands, a raised rule between two bands; how high it stands there, 0 to 1. Each sign a few
// strokes of its own: three lying one under another, an upright one.
fn stroke_(q: vec2f, at: vec2f, half: vec2f, soft: f32) -> f32 {
  let d: vec2f = abs(q - at) - half;
  return 1.0 - smoothstep(-soft, soft, max(d.x, d.y));
}
fn script_(l: vec2f, px: f32) -> f32 {
  let size: vec2f = vec2f(0.105, 0.088);
  let p: vec2f = l / size;
  let i: vec2f = floor(p);
  let f: vec2f = p - i;
  let soft: f32 = max(0.035, 0.7 * px / size.y);
  var there: f32 = stroke_(vec2f(min(f.x, 1.0 - f.x), 0.0), vec2f(0.0), vec2f(0.05, 1.0), soft);
  for (var k: i32 = 0; k < 3; k++) {
    let own: vec2f = inlayHash_(i * 3.0 + vec2f(f32(k), 7.0));
    if (own.x < 0.2) { continue; }
    let half: f32 = 0.10 + 0.19 * own.y;
    let mid: f32 = 0.18 + half + fract(own.x * 5.7) * (0.64 - 2.0 * half);
    there = max(there, stroke_(f, vec2f(mid, 0.24 + 0.26 * f32(k)), vec2f(half, 0.062), soft));
  }
  let own: vec2f = inlayHash_(i * 5.0 + 1.3);
  if (own.y > 0.25) {
    there = max(there, stroke_(f, vec2f(0.26 + 0.48 * own.x, 0.5), vec2f(0.035, 0.18 + 0.22 * fract(own.y * 7.3)), soft));
  }
  // (Too fine to tell apart from far: its mean.)
  return mix(0.42, there, smoothstep(0.05, 0.018, px));
}
// The light of its own lamps at a place inside, m in the ship's frame, on a face turned `n`, seen from `v`: what falls there (1: a lit room's), and what a polished
// face gives back. `power`: the hold's, the cockpit's.
struct RoomLit_ {
  falls: vec3f,
  shines: vec3f,
}
fn roomLit_(p: vec3f, n: vec3f, v: vec3f, power: vec2f) -> RoomLit_ {
  let warm: vec3f = vec3f(1.0, 0.89, 0.74);
  let blue: vec3f = vec3f(0.50, 0.62, 1.0);
  // (The hold's two and the four on its end walls; the pod room's two and the one on its pods; the cockpit's two; the passage's to its hatch.)
  var at: array<vec4f, 12> = array<vec4f, 12>(vec4f(1.25, 4.47, -1.94, 3.4), vec4f(-1.25, 4.47, -1.94, 3.4), vec4f(1.71, 2.92, -0.05, 0.12), vec4f(0.03, 2.92, -0.05, 0.12), vec4f(0.97, 2.92, -3.69, 0.12), vec4f(-0.97, 2.92, -3.69, 0.12), vec4f(0.0, 4.72, 1.40, 3.6), vec4f(0.0, 4.57, 3.50, 3.6), vec4f(-0.75, 4.27, 1.80, 1.9), vec4f(0.0, 4.55, 7.20, 5.0), vec4f(0.0, 3.37, 8.75, 0.8), vec4f(-2.44, 3.90, 3.10, 0.8));
  var falls: vec3f = vec3f(0.0);
  var shines: vec3f = vec3f(0.0);
  let r: vec3f = reflect(-v, n);
  let hold: bool = p.z < 0.198;
  for (var k: i32 = 0; k < 12; k++) {
    // (A wall stands between the hold and the rest.)
    if ((k < 6) != hold) { continue; }
    let d: vec3f = at[k].xyz - p;
    let far: f32 = dot(d, d);
    let way: vec3f = d / sqrt(max(far, 1e-4));
    let tint: vec3f = select(select(warm, vec3f(1.0, 0.5, 0.4), k == 10), blue, k == 8);
    let small: bool = k > 1 && k < 6;
    let lit: vec3f = tint * select(power.x, power.y, k == 9 || k == 10) * at[k].w / (select(0.5, 0.05, small) + far);
    // (Part of it comes off the walls: nothing in there is black.)
    falls += lit * (0.42 + 0.58 * max(dot(n, way), 0.0));
    let glint: f32 = max(dot(r, way), 0.0);
    shines += lit * (pow(glint, 40.0) + 0.16 * pow(glint, 7.0));
  }
  return RoomLit_(falls, shines);
}
// How much of the open hatch a polished floor gives back at a place inside, looked at along `r` from it: its shape, soft at its edges.
fn hatchBack_(p: vec3f, r: vec3f) -> f32 {
  if (r.x > -0.02) {
    return 0.0;
  }
  let q: vec3f = p + r * ((-1.95 - p.x) / r.x);
  let d: vec2f = abs(q.zy - vec2f(3.10, 3.06)) / vec2f(0.74, 0.98);
  return smoothstep(1.12, 0.86, max(max(d.x, d.y), (d.x + d.y) / 1.56));
}
// How much of the day a place inside sees through an opening of so many m², its middle there.
fn dayIn_(p: vec3f, n: vec3f, middle: vec3f, wide: f32) -> f32 {
  let d: vec3f = middle - p;
  let far: f32 = max(dot(d, d), 1e-3);
  return min(wide * (0.15 + 0.85 * max(dot(n, d / sqrt(far)), 0.0)) / (3.14159 * far + wide), 1.0);
}
// What the hull's stone makes of its colour, and the slope of its grain: soft clouds a metre or two wide, hardly rubbed, a grain; clean (the owner, 2026-12-25, of
// the jumper's: "more uniform, clean", then "a bit more grain").
struct HullStone_ {
  tone: vec3f,
  slope: vec3f,
}
fn hullStone_(p: vec3f, px: f32) -> HullStone_ {
  let m: Metal_ = metal_(0.7 * p + 5.0, 0.7 * px);
  let cloud: f32 = 0.6 * metalNoise_(p * 0.55 + 3.0).w + 0.4 * metalNoise_(p * 1.7 + 11.0).w;
  let light: f32 = 1.0 + 0.30 * (cloud - 0.5) + 0.42 * (m.tones_ - 1.0);
  return HullStone_(mix(vec3f(1.03, 1.0, 0.96), vec3f(0.97, 1.0, 1.04), cloud) * light, m.slope);
}
