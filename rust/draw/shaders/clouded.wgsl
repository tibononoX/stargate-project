//! uses: bound, fromHigh, made/airFar, made/blocks, made/globe, weather_seen

// Clouds as they are seen from high up (docs/rust-weather-plan/07, "One cloud at every distance"): what the weather's map says of a place, cut by the shapes of clouds, so
// that as much of it is covered as the map has it; their light from the same sun, air and moons as the land's.
// How much of them is seen; how high their tops stand, m: low, middle, high, towers; where in the shapes this world begins, one of its own.
struct Clouded { much: f32, thick: f32, rests: vec2f, tops: vec4f, begins: vec4f }
@group(3) @binding(141) var<uniform> clouded_: Clouded;
// Heaps, cells, soft sheets, fine heaps (draw/src/clouds/shapes.rs): each as often at any value as at any other.
@group(3) @binding(142) var u_cloudShapes: texture_3d<f32>;
@group(3) @binding(143) var cloudHolds_: sampler;

// How wide their block is laid, km: masses, heaps, and near enough their edges.
const MASSES_: f32 = 610.0;
const HEAPS_: f32 = 83.0;
const EDGES_: f32 = 11.0;

// Of a place: how much of it each kind covers (low, middle, high, towers), and how high it all stands there, km.
struct Cloud_ { covers: vec4f, stands: f32 }

fn shape_(p: vec3f, wide: f32, px: f32) -> vec4f {
  return textureSampleLevel(u_cloudShapes, cloudHolds_, p / wide + clouded_.begins.xyz, max(log2(max(px, 1e-4) * f32(textureDimensions(u_cloudShapes).x) / wide), 0.0));
}
// How much of a shape no longer shows, its widest forms so wide, km.
fn blurs_(px: f32, wide: f32) -> f32 { return smoothstep(0.15 * wide, 0.7 * wide, px); }
// Several shapes made one, as often at any value again: their sum lies closer round its middle.
fn evened_(sum: f32, spread: f32) -> f32 { return 0.5 + 0.5 * tanh(0.8 * (sum - 0.5) / (0.2887 * spread)); }
// So much covered, where the shape stands high enough: soft edges, `soft` wide.
fn cut_(much: f32, shape: f32, soft: f32, blur: f32) -> f32 {
  return mix(smoothstep(-soft, soft, shape - mix(1.0 + soft, -soft, much)), much, blur);
}

