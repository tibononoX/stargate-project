//! uses: bark, bound, climbers, herbs, inside_leaf, made/blocks, made/flora, shrubs, stones/looked

// What the small families show from a pace or two (docs/rust-plan/22-how-plants-look, PL6), over their colour: the folds of a big leaf, a frond, a
// climber's leaves, each with its painted inside (inside_leaf); a rope's and dead wood's strands, by the bark's picture of strings. All of it about their plain colour and gone where it would be
// finer than a pixel: far off, and in their pictures, they are as they were.

// How near a leaf is seen, 1 to 0, by how much of its length a pixel is.
fn upClose_(uv: vec2f, long_: f32) -> f32 {
  return 1.0 - smoothstep(0.04, 0.11, length(vec2f(dpdx(uv.x), dpdy(uv.x))) / long_);
}
// A big leaf, one to its card: folded along its rib, its inside by the picture it wears, so many along it. What its colour is times there.
fn foldedLeaf_(n: ptr<function, vec3f>, uv: vec2f, at: vec3f, which: i32, tiles: f32) -> vec3f {
  let near_: f32 = upClose_(uv, 0.5);
  if (near_ > 0.0) {
    leant_(n, vec2f(0.0, 0.24 * near_ * select(1.0, -1.0, uv.y < 0.0)), uv, at);
  }
  return cardInside_(which, n, uv, at, tiles);
}
// A leaf cut into leaflets, `strip` counting them along it: each folded along its own middle, the whole a little along its rib. What its colour is times there.
fn foldedFrond_(n: ptr<function, vec3f>, uv: vec2f, at: vec3f, which: i32, strip: f32) -> vec3f {
  let near_: f32 = upClose_(uv, 1.0) * (1.0 - smoothstep(0.2, 0.5, fwidth(strip)));
  if (near_ > 0.0) {
    leant_(n, near_ * vec2f(select(0.3, -0.3, fract(strip) < 0.5), 0.14 * select(1.0, -1.0, uv.y < 0.0)), uv, at);
  }
  return stripInside_(which, n, uv, at, strip);
}
fn foldedHerb_(m: i32, n: ptr<function, vec3f>, uv: vec2f, at: vec3f) -> vec3f {
  if (m != 60) {
    return vec3f(1.0);
  }
  if (tr.u_leafA.x < 0.5) {
    return foldedLeaf_(n, uv, at, LADDER_, 1.4);
  }
  let on_: vec2f = frondAt_(uv);
  return foldedFrond_(n, uv, at, PLEATED_, on_.x * tr.u_leafA.x - 0.9 * on_.y);
}
// A climber's leaves, by which of its card's a point is in: folded, their inside painted, a few of them browned.
fn foldedClimber_(mat: i32, n: ptr<function, vec3f>, uv: vec2f, at: vec3f, k: f32, colour: vec3f) -> vec3f {
  if (mat != 65 && mat != 66) {
    return colour;
  }
  var q: vec4f;
  let i: i32 = climbLeaf_(uv, k, &q);
  if (i == 20) {
    return colour;
  }
  let one: bool = uv.x >= 5.96;
  let near_: f32 = upClose_(uv, select(0.33, 1.0, one));
  var c: vec3f = colour;
  if (near_ > 0.0) {
    let y: f32 = q.y * select(3.2, 1.0, one);
    leant_(n, near_ * 0.3 * q.z * vec2f(-sin(q.w), cos(q.w)), uv, at);
    // (How wide its card's own measure is on it: nine leaves to a card of a third of its length, or a mat's, or one.)
    let way: vec2f = vec2f(cos(q.w), sin(q.w));
    let over: vec2f = vec2f(-way.y, way.x);
    let card: vec2f = vec2f(1.0, select(0.35, 1.0, one || uv.x < -0.2));
    let by: vec2f = select(vec2f(3.3, 4.8), vec2f(1.2, 0.5), one);
    let t: vec4f = insideAt_(select(LADDER_, LEATHERY_, mat == 66), vec2f(0.37 * f32(i) + 1.2 * q.x, 0.5 + 0.5 * q.z * min(y, 1.0)), by * vec2f(dot(dpdx(uv) * card, way), dot(dpdx(uv) * card, over)),
      by * vec2f(dot(dpdy(uv) * card, way), dot(dpdy(uv) * card, over)));
    leant_(n, -STEEP_ * (t.z * way + t.w * over), uv, at);
    c *= insideTone_(t);
  }
  if (uv.x < -0.2) {
    // (Of a mat, each lies its own way, seen as far as it is.)
    leant_(n, 0.42 * vec2f(cos(q.w), sin(q.w)), uv, at);
  }
  let old_: f32 = climbHash_(vec2f(f32(i) + 0.5, 7.0 + 61.0 * k));
  return worn_(c, select(0.0, smoothstep(0.1, -0.1, 1.2 - 9.0 * (old_ - 0.95) - q.x - q.y), old_ > 0.95));
}
// Strands along a stem, `round` pictures of them about it and one each `long_` m of it: how light it is there, about 1; leant by them.
fn stranded_(n: ptr<function, vec3f>, uv: vec2f, at: vec3f, round: f32, long_: f32, steep: f32) -> f32 {
  let by: vec2f = vec2f(round, 1.0 / long_);
  let t: vec4f = lookBy_u_looks(vec3f(uv * by, f32(BARKS_ + 4)), dpdx(uv) * by, dpdy(uv) * by);
  // (Not painted yet: plain.)
  if (t.z + t.w <= 0.0) {
    return 1.0;
  }
  leant_(n, -2.0 * steep * vec2f(t.z - 0.5, 0.3 * (t.w - 0.5)), uv, at);
  return (0.68 + 0.64 * t.x) * (0.74 + 0.42 * t.y);
}
