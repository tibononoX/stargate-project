//! uses: bound, fromHigh, made/airFar, made/blocks, made/globe, weather_seen

// Clouds as they are seen from high up (docs/rust-weather-plan/07, "One cloud at every distance"): what the weather's map says of a place, cut by the shapes of clouds, so
// that as much of it is covered as the map has it; their light from the same sun, air and moons as the land's.
// How much of them is seen; how high the flat sheet they are drawn on stands, m, and how much of their shade is laid; how high their tops stand, m: low, middle, high,
// towers; where in the shapes this world begins, one of its own, then how high the eye is, m. Those marched near (pass/cloudMarch.wgsl): how much of them is seen; how far off they
// end, km; which of a point's four rays this frame is, and by how much their steps are moved in it, 0 to 1.
struct Clouded { much: f32, thick: f32, rests: vec2f, tops: vec4f, begins: vec4f, march: vec4f }
@group(3) @binding(141) var<uniform> clouded_: Clouded;
// Heaps, cells, soft sheets, fine heaps (draw/src/clouds/shapes.rs): each as often at any value as at any other.
@group(3) @binding(142) var u_cloudShapes: texture_3d<f32>;
@group(3) @binding(143) var cloudHolds_: sampler;

// How wide their block is laid, km: masses, groups, heaps, and near enough their edges.
const MASSES_: f32 = 610.0;
const GROUPS_: f32 = 227.0;
const HEAPS_: f32 = 83.0;
const EDGES_: f32 = 11.0;
const CRUMBS_: f32 = 1.7;

// Of a place: how much of it each kind covers (low, middle, high, towers); how deep each is there, 0 at its edge to 1; how high it all stands, km.
struct Cloud_ { covers: vec4f, deep: vec4f, stands: f32 }

fn shape_(p: vec3f, wide: f32, px: f32) -> vec4f {
  return textureSampleLevel(u_cloudShapes, cloudHolds_, p / wide + clouded_.begins.xyz, max(log2(max(px, 1e-4) * f32(textureDimensions(u_cloudShapes).x) / wide), 0.0));
}
// Several shapes made one, as often at any value again: their sum lies closer round its middle.
fn evened_(sum: f32, spread: f32) -> f32 { return 0.5 + 0.5 * tanh(0.8 * (sum - 0.5) / (0.2887 * max(spread, 0.05))); }
// So much covered, where the shape stands high enough; how deep it is there, whole so far over its edge. (x: covered, y: deep)
fn cut_(much: f32, shape: f32, whole: f32, soft: f32, blur: f32) -> vec2f {
  // (Its edge soft, half within its cut and half out of it, so that as much is covered: narrower where there is little of it, or of the clear.)
  let over: f32 = shape - 1.0 + much;
  let edge: f32 = max(min(soft, 1.2 * min(much, 1.0 - much)), 0.05);
  return mix(vec2f(smoothstep(-edge, edge, over), clamp((over + edge) / whole, 0.0, 1.0)), vec2f(much, 0.45), blur) * smoothstep(0.0, 0.03, much);
}

// The shapes' mean over five steps along a wind, those at the ends lighter; over three for a shade.
fn combed_along_(p: vec3f, step_: vec3f, wide: f32, px: f32, few: bool) -> f32 {
  var sum: f32 = 0.0;
  if (few) {
    for (var k: i32 = -1; k <= 1; k++) { sum += (2.0 - abs(f32(k))) / 8.0 * dot(shape_(p + step_ * 1.5 * f32(k), wide, px).xz, vec2f(1.0)); }
    return sum;
  }
  for (var k: i32 = -2; k <= 2; k++) { sum += (3.0 - abs(f32(k))) / 18.0 * dot(shape_(p + step_ * f32(k), wide, px).xz, vec2f(1.0)); }
  return sum;
}

