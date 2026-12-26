//! uses: bark, bound, climbers, herbs, made/blocks, made/flora, shrubs, stones/looked

// What the small families show from a pace or two (docs/rust-plan/22-how-plants-look, PL6), over their colour: the folds and veins of a big leaf, a frond, a
// climber's leaves; a rope's and dead wood's strands, by the bark's picture of strings. All of it about their plain colour and gone where it would be
// finer than a pixel: far off, and in their pictures, they are as they were.

// How near a leaf is seen, 1 to 0, by how much of its length a pixel is.
fn upClose_(uv: vec2f, long_: f32) -> f32 {
  return 1.0 - smoothstep(0.04, 0.11, length(vec2f(dpdx(uv.x), dpdy(uv.x))) / long_);
}
// A big leaf, one to its card: folded along its rib, its blade in low waves from vein to vein (so many a side). How light it is there, about 1.
fn foldedLeaf_(n: ptr<function, vec3f>, uv: vec2f, at: vec3f, veins: f32) -> f32 {
  let near_: f32 = upClose_(uv, 0.5);
  if (near_ <= 0.0) {
    return 1.0;
  }
  let y: f32 = abs(uv.y);
  leant_(n, vec2f(0.0, 0.24 * near_ * select(1.0, -1.0, uv.y < 0.0)), uv, at);
  return 1.0 + near_ * vein_(veins * (uv.x - 0.22 * y - 0.14 * y * y), y);
}
// How much lighter a leaf is on one of its side veins, one at each whole `wave`: thin, fainter to its edge (`y` 0 at its rib, 1), gone where a few pixels
// hold two of them; between them, a little darker, so that the whole is as light as without.
fn vein_(wave: f32, y: f32) -> f32 {
  let px: f32 = fwidth(wave);
  let off: f32 = 0.5 - abs(fract(wave) - 0.5);
  return (0.11 * smoothstep(0.07 + px, 0.0, off) - 0.012) * (1.0 - 0.8 * y) * (1.0 - smoothstep(0.12, 0.3, px));
}
// A leaf cut into leaflets, `strip` counting them along it: each folded along its own middle, the whole a little along its rib.
fn foldedFrond_(n: ptr<function, vec3f>, uv: vec2f, at: vec3f, strip: f32) {
  let near_: f32 = upClose_(uv, 1.0) * (1.0 - smoothstep(0.2, 0.5, fwidth(strip)));
  if (near_ > 0.0) {
    leant_(n, near_ * vec2f(select(0.3, -0.3, fract(strip) < 0.5), 0.14 * select(1.0, -1.0, uv.y < 0.0)), uv, at);
  }
}
fn foldedHerb_(m: i32, n: ptr<function, vec3f>, uv: vec2f, at: vec3f) {
  if (m != 60) {
    return;
  }
  if (tr.u_leafA.x < 0.5) {
    _ = foldedLeaf_(n, uv, at, 7.0);
    return;
  }
  let on_: vec2f = frondAt_(uv);
  foldedFrond_(n, uv, at, on_.x * tr.u_leafA.x - 0.9 * on_.y);
}
// A climber's leaves, by which of its card's a point is in: folded, veined, a few of them browned.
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
    c *= 1.0 + near_ * vein_(select(4.0, 5.0, one) * (q.x - 0.2 * y - 0.12 * y * y) + 0.37 * f32(i), min(y, 1.0));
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
