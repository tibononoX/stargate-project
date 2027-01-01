//! uses: bound, made/bulges

// The near ground as it is kept (draw/src/rings.rs): painted from straight above into rings round whoever walks or flies, each twice as wide and half as fine as the
// one inside it, the finest of them what a pixel right under the eye asks for; each of its sixteen tiles at its own place of the chart, wrapped round, so that walking paints only what comes in. The part of each ring
// that is painted, on the chart, m (its least x and z, its most); the width of one of its points, m (x), 0 where none is, less than 0 where the ring was
// come back to from higher up and is not whole again yet; the layer it is kept in (y), how open its ground is to the sky on the mean (z: `pass/ring_mean.wgsl`, 0 till it is told). The next finer ring than those kept, too fine to be seen from so high: where it
// would lie, and (`first`) the width of its points, 0 where there is none; which of all the first kept is, 0 the finest; which of those kept is the last.
struct Rings { held: array<vec4f, 6>, points: array<vec4f, 6>, finer: vec4f, first: vec4f }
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
// is one not kept or not whole yet, never a coarser one in its place.
fn ringIn_(p: vec2f, t: f32) -> f32 { return (24.0 + 232.0 * ringChance(p / max(4.0 * t, 1e-6))) * t; }
fn ringFor(p: vec2f, narrow: f32) -> i32 {
  let last = i32(rings.first.z);
  let fine = rings.first.x;
  if (fine > 0.0 && 2.0 * fine >= narrow) {
    let in_ = ringIn_(p, fine);
    if (all(p > rings.finer.xy + in_) && all(p < rings.finer.zw - in_)) { return -1; }
  }
  for (var k = 0; k <= last; k++) {
    let r = rings.held[k];
    let t = abs(rings.points[k].x);
    // (A few points in from its edge: what reads it reaches as far along the pixel's long way. Then the next, coarser one takes over point by point across
    // two hundred and thirty more (a few of them under the finer one's own such band: read there from two rings on), by chance, its bumps lower than the finer one's: where they met along a line, it was seen on snow, thin and straight, ticket 98; across a hundred, on scree from 14 m up. The last gives way so to what is worked out
    // where it is seen; but on foot, where it reaches past what is read of it.)
    let walked = k == last && rings.first.y < 0.5;
    let in_ = select(ringIn_(p, t), 24.0 * t, walked);
    if (t > 0.0 && all(p > r.xy + in_) && all(p < r.zw - in_) && (2.0 * t >= narrow || walked)) { return select(-1, k, rings.points[k].x > 0.0); }
  }
  return -1;
}
// The ring to read a place's relief from: `k`, or the next, coarser one where what is seen through that relief, or what may shade it, lies past `k`'s edge (`a`, `b`: how
// far each may reach). Past it comes its other side, a tile kept for eight metres away: read there, a few points in a line by the gate were black
// (world 66, 2026-12-25).
fn ringPast_(k: i32, a: vec2f, b: vec2f) -> i32 {
  if (k < 0 || k >= i32(rings.first.z) || rings.points[k + 1].x <= 0.0) { return k; }
  let r = rings.held[k];
  let in_ = 4.0 * rings.points[k].x;
  return select(k + 1, k, all(min(a, b) > r.xy + in_) && all(max(a, b) < r.zw - in_));
}
// Whether a rock's lip of soil (made/bulges moundAt) may be met from a place of the chart, `off` m from the eye: one of its square's four stands over 1.5 mm
// somewhere on the way a pixel's ray goes there, from as high as the lip (nearer the eye) down through the ground's depth (farther), or from there up towards the
// sun (0.5 m each way at the most). None past where they end (stonesEnd_). Where one may, the lip is stood on what is kept (`stoodAt_`), sand's
// ripples laid flat against it (made/bulges `sandBy_`). (Till 2026-12-26 that sand was painted anew, up to 2.8 ms of a stony desert's frame.)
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
    let ends = vec2f(-min(0.5, lipHigh_(m) * along), min(0.5, 0.06 * along));
    let up = clamp(dot(at - look * clamp(dot(at, look), ends.x, ends.y), sun), 0.0, min(0.5, lipHigh_(m) * sunward));
    let rest = at - sun * up;
    if (length(rest - look * clamp(dot(rest, look), ends.x, ends.y)) - m.z < lipReach_(m)) { return true; }
  }
  return false;
}
// The same of the ground settled round the gate's legs and the DHD's feet: whether any of it can show in what is seen there, or stand in the sun's way to it.
// (All the ground within 3.3 m of the gate's middle asked for it at every step on the way down, 8 ms of a frame looked down at there: 2026-12-30.)
fn bermMet(p: vec2f, off: f32) -> bool {
  let g = p - fr.u_gateAt;
  let feet = length(g - FEET_AT_);
  if (length(g) >= 3.31 && feet >= 1.19) { return false; }
  let to = p - fr.u_eyeAt.xz;
  let flat_ = length(to);
  let along = flat_ / max(sqrt(max(off * off - flat_ * flat_, 0.0)), 0.05 * off);
  let sunward = length(fr.u_sunTo.xz) / max(fr.u_sunTo.y, 0.05);
  let top = bermTop_();
  let goes = min(0.5, max(top, 0.06) * along) + min(0.5, (top + 0.06) * sunward);
  return offLegs_(g).x < 4.5 * world_.bulge_.y + goes || feet < FEET_ROUND_ + 4.5 * world_.bulge_.w + goes;
}
// How high over the ground stands what is against the gate's legs and the DHD's feet (`berm`) and round the rocks (`lips`, so much of them left), m.
fn stoodAt_(p: vec2f, berm: bool, lips: vec4i, left: f32) -> f32 {
  var high = 0.0;
  if (berm) { high = bulgeAt(p - fr.u_gateAt); }
  if (lips.x > 0) { high = max(high, left * moundAt(p, lips)); }
  return high;
}
fn ringLayer_(k: i32) -> i32 { return i32(rings.points[k].y); }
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
  return textureSampleGrad(u_ringColour, paint, ringUv(k, p), ringLayer_(k), dx * s, dy * s);
}
fn ringShape(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
  let s = 1.0 / (RING_SIDE_ * rings.points[k].x);
  return textureSampleGrad(u_ringShape, paint, ringUv(k, p), ringLayer_(k), dx * s, dy * s);
}
fn ringMore(k: i32, p: vec2f) -> vec2f { return textureSampleLevel(u_ringMore, turned, ringUv(k, p), ringLayer_(k), 0.0).xy; }
// The same as a pixel sees it: clear ice's frost is as fine as its colour's.
fn ringMoreSeen(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec2f {
  let s = 1.0 / (RING_SIDE_ * rings.points[k].x);
  return textureSampleGrad(u_ringMore, paint, ringUv(k, p), ringLayer_(k), dx * s, dy * s).xy;
}
// How far its bumps lie under its surface at a place, m: what its depth is stepped through. By the depth kept at that very point: by the one where the view came in,
// the ground beside a deep print was as deep as the print (rust-plan/26, T2).
fn ringDown(k: i32, p: vec2f) -> f32 {
  let s = textureSampleLevel(u_ringShape, turned, ringUv(k, p), ringLayer_(k), 0.0);
  return 0.25 * s.w * (1.0 - s.z);
}
// The first wide ring from one on (ring_grass.wgsl), -1 if none is painted there; and a place's colour from afar as such a ring keeps it.
fn ringWide_(k: i32) -> bool { return ringWidth_(rings.points[k].x); }
fn ringWideFrom_(k: i32) -> i32 {
  for (var j = max(k, 0); j <= i32(rings.first.z); j++) {
    if (abs(rings.points[j].x) > 0.1) { return select(-1, j, rings.points[j].x > 0.0); }
  }
  return -1;
}
fn ringFar_(colour: vec4f, shape: vec4f, gone: f32) -> vec3f {
  let far = vec3f(colour.w, shape.zw);
  return ringGrassed_(2.0 * far * far, shape.xy, gone);
}
// The ground's colour from afar at a place, its grass's on it, as what stands there melts into it, a pixel there px m; and whether it is kept, 0 or 1: none under trees,
// whose crowns are in it.
fn ringAfar_(p: vec2f, px: f32) -> vec4f {
  var k = ringFor(p, px);
  if (k >= 0) { k = ringWideFrom_(k); }
  if (k < 0) { return vec4f(0.0); }
  let trees = 1.0 - smoothstep(0.04, 0.12, ringMore(k, p).y);
  let dx = vec2f(px, 0.0);
  return vec4f(ringFar_(ringColour(k, p, dx, dx.yx), ringShape(k, p, dx, dx.yx), 1.0), trees);
}
// How much of the sky the ground at a place sees between its own bumps (rust-plan/13, N4: "in the crevices the rings' heights' own shade from the sky"), 0 to 1:
// four ways from it, the highest of two places along each shuts out as much of the sky as it stands over it. depth: how deep its bumps go, m; px: a pixel
// there, m, its shade gone before its bumps are too small to see. Over its mean, so that the ground is as light on the whole as where none is told: as the card
// measures it in each ring (z of its `points`). By how deep the bumps go it cannot be told: 30 mm of a jungle's litter takes 8 %, of snow 0.1 % (tickets 119, 193).
fn ringReach_(k: i32, depth: f32) -> f32 { return max(0.8 * depth, 2.5 * rings.points[k].x); }
fn ringShaded_(depth: f32) -> f32 { return smoothstep(0.004, 0.02, depth); }
fn ringOpen(k: i32, p: vec2f, depth: f32, px: f32) -> f32 {
  let reach = ringReach_(k, depth);
  let keep = ringShaded_(depth) * (1.0 - smoothstep(0.15, 0.6, px / reach));
  if (keep <= 0.0) { return 1.0; }
  let mean = rings.points[k].z;
  return mix(1.0, ringOpened_(k, p, reach) / select(1.0, mean, mean > 0.0), keep);
}
fn ringOpened_(k: i32, p: vec2f, reach: f32) -> f32 {
  let here = ringDown(k, p);
  var shut = 0.0;
  for (var j = 0; j < 4; j++) {
    let way = select(vec2f(0.924, 0.383), vec2f(-0.383, 0.924), (j & 1) == 1) * select(1.0, -1.0, j >= 2);
    let near = max(here - ringDown(k, p + 0.4 * reach * way), 0.0) / (0.4 * reach);
    let far = max(here - ringDown(k, p + reach * way), 0.0) / reach;
    let up = max(near, far);
    shut += up * up / (1.0 + up * up);
  }
  return 1.0 - 0.25 * shut;
}
