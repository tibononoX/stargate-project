//! uses: bound

// The near ground as it is kept (draw/src/rings.rs): painted from straight above into rings round whoever walks, each twice as wide and half as fine as the
// one inside it; each of its sixteen tiles at its own place of the chart, wrapped round, so that walking paints only what comes in. The part of each ring
// that is painted, on the chart, m (its least x and z, its most); the width of one of its points, m (x), 0 where none is.
struct Rings { held: array<vec4f, 6>, points: array<vec4f, 6> }
@group(3) @binding(42) var<uniform> rings: Rings;
// Its colour (the root of half of it); how its bumps tilt it (x and z, by four, about a half), how high they stand (0 to 1), how deep (m, by four); how
// wet it is, and how much of a wood stands over it.
@group(3) @binding(43) var u_ringColour: texture_2d_array<f32>;
@group(3) @binding(44) var u_ringShape: texture_2d_array<f32>;
@group(3) @binding(45) var u_ringMore: texture_2d_array<f32>;

const RING_SIDE_ = 2048.0;

// Which ring a place of the chart is read from, a pixel there `narrow` m across its narrow way: the finest painted one that holds it and whose points are
// no finer than half of that (the sampler reads along the pixel's long way). -1: none: it is worked out there as it was before.
fn ringFor(p: vec2f, narrow: f32) -> i32 {
  for (var k = 0; k < 6; k++) {
    let r = rings.held[k];
    let t = rings.points[k].x;
    // (A few points in from its edge: what reads it reaches as far along the pixel's long way.)
    let in_ = 24.0 * t;
    if (t > 0.0 && all(p > r.xy + in_) && all(p < r.zw - in_) && (2.0 * t >= narrow || k == 5)) { return k; }
  }
  return -1;
}
fn ringUv(k: i32, p: vec2f) -> vec2f { return p / (RING_SIDE_ * rings.points[k].x); }
// Read as a pixel sees it, dx and dy its steps on the chart, m.
fn ringColour(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
  let s = 1.0 / (RING_SIDE_ * rings.points[k].x);
  return textureSampleGrad(u_ringColour, paint, ringUv(k, p), k, dx * s, dy * s);
}
fn ringShape(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
  let s = 1.0 / (RING_SIDE_ * rings.points[k].x);
  return textureSampleGrad(u_ringShape, paint, ringUv(k, p), k, dx * s, dy * s);
}
fn ringMore(k: i32, p: vec2f) -> vec2f { return textureSampleLevel(u_ringMore, turned, ringUv(k, p), k, 0.0).xy; }
// Its bumps' height alone, at a place: what its depth is stepped through.
fn ringHigh(k: i32, p: vec2f) -> f32 { return textureSampleLevel(u_ringShape, turned, ringUv(k, p), k, 0.0).z; }
