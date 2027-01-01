//! uses: bound, cloud_field, clouded, made/blocks, made/globe

// Where a pixel's way meets the clouds, and the shade they lay: asked by the pass that lays them (pass/clouds.wgsl) and by the one before it, at half the size
// (pass/cloudCast.wgsl).
const SO_NEAR_: f32 = 0.05;
// How much of the light on the land a thick cloud over its sun takes, seen from near.
const SHADED_: f32 = 0.55;
// A land that rises through their sheet, seen from far over them: they thin out over it till it stands so far above them, m, and their shade on it from so far under them.
// Cut off at the sheet, each range had a dark ragged line round it, its own bare slopes under its snow.
const THINS_: f32 = 3500.0;
const FAR_OVER_: vec2f = vec2f(5000.0, 60000.0);
const PALES_: f32 = 3000.0;

// `meets` (made/globe) from an eye so high, in radii: on foot the frame does not tell it.
fn meetsFrom_(e: f32, up: vec3f, to: vec3f, high: f32) -> vec2f {
  let r: f32 = 1.0 + e;
  let b: f32 = r * dot(up, to);
  let c: f32 = (e - high) * (r + 1.0 + high);
  let s2: f32 = b * b - c;
  if (s2 < 0.0) { return vec2f(1.0, -1.0); }
  let s: f32 = sqrt(s2);
  let q: f32 = select(-b + s, -b - s, b > 0.0);
  // (Straight along the ball the eye is on: here, not nowhere.)
  if (abs(q) < 1e-12) { return vec2f(0.0); }
  return select(vec2f(c / q, q), vec2f(q, c / q), b > 0.0);
}
// How much of the sun those marched near leave to a place so high, km: by their columns on the way its light came (three heights of the low ones there, the middle ones' sheet, two of
// the towers).
fn leftBy_(on: vec3f, high: f32, sun: vec3f) -> f32 {
  let R: f32 = world_.R_ * 0.001;
  let mu: f32 = max(dot(on, sun), 0.06);
  let tops: vec4f = clouded_.tops * 0.001;
  let first: Column_ = columnOver_(normalize(on + (sun - on * mu) * (max(0.8 * tops.x - high, 0.0) / mu / R)), 0.0, false);
  let tall: f32 = max(first.tall, 0.3);
  var deep: f32 = 0.0;
  for (var k: i32 = 0; k < 6; k++) {
    var at: vec2f = vec2f(first.base + tall * (0.2 + 0.32 * f32(k)), 0.33 * tall);
    if (k == 3) { at = vec2f(0.85 * tops.y, 0.35); }
    if (k > 3) { at = tops.w * vec2f(0.36 + 0.27 * f32(k - 4), 0.27); }
    if (at.x <= high) { continue; }
    let q: vec3f = on * (R + high) + sun * ((at.x - high) / mu);
    let r: f32 = length(q);
    deep += massAt_(fieldOf_(columnOver_(q / r, at.x, false), at.x), 0.0) * at.y / mu;
  }
  return exp(-0.4 * clouded_.thick * (deep + 1.2 * first.deep.w));
}
// How far off, as a share, those near stand for the flat ones: 1 near, 0 from where they end.
fn nearer_(km: f32) -> f32 { return clouded_.march.x * (1.0 - smoothstep(0.75, 1.0, km / max(clouded_.march.y, 1e-3))); }
// Their shade on what stands so far off, in radii (nought: nothing does), where the light that reaches it came through them: beside it as the sun is low.
fn shadeOn_(o: vec3f, to: vec3f, land: f32, pixel: f32, sun: vec3f) -> f32 {
  if (land <= 0.0 || clouded_.rests.y <= 0.0) { return 1.0; }
  let near: f32 = nearer_(land * world_.R_ * 0.001);
  var out: f32 = 1.0;
  if (near > 0.0) {
    let there: vec3f = o + to * land;
    let on: vec3f = fr.u_toMap * normalize(there);
    let mu: f32 = dot(on, sun);
    if (mu > -0.05) { out -= near * SHADED_ * (1.0 - leftBy_(on, max(length(there) - 1.0, 0.0) * world_.R_ * 0.001, sun)) * smoothstep(-0.05, 0.12, mu) * min(fr.u_sunShows, 1.0) * clouded_.rests.y; }
  }
  if (near < 1.0) { out -= (1.0 - near) * (1.0 - shadeFlat_(o, to, land, pixel, sun)); }
  return out;
}
// The same of the flat ones.
fn shadeFlat_(o: vec3f, to: vec3f, land: f32, pixel: f32, sun: vec3f) -> f32 {
  let there: vec3f = o + to * land;
  let far: f32 = length(there);
  let below: vec3f = fr.u_toMap * (there / far);
  let mu: f32 = dot(below, sun);
  let rise: f32 = clouded_.rests.x / world_.R_ - (far - 1.0);
  if (mu <= -0.05 || rise <= 0.0) { return 1.0; }
  let aside: vec3f = (sun - below * mu) / max(mu, 0.12) * rise;
  let wide: f32 = max(pixel * land, 0.06);
  let c: Cloud_ = cloudAt_(normalize(below + aside), wide, false, true);
  // (What the sky and the clouds' own sides light of it stays, more of it the lower the sun. From near, a cloud over the sun takes its light whole, however thin it looks from
  // far off: under a deck the land has some half of its light, and a shadow's edge is seen.)
  let far_: f32 = 0.6 * (1.0 - letThrough_(c, max(mu, 0.05)));
  let near_: f32 = SHADED_ * anyOf_(c) * (1.0 - exp(-0.35 * thickHere_(c)));
  // (Of a sun that is hidden, none: what is left of its light comes from all round.)
  return 1.0 - mix(near_, far_, smoothstep(0.3, 1.5, wide)) * smoothstep(-0.05, 0.12, mu) * min(fr.u_sunShows, 1.0) * clouded_.rests.y * smoothstep(0.0, PALES_, rise * world_.R_);
}