// One of the map's two hours at a place, carried along its wind aloft to now.
fn cloudHalf_(d: vec3f, px: f32, half: i32, hours: f32, whole: bool) -> Cloud_ {
  let km: f32 = weatherHeld_.hour.z;
  let lod: f32 = max(log2(max(px, 1e-3) * f32(textureDimensions(u_weather).x) / (1.5708 * km)), 0.0);
  let east: vec3f = vec3f(d.z, 0.0, -d.x) / max(length(d.xz), 1e-6);
  let wind: vec2f = (textureSampleLevel(u_weather, weatherHolds_, d, 5 * half + 3, max(lod, 2.0)).xy - 0.5) * 320.0;
  let aloft: vec3f = wind.x * east + wind.y * cross(d, east);
  let at: vec3f = normalize(d - aloft * hours / km);
  let wet: f32 = clouded_.begins.w;
  let low: f32 = wet * textureSampleLevel(u_weather, weatherHolds_, at, 5 * half, lod).x;
  let over: vec4f = wet * textureSampleLevel(u_weather, weatherHolds_, at, 5 * half + 1, lod);
  let tower: f32 = wet * textureSampleLevel(u_weather, weatherHolds_, at, 5 * half + 2, lod).x;
  var out: Cloud_;
  if (low + over.x + over.z + tower < 0.004) { return out; }
  let p: vec3f = at * km;
  let masses: vec4f = shape_(p, MASSES_, px);
  let heaps: vec4f = shape_(p, HEAPS_, px);
  var edges: vec4f = vec4f(0.5);
  let near: f32 = 1.0 - smoothstep(0.3, 0.9, px);
  if (whole && near > 0.0) { edges = mix(edges, shape_(p, EDGES_, px), near); }
  let blur: f32 = blurs_(px, 0.25 * HEAPS_);
  // (Fair weather's heaps stand in cells, some of them open; a front's are its masses, torn; its sheets are soft; a tower a few heaps grown together.)
  let fair: f32 = evened_(0.22 * masses.y + 0.5 * heaps.x + 0.2 * heaps.y + 0.08 * edges.x, 0.59);
  let sheet: f32 = evened_(0.5 * masses.z + 0.38 * heaps.x + 0.12 * edges.w, 0.64);
  let grown: f32 = evened_(0.45 * masses.x + 0.45 * heaps.x + 0.1 * edges.x, 0.645);
  out.covers = vec4f(cut_(low, fair, 0.14, blur), cut_(over.x, sheet, 0.24, blur), 0.0, cut_(tower, grown, 0.12, blur));
  if (whole && over.z > 0.004) {
    // (Ice falling along the wind: the same soft shape seen on the whole a way down it, so its streaks are straight.)
    let down: vec3f = aloft / max(length(aloft), 1.0);
    var streaks: f32 = 0.0;
    for (var k: i32 = -2; k <= 2; k++) { streaks += 0.2 * shape_(p + down * f32(k) * 9.0, 1.9 * HEAPS_, px).z; }
    out.covers.z = cut_(over.z, evened_(0.45 * masses.z + 0.55 * streaks, 0.56), 0.4, blur);
  }
  // (How high it stands: more in the middle of a heap than at its edge, a tower most.)
  let deep: vec3f = vec3f(0.5 + fair, 0.7 + 0.6 * sheet, 0.45 + 1.1 * grown);
  let tops: vec4f = clouded_.tops * 0.001;
  out.stands = max(max(out.covers.x * deep.x * 0.8 * tops.x, out.covers.y * mix(1.0, deep.y, 0.35) * tops.y), out.covers.w * deep.z * 0.75 * tops.w);
  return out;
}
fn cloudAt_(d: vec3f, px: f32, whole: bool) -> Cloud_ {
  let u: f32 = weatherHeld_.hour.x;
  let first: i32 = i32(weatherHeld_.hour.y);
  var out: Cloud_;
  if (u < 1.0) {
    let a: Cloud_ = cloudHalf_(d, px, first, u, whole);
    out.covers = (1.0 - u) * a.covers;
    out.stands = (1.0 - u) * a.stands;
  }
  if (u > 0.0) {
    let b: Cloud_ = cloudHalf_(d, px, 1 - first, u - 1.0, whole);
    out.covers += u * b.covers;
    out.stands += u * b.stands;
  }
  return out;
}

// How thick each kind is where it is, as light meets it (its optical depth): low, middle, high, towers.
fn thickness_() -> vec4f { return vec4f(14.0, 18.0, 1.1, 70.0) * clouded_.thick; }
// How much of what lies under them shows through, seen at such a slant (the cosine).
fn opens_(c: vec4f, slant: f32) -> f32 {
  let left: vec4f = 1.0 - c * (1.0 - exp(-thickness_() / max(slant, 0.08)));
  return left.x * left.y * left.z * left.w;
}
// How thick it is where there is any.
fn thickHere_(c: vec4f) -> f32 {
  let free: vec4f = 1.0 - c;
  return dot(c, thickness_()) / max(1.0 - free.x * free.y * free.z * free.w, 0.02);
}
// What so thick a cloud sends back of a light so high over it (its cosine): two streams, 0.86 of it going on ahead at each droplet.
fn sentBack_(thick: f32, mu: f32) -> f32 {
  let on: f32 = 0.14 * thick;
  return clamp((on + (0.6667 - mu) * (1.0 - exp(-thick / max(mu, 0.02)))) / (1.3333 + on), 0.0, 1.0);
}
// What it lets through to the land, all in all.
fn letThrough_(c: vec4f, mu: f32) -> f32 {
  let free: vec4f = 1.0 - c;
  let any: f32 = 1.0 - free.x * free.y * free.z * free.w;
  return 1.0 - any * sentBack_(thickHere_(c), mu);
}
