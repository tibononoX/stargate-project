//! uses: bound, made/bulges

// The near ground as it is kept (draw/src/rings.rs): painted from straight above into rings round whoever walks, each twice as wide and half as fine as the
// one inside it; each of its sixteen tiles at its own place of the chart, wrapped round, so that walking paints only what comes in. The part of each ring
// that is painted, on the chart, m (its least x and z, its most); the width of one of its points, m (x), 0 where none is, less than 0 where the ring was
// left unpainted for being too fine to be seen from so high, and is not whole again yet.
struct Rings { held: array<vec4f, 6>, points: array<vec4f, 6> }
@group(3) @binding(42) var<uniform> rings: Rings;
// Its colour (the root of half of it), and how its bumps tilt it up, asked for on steep ground alone; how they tilt it along (x and z), how high they stand
// (0 to 1), how deep (m, by four); how wet it is, and how much of a wood stands over it. What tilts, by four, about a half.
@group(3) @binding(43) var u_ringColour: texture_2d_array<f32>;
@group(3) @binding(44) var u_ringShape: texture_2d_array<f32>;
@group(3) @binding(45) var u_ringMore: texture_2d_array<f32>;

const RING_SIDE_ = 2048.0;

// A chance for each square of the chart, 0 to 1.
fn ringChance(p: vec2f) -> f32 {
  let c = vec2u(vec2i(floor(p)));
  var h = (c.x * 374761393u) ^ (c.y * 668265263u);
  h = (h ^ (h >> 13u)) * 1274126177u;
  return f32((h ^ (h >> 16u)) & 0xffffu) / 65536.0;
}
// Which ring a place of the chart is read from, a pixel there `narrow` m across its narrow way: the finest painted one that holds it and whose points are
// no finer than half of that (the sampler reads along the pixel's long way). -1: none: it is worked out there as it was before; so too where the ring to read
// is one left unpainted, never a coarser one in its place.
fn ringFor(p: vec2f, narrow: f32) -> i32 {
  for (var k = 0; k < 6; k++) {
    let r = rings.held[k];
    let t = abs(rings.points[k].x);
    // (A few points in from its edge: what reads it reaches as far along the pixel's long way. Then the next, coarser one takes over point by point across
    // two hundred and thirty more (a few of them under the finer one's own such band: read there from two rings on), by chance, its bumps lower than the finer one's: where they met along a line, it was seen on snow, thin and straight, ticket 98; across a hundred, on scree from 14 m up.)
    let in_ = select(24.0 + 232.0 * ringChance(p / max(4.0 * t, 1e-6)), 24.0, k == 5) * t;
    if (t > 0.0 && all(p > r.xy + in_) && all(p < r.zw - in_) && (2.0 * t >= narrow || k == 5)) { return select(-1, k, rings.points[k].x > 0.0); }
  }
  return -1;
}
// The ring to read a place's relief from: `k`, or the next, coarser one where what is seen through that relief, or what may shade it, lies past `k`'s edge (`a`, `b`: how
// far each may reach). Past it comes its other side, a tile kept for eight metres away: read there, a few points in a line by the gate were black
// (world 66, 2026-12-25).
fn ringPast_(k: i32, a: vec2f, b: vec2f) -> i32 {
  if (k < 0 || k > 4 || rings.points[k + 1].x <= 0.0) { return k; }
  let r = rings.held[k];
  let in_ = 4.0 * rings.points[k].x;
  return select(k + 1, k, all(min(a, b) > r.xy + in_) && all(max(a, b) < r.zw - in_));
}
// Whether a rock's lip of soil (made/bulges moundAt) may be met from a place of the chart, `off` m from the eye: one of its square's four stands over 1.5 mm
// somewhere on the way a pixel's ray goes there, from as high as the lip (nearer the eye) down through the ground's depth (farther), or from there up towards the
// sun (0.5 m each way at the most). None past where they end (stonesEnd_). Where one may, the lip is stood on what is kept (`stoodAt_`) and the covers are asked
// for: sand against a rock is painted anew, dear, its ripples dying down there. Asked for three widths and half a metre round each, wherever it lay, a stony
// desert's ground was painted anew nearly all (2.1 ms of its frame, 2026-12-24); then as far on every side as it is along the ray, twice the ground there is to
// paint (1.5 ms).
fn lipMet(p: vec2f, off: f32) -> bool {
  if (off > stonesEnd_()) { return false; }
  let near = moundsNear(p);
  let to = p - fr.u_eyeAt.xz;
  let flat_ = length(to);
  let look = to / max(flat_, 1e-3);
  let along = flat_ / max(sqrt(max(off * off - flat_ * flat_, 0.0)), 0.05 * off);
  let low = length(fr.u_sunTo.xz);
  let sun = fr.u_sunTo.xz / max(low, 1e-3);
  let sunward = low / max(fr.u_sunTo.y, 0.05);
  for (var i = 0; i < 4; i++) {
    let k = select(select(select(near.w, near.z, i == 2), near.y, i == 1), near.x, i == 0);
    if (k <= 0) { continue; }
    let m = mounds_.mound_[k - 1];
    // (The place on those two ways nearest its middle: along the one, up the other, then along the first again.)
    let at = m.xy - p;
    let ends = vec2f(-min(0.5, m.w * along), min(0.5, 0.06 * along));
    let up = clamp(dot(at - look * clamp(dot(at, look), ends.x, ends.y), sun), 0.0, min(0.5, m.w * sunward));
    let rest = at - sun * up;
    if (length(rest - look * clamp(dot(rest, look), ends.x, ends.y)) - m.z < lipReach_(m)) { return true; }
  }
  return false;
}
// How high over the ground stands what is against the gate's legs and the DHD's feet (`berm`) and round the rocks (`lips`, so much of them left), m.
fn stoodAt_(p: vec2f, berm: bool, lips: vec4i, left: f32) -> f32 {
  var high = 0.0;
  if (berm) { high = bulgeAt(p - fr.u_gateAt); }
  if (lips.x > 0) { high = max(high, left * moundAt(p, lips)); }
  return high;
}
// How much of its depth the ground keeps beside the rocks, 0 to 1: it is drawn a few centimetres under its surface, and a rock stands on that surface. Round one
// it comes up to it, or the rock hung over its ground by as much (the owner, 2026-12-26: "some seem to be floating a little bit over the ground").
fn lowBy_(p: vec2f, lips: vec4i, left: f32) -> f32 {
  if (lips.x == 0) { return 1.0; }
  let by = max(max(stoneBy(lips.x, p).y, stoneBy(lips.y, p).y), max(stoneBy(lips.z, p).y, stoneBy(lips.w, p).y));
  return 1.0 - 0.9 * left * smoothstep(0.0, 0.8, by);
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
// The same as a pixel sees it: clear ice's frost is as fine as its colour's.
fn ringMoreSeen(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec2f {
  let s = 1.0 / (RING_SIDE_ * rings.points[k].x);
  return textureSampleGrad(u_ringMore, paint, ringUv(k, p), k, dx * s, dy * s).xy;
}
// Its bumps' height alone, at a place: what its depth is stepped through.
fn ringHigh(k: i32, p: vec2f) -> f32 { return textureSampleLevel(u_ringShape, turned, ringUv(k, p), k, 0.0).z; }
// How much of the sky the ground at a place sees between its own bumps (rust-plan/13, N4: "in the crevices the rings' heights' own shade from the sky"), 0 to 1:
// four ways from it, the highest of two places along each shuts out as much of the sky as it stands over it. depth: how deep its bumps go, m; px: a pixel
// there, m, its shade gone before its bumps are too small to see. Over its mean, more shade the deeper the bumps (measured on three grounds: 0.997 at 3 cm, 0.984 at 9.5, 0.933 at 17.5), so
// that the ground is as light on the whole as where none is told.
fn ringOpenMean(depth: f32) -> f32 { return 1.0 - 2.5 * depth * depth; }
fn ringOpen(k: i32, p: vec2f, depth: f32, px: f32) -> f32 {
  let reach = max(0.8 * depth, 2.5 * rings.points[k].x);
  let keep = smoothstep(0.004, 0.02, depth) * (1.0 - smoothstep(0.15, 0.6, px / reach));
  if (keep <= 0.0) { return 1.0; }
  let here = ringHigh(k, p);
  var shut = 0.0;
  for (var j = 0; j < 4; j++) {
    let way = select(vec2f(0.924, 0.383), vec2f(-0.383, 0.924), (j & 1) == 1) * select(1.0, -1.0, j >= 2);
    let near = max(ringHigh(k, p + 0.4 * reach * way) - here, 0.0) / (0.4 * reach);
    let far = max(ringHigh(k, p + reach * way) - here, 0.0) / reach;
    let up = depth * max(near, far);
    shut += up * up / (1.0 + up * up);
  }
  return mix(1.0, (1.0 - 0.25 * shut) / ringOpenMean(depth), keep);
}