// One of the map's two hours at a place, carried along its wind aloft to now.
fn cloudHalf_(d: vec3f, px: f32, half: i32, hours: f32, whole: bool, few: bool) -> Cloud_ {
  let km: f32 = weatherHeld_.hour.z;
  let lod: f32 = max(log2(max(px, 1e-3) * f32(textureDimensions(u_weather).x) / (1.5708 * km)), 0.0);
  // (Its cover read over some 60 km: its own patches end within one of its points, which no cloud does.)
  let soft: f32 = max(lod, 1.6);
  let east: vec3f = vec3f(d.z, 0.0, -d.x) / max(length(d.xz), 1e-6);
  let wind: vec2f = (textureSampleLevel(u_weather, weatherHolds_, d, 5 * half + 3, max(lod, 2.0)).xy - 0.5) * 320.0;
  let aloft: vec3f = wind.x * east + wind.y * cross(d, east);
  let at: vec3f = normalize(d - aloft * hours / km);
  let under: vec4f = textureSampleLevel(u_weather, weatherHolds_, at, 5 * half, soft);
  let low: f32 = under.x;
  let over: vec4f = textureSampleLevel(u_weather, weatherHolds_, at, 5 * half + 1, soft);
  let towers: vec4f = textureSampleLevel(u_weather, weatherHolds_, at, 5 * half + 2, soft);
  // (Round the eye each shower is itself, where it stands now: `showersSeen_`.)
  let own: vec4f = showersSeen_(d);
  let tower: f32 = mix(towers.x, own.y, own.x);
  var out: Cloud_;
  if (low + over.x + over.z + tower + towers.y < 0.004) { return out; }
  let p: vec3f = at * km;
  let masses: vec4f = shape_(p, MASSES_, px);
  let groups: vec4f = shape_(p.yzx, GROUPS_, px);
  let heaps: vec4f = shape_(p, HEAPS_, px);
  var edges: vec4f = vec4f(0.5);
  let near: f32 = 1.0 - smoothstep(0.3, 0.9, px);
  if ((whole || few) && near > 0.0) { edges = mix(edges, shape_(p, EDGES_, px), near); }
  // (From the ground, or from just over them, a cloud's edge is heaped and torn finer yet.)
  let close_: f32 = 1.0 - smoothstep(0.04, 0.25, px);
  var torn: f32 = 0.0;
  if ((whole || few) && close_ > 0.0) { torn = close_ * (0.32 * (edges.x - 0.5) + 0.15 * (shape_(p.yzx, CRUMBS_, px).x - 0.5)); }
  let torn2: f32 = 0.125 * close_ * close_;
  // (What a pixel is too wide for goes out of the shapes, then the shapes out of the cover.)
  let small: f32 = 1.0 - smoothstep(1.5, 9.0, px);
  let blur: f32 = smoothstep(12.0, 50.0, px);
  // (Fair weather's heaps stand in cells, in groups; a front's sheets are soft and torn; a tower is a few heaps grown together. A low deck is a sheet broken into cells.)
  let fray: f32 = near * (edges.w - 0.5);
  // (Combed by their wind: the shapes' mean over a few straight steps along it, there. Feathers that turn with a low, and nothing bent: bending the shapes themselves marbles.)
  let tells: vec2f = (textureSampleLevel(u_weather, weatherHolds_, at, 5 * half + 4, max(lod, 1.6)).xy - 0.5) * 100.0;
  let swift: f32 = length(tells);
  let comb: f32 = smoothstep(3.0, 16.0, swift);
  let way: vec3f = (tells.x * east + tells.y * cross(d, east)) / max(swift, 0.5);
  // (Steps shorter than what is combed, those at the ends lighter, or each shape stands there several times, in ribs. Fine fibres and long ones, each laid at its own
  // width and one giving way to the other: a width that goes by how far the pixel is bends them into rings round the eye.)
  let far_: f32 = smoothstep(1.5, 7.0, px);
  var fibres: vec2f = vec2f(0.5);
  let combs: bool = comb > 0.0 && low + over.x > 0.004;
  if (combs && far_ < 1.0) { fibres.x = combed_along_(p.zxy, 17.5 * way.zxy, 1.6 * HEAPS_, px, few); }
  if (combs && far_ > 0.0) { fibres.y = combed_along_(p.zxy, 101.0 * way.zxy, 2.6 * GROUPS_, px, few); }
  let combed: f32 = evened_(mix(fibres.x, fibres.y, far_), 0.5 * sqrt(1.0 - 2.0 * far_ + 2.0 * far_ * far_));
  let heaped: f32 = smoothstep(0.25, 0.75, under.y);
  let deck: f32 = mix(1.0, mix(0.65, 0.4, far_), comb) * (evened_(0.3 * masses.z + 0.25 * groups.z + 0.25 * heaps.y + 0.12 * heaps.z + 0.08 * heaps.w + 0.6 * torn, sqrt(0.153 + 0.083 * small + 0.36 * torn2)) - 0.5) + 0.5 + mix(0.35, 0.6, far_) * comb * (combed - 0.5) + 0.08 * fray;
  let fair: f32 = 0.2 * fray + evened_(0.15 * masses.x + 0.3 * groups.x + 0.3 * heaps.y + 0.11 * heaps.w + 0.08 * edges.x + torn, sqrt(0.112 + 0.109 * small + torn2));
  let sheet: f32 = 0.5 + 0.08 * fray + 0.5 * comb * (combed - 0.5) + mix(1.0, 0.5, comb) * (evened_(0.35 * masses.z + 0.3 * groups.z + 0.2 * heaps.x + 0.1 * heaps.w + 0.05 * edges.w + 0.5 * torn, sqrt(0.212 + 0.052 * small + 0.25 * torn2)) - 0.5);
  // (From afar a cluster is a few round heads, whole, their ice drawn off along the wind: its small heaps are for nearer.)
  let near_: f32 = 1.0 - 0.8 * far_;
  let grown: f32 = 0.2 * fray + evened_((0.45 * groups.x + 0.4 * masses.x * far_ + near_ * (0.35 * heaps.x + 0.12 * heaps.w + 0.08 * edges.x)) / (0.45 + 0.4 * far_ + 0.55 * near_) + torn, mix(sqrt(0.202 + 0.143 * small + torn2), 0.75, far_));
  // (One shower is some 10 to 25 km wide: torn by what is smaller than it, or it was a plain disc.)
  let torn_: f32 = evened_(0.3 * heaps.x + 0.45 * heaps.w + 0.25 * edges.x + torn, sqrt(0.09 + 0.2025 * small + 0.0625 * near * near + torn2));
  // (Heaps too small for a pixel are a thin haze from there, not grains.)
  let hazed: f32 = max(blur, heaped * 0.85 * smoothstep(1.5, 9.0, px));
  // (From afar a sheet is thinner where there is less of it, never the same sheet in more pieces: the shapes only fray it, and the map's own cover tells how thick.)
  let calm: f32 = mix(1.0, 0.4, far_);
  let veil: f32 = 0.3 * far_;
  let l: vec2f = cut_(low, 0.5 + calm * (mix(deck, fair, heaped) - 0.5), mix(1.1, 0.9, heaped), mix(mix(0.34, 0.2, heaped), 0.42, far_), max(hazed, veil));
  let m: vec2f = cut_(over.x, 0.5 + calm * (mix(sheet, fair, 0.4 * over.y * (1.0 - comb)) - 0.5), 1.15, 0.36, max(blur, veil));
  let t: vec2f = cut_(tower, mix(grown, torn_, own.x), 0.7, mix(0.16, 0.42, far_), max(blur, 0.5 * veil));
  var h: vec2f = vec2f(0.0);
  if (whole && over.z + towers.y > 0.004) {
    // (Ice falling along the wind: the same soft shape seen on the whole a way down it, so its streaks are straight.)
    let down: vec3f = way;
    var streaks: f32 = 0.0;
    for (var k: i32 = -2; k <= 2; k++) { streaks += 0.2 * shape_(p + down * f32(k) * 9.0, 1.9 * HEAPS_, px).z; }
    let wisps: f32 = evened_(0.45 * masses.z + 0.55 * streaks, 0.56);
    let spread: f32 = evened_(0.5 * masses.z + 0.3 * groups.x + 0.2 * heaps.z, 0.62);
    h = cut_(max(over.z, 0.85 * towers.y), mix(spread, wisps, max(over.w, 0.7 * comb)), 1.1, 0.42, blur);
  }
  // (No deck is one white: thinner here and there, by its groups and its heaps.)
  let body: f32 = mix(0.6 + 0.5 * groups.z + 0.4 * heaps.x * small, 0.35 + 0.35 * groups.z + 0.85 * combed, 0.8 * comb);
  out.covers = vec4f(l.x, m.x, h.x, t.x);
  out.deep = vec4f(l.y * body, m.y * body, h.y, t.y);
  let tops: vec4f = clouded_.tops * 0.001;
  out.stands = max(max(l.x * (0.35 + 0.65 * l.y) * under.w * 12.0 * tops.x / 1.9, m.x * (0.55 + 0.45 * m.y) * tops.y), t.x * (0.35 + 0.65 * smoothstep(0.0, 1.0, t.y)) * tops.w);
  return out;
}
fn cloudAt_(d: vec3f, px: f32, whole: bool, few: bool) -> Cloud_ {
  let u: f32 = weatherHeld_.hour.x;
  let first: i32 = i32(weatherHeld_.hour.y);
  var out: Cloud_;
  if (u < 1.0) {
    let a: Cloud_ = cloudHalf_(d, px, first, u, whole, few);
    out.covers = (1.0 - u) * a.covers;
    out.deep = (1.0 - u) * a.deep;
    out.stands = (1.0 - u) * a.stands;
  }
  if (u > 0.0) {
    let b: Cloud_ = cloudHalf_(d, px, 1 - first, u - 1.0, whole, few);
    out.covers += u * b.covers;
    out.deep += u * b.deep;
    out.stands += u * b.stands;
  }
  return out;
}