// A pixel's way, and where it meets their sheet.
struct Way_ {
  way: vec3f, to: vec3f, up: vec3f, o: vec3f,
  // How long its ray is; how high the eye is, radii; how wide a pixel is a km off; how far off the sheet is, radii, and the land (1e30: none).
  long_: f32, eye: f32, pixel: f32, off: f32, land: f32,
  // How far that land stands above their sheet, m; how far it may and still have some before it.
  above: f32, may: f32,
  under: bool, sees: bool,
}
fn wayAt_(window: vec2f, deep: f32) -> Way_ {
  var w: Way_;
  let ray: vec3f = fr.u_way * vec3f(window, 1.0);
  w.long_ = length(ray);
  w.way = vec3f(ray.x, ray.y, -ray.z) / w.long_;
  w.to = fr.u_frame * w.way;
  w.up = fr.u_frame[1];
  w.eye = clouded_.begins.w / world_.R_;
  w.o = w.up * (1.0 + w.eye);
  let high: f32 = clouded_.rests.x;
  w.under = clouded_.begins.w < high;
  w.pixel = length(fr.u_way[1]) * 2.0 / f32(textureDimensions(u_onceDepth).y) * world_.R_ * 0.001;
  // (Where they are met: none before the eye, none behind the land or what stands nearer.)
  let meet: vec2f = meetsFrom_(w.eye, w.up, w.to, high / world_.R_);
  w.off = select(meet.x, meet.y, w.under);
  w.land = 1e30;
  if (deep > 0.0) { w.land = SO_NEAR_ / deep * w.long_ / world_.R_; }
  w.above = select(-1.0, (length(w.o + w.to * w.land) - 1.0) * world_.R_ - high, deep > 0.0);
  w.may = select(THINS_ * smoothstep(FAR_OVER_.x, FAR_OVER_.y, clouded_.begins.w - high), 0.0, w.under);
  w.sees = clouded_.much > 0.0 && meet.x <= meet.y && w.off > 0.0 && (w.land >= w.off || (w.above > 0.0 && w.above < w.may));
  if (w.sees && w.under && w.eye > 0.0) {
    let ground: vec2f = meetsFrom_(w.eye, w.up, w.to, 0.0);
    w.sees = !(ground.x <= ground.y && ground.x > 0.0);
  }
  return w;
}
// How wide a pixel is where it meets them, km, along its longer way half counted (`d`: the way there from the planet's middle).
fn wideAt_(w: Way_, d: vec3f) -> f32 { return w.pixel * w.off / sqrt(max(abs(dot(d, w.to)), 0.05)); }

// (Heaps lit as masses: the side to the sun bright, the other in the sky's light, by how the tops rise towards it.) How far the next tops towards the sun are looked at, km;
// and how much of it shows: less the wider a pixel, for from far off a heap's two sides are one.
fn aheadBy_(wide: f32) -> f32 { return max(1.6 * wide, 4.0); }
fn sidesAt_(wide: f32) -> f32 { return 0.4 * (1.0 - smoothstep(1.5, 9.0, wide)); }
// How high the tops stand there, km: that far from `on` towards the sun.
fn aheadStands_(on: vec3f, sun: vec3f, wide: f32) -> f32 {
  let flat_: vec3f = sun - on * dot(on, sun);
  return cloudAt_(normalize(on + flat_ / max(length(flat_), 1e-6) * aheadBy_(wide) / weatherHeld_.hour.z), wide, false, false).stands;
}
