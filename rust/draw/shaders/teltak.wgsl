//! uses: metal, noised

// The Tel'tak's paints (forms::teltak, docs/TELTAK_PLAN.md): its stone of a hull, the gold of its inlays, the signs in its side windows, its inside and the light there. The gold's pattern and the
// signs are the game's own, of straight strokes only. `l`: where on its sheet, m; `px`: how wide a pixel is there, m.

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
// Three-cornered plates parted by grooves; most are cut again by finer strokes, straight along one of their sides or one plate within another.
fn inlay_(l: vec2f, px: f32) -> Inlay_ {
  let p: vec2f = vec2f(0.94 * l.x + 0.34 * l.y, 0.94 * l.y - 0.34 * l.x);
  let a: InlayPlate_ = inlayPlate_(p);
  var side: vec3f = a.a;
  if (a.b.x < side.x) {
    side = a.b;
  }
  if (a.c.x < side.x) {
    side = a.c;
  }
  let deep: f32 = side.x;
  var run: vec3f = side;
  if (a.own.x < 0.6) {
    run = select(select(a.c, a.b, a.own.y < 0.66), a.a, a.own.y < 0.33);
  }
  let some: f32 = step(a.own.x, 0.86);
  let apart_: f32 = 0.066;
  let t: f32 = fract(run.x / apart_);
  // (None right by the plate's own edge: that has its groove.)
  let fine: f32 = select(min(t, 1.0 - t) * apart_, 1.0, run.x < 0.5 * apart_);
  let g1: f32 = grooved_(deep, 0.012, px);
  let g2: f32 = 0.85 * some * grooved_(fine, 0.0065, px);
  let shown: f32 = smoothstep(0.02, 0.006, px);
  let round1: f32 = smoothstep(0.045, 0.015, deep) * (1.0 - g1);
  let round2: f32 = some * smoothstep(0.026, 0.010, fine) * (1.0 - g2) * sign(0.5 - t);
  let tone: f32 = 1.0 + 0.24 * (a.own.y - 0.5);
  let lean: vec2f = -(0.45 * side.yz * round1 + 0.35 * run.yz * round2) * shown;
  return Inlay_(tone, max(g1, g2), vec2f(0.94 * lean.x - 0.34 * lean.y, 0.34 * lean.x + 0.94 * lean.y));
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
// The writing on the gold inside: signs one under another in upright bands, a raised rule between two bands; how high it stands there, 0 to 1. Each sign strokes of
// its own on a net of four by five.
fn script_(l: vec2f, px: f32) -> f32 {
  let size: vec2f = vec2f(0.105, 0.125);
  let p: vec2f = l / size;
  let i: vec2f = floor(p);
  let f: vec2f = p - i;
  let rule: f32 = 1.0 - smoothstep(0.05, 0.05 + max(0.03, px / size.x), min(f.x, 1.0 - f.x));
  let q: vec2f = (f - vec2f(0.16, 0.1)) / vec2f(0.68, 0.8) * vec2f(4.0, 5.0);
  var there: f32 = 0.0;
  if (q.x > 0.0 && q.x < 4.0 && q.y > 0.0 && q.y < 5.0) {
    let c: vec2f = floor(q);
    let e: vec2f = abs(q - c - 0.5);
    let on: f32 = step(inlayHash_(i * 7.0 + c + 3.0).x, 0.52);
    let soft: f32 = max(0.10, px / 0.02);
    there = on * (1.0 - smoothstep(0.46 - soft, 0.46, max(e.x, e.y)));
  }
  return mix(0.45, max(there, rule), smoothstep(0.03, 0.009, px));
}
// The light of its own lamps at a place inside, m in the ship's frame, on a face turned `n`, seen from `v`: what falls there (1: a lit room's), and what a polished
// face gives back. `power`: the hold's, the cockpit's.
struct RoomLit_ {
  falls: vec3f,
  shines: vec3f,
}
fn roomLit_(p: vec3f, n: vec3f, v: vec3f, power: vec2f) -> RoomLit_ {
  let warm: vec3f = vec3f(1.0, 0.83, 0.62);
  let blue: vec3f = vec3f(0.50, 0.62, 1.0);
  // (The hold's two and its rings' band; the pod room's two and the one on its pods; the cockpit's two.)
  var at: array<vec4f, 8> = array<vec4f, 8>(vec4f(1.25, 4.35, -1.99, 2.8), vec4f(-1.25, 4.35, -1.99, 2.8), vec4f(0.0, 2.62, -1.99, 1.5), vec4f(0.0, 4.60, 1.35, 3.6), vec4f(0.0, 4.45, 3.05, 3.4), vec4f(-0.75, 4.15, 1.75, 1.9), vec4f(0.0, 4.02, 5.45, 4.2), vec4f(0.0, 3.05, 6.7, 0.8));
  var falls: vec3f = vec3f(0.0);
  var shines: vec3f = vec3f(0.0);
  let r: vec3f = reflect(-v, n);
  let hold: bool = p.z < 0.145;
  for (var k: i32 = 0; k < 8; k++) {
    // (A wall stands between the hold and the rest.)
    if ((k < 3) != hold) { continue; }
    let d: vec3f = at[k].xyz - p;
    let far: f32 = dot(d, d);
    let way: vec3f = d / sqrt(max(far, 1e-4));
    let tint: vec3f = select(select(warm, vec3f(1.0, 0.5, 0.4), k == 7), blue, k == 2 || k == 5);
    let lit: vec3f = tint * select(power.x, power.y, k > 5) * at[k].w / (0.5 + far);
    // (Part of it comes off the walls: nothing in there is black.)
    falls += lit * (0.35 + 0.65 * max(dot(n, way), 0.0));
    shines += lit * pow(max(dot(r, way), 0.0), 40.0);
  }
  return RoomLit_(falls, shines);
}
// How much of the open hatch a polished floor gives back at a place inside, looked at along `r` from it: its shape, soft at its edges.
fn hatchBack_(p: vec3f, r: vec3f) -> f32 {
  if (r.x > -0.02) {
    return 0.0;
  }
  let q: vec3f = p + r * ((-1.95 - p.x) / r.x);
  let d: vec2f = abs(q.zy - vec2f(2.28, 3.05)) / vec2f(0.80, 0.80);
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