// How thick each kind is there, as light meets it (its optical depth): low, middle, high, towers; the thin edges of it thin.
fn thickness_(c: Cloud_) -> vec4f { return vec4f(30.0, 52.0, 3.6, 170.0) * clouded_.thick * pow(max(c.deep, vec4f(0.0)), vec4f(1.9, 2.4, 1.4, 1.4)); }
// How much of the place any of them covers.
fn anyOf_(c: Cloud_) -> f32 {
  let free: vec4f = 1.0 - c.covers;
  return 1.0 - free.x * free.y * free.z * free.w;
}
// How thick it is where there is any.
fn thickHere_(c: Cloud_) -> f32 { return dot(c.covers, thickness_(c)) / max(anyOf_(c), 0.02); }
// What so thick a cloud sends back of a light so high over it (its cosine): two streams, 0.86 of it going on ahead at each droplet.
fn sentBack_(thick: f32, mu: f32) -> f32 {
  let on: f32 = 0.14 * thick;
  // (Under a high light a thin one came out under nought: it hid the land and sent nothing back, a dark stain under a giant overhead. What goes on ahead is no light lost to it
  // there: 0.26 of its thickness is left by that, and it always sends some.)
  let counts: f32 = select(thick, 0.26 * thick, mu > 0.6667);
  return clamp((on + (0.6667 - mu) * (1.0 - exp(-counts / max(mu, 0.02)))) / (1.3333 + on), 0.0, 1.0);
}
// What it lets through, all in all: down to the land, or of the land up to the eye. (A droplet sends most of a light on ahead: a thin cloud takes little from bright ice.)
fn letThrough_(c: Cloud_, mu: f32) -> f32 { return 1.0 - anyOf_(c) * sentBack_(thickHere_(c), mu); }
