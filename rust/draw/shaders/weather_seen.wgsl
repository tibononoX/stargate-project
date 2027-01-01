// The weather's map as it is read (draw/src/weather_map.rs): two moments an hour apart, each moved along its own wind aloft to the moment that is, so that a
// front's band goes on between them where one laid over the other would pale and come again; round the eye, its two windows over it.
// How far from the earlier moment to the later (0 to 1), which of the two halves holds the earlier, the world's radius, km; how many windows there are.
// A window's middle, and how far its edges are (a tangent); its east and its north.
// Then the same of the showers' picture, how much of it is seen after its east.
struct WeatherHeld_ { hour: vec4f, windows: array<mat3x4f, 2>, showers: mat3x4f }
@group(3) @binding(135) var<uniform> weatherHeld_: WeatherHeld_;
@group(3) @binding(136) var u_weather: texture_cube_array<f32>;
@group(3) @binding(137) var u_weatherColumns: texture_cube_array<f32>;
@group(3) @binding(138) var u_weatherNear: texture_2d_array<f32>;
@group(3) @binding(139) var u_weatherNearColumns: texture_2d_array<f32>;
@group(3) @binding(140) var weatherHolds_: sampler;
@group(3) @binding(154) var u_weatherShowers: texture_2d<f32>;

// Its pictures at a place and a moment: its low clouds; its middle and high; what towers and falls; its winds; its air; its columns.
struct Weathered_ { pictures: array<vec4f, 6> }

// So many pixels' worth of ground under one, `px` km; into `out` by `much`.
fn weatherHalf_(d: vec3f, px: f32, half: i32, hours: f32, much: f32, out: ptr<function, Weathered_>) {
  let km: f32 = weatherHeld_.hour.z;
  let side: f32 = f32(textureDimensions(u_weather).x);
  let lod: f32 = max(log2(max(px, 1e-3) * side / (1.5708 * km)), 0.0);
  let east: vec3f = vec3f(d.z, 0.0, -d.x) / max(length(d.xz), 1e-6);
  let aloft: vec2f = (textureSampleLevel(u_weather, weatherHolds_, d, 5 * half + 3, max(lod, 2.0)).xy - 0.5) * 320.0;
  let from_: vec3f = normalize(d - (aloft.x * east + aloft.y * cross(d, east)) * hours / km);
  var here: Weathered_;
  for (var k: i32 = 0; k < 5; k++) {
    here.pictures[k] = textureSampleLevel(u_weather, weatherHolds_, from_, 5 * half + k, lod);
  }
  here.pictures[5] = textureSampleLevel(u_weatherColumns, weatherHolds_, from_, half, lod);
  for (var w: i32 = 0; w < i32(weatherHeld_.hour.w); w++) {
    let it: mat3x4f = weatherHeld_.windows[w];
    let up: f32 = dot(from_, it[0].xyz);
    let at: vec2f = vec2f(dot(from_, it[1].xyz), -dot(from_, it[2].xyz)) / max(up, 1e-3) / it[0].w;
    let near: f32 = 1.0 - smoothstep(0.8, 0.97, max(abs(at.x), abs(at.y)));
    if (up <= 0.0 || near <= 0.0) { continue; }
    let l: f32 = max(log2(max(px, 1e-4) * f32(textureDimensions(u_weatherNear).x) / (2.0 * it[0].w * km)), 0.0);
    for (var k: i32 = 0; k < 5; k++) {
      here.pictures[k] = mix(here.pictures[k], textureSampleLevel(u_weatherNear, weatherHolds_, at * 0.5 + 0.5, 10 * w + 5 * half + k, l), near);
    }
    here.pictures[5] = mix(here.pictures[5], textureSampleLevel(u_weatherNearColumns, weatherHolds_, at * 0.5 + 0.5, 2 * w + half, l), near);
  }
  for (var k: i32 = 0; k < 6; k++) { (*out).pictures[k] += much * here.pictures[k]; }
}
// The showers round the eye, each itself, as they stand now: how far they are there in the place of the map's towers; how much they cover, how hard they rain
// (the root of mm/h / 100), how strong the strongest is.
fn showersSeen_(d: vec3f) -> vec4f {
  let own: Showers_ = showersStand_(d);
  return vec4f(own.near, own.told.xyz);
}
// And with that how far in the tallest one's tower a place is (pass/weather_showers.wgsl).
struct Showers_ { near: f32, told: vec4f }
fn showersStand_(d: vec3f) -> Showers_ {
  let none: Showers_ = Showers_(0.0, vec4f(0.0, 0.0, 0.0, -1.0));
  let it: mat3x4f = weatherHeld_.showers;
  let up: f32 = dot(d, it[0].xyz);
  if (it[1].w <= 0.0 || up <= 0.0) { return none; }
  let at: vec2f = vec2f(dot(d, it[1].xyz), -dot(d, it[2].xyz)) / max(up, 1e-3) / it[0].w;
  let near: f32 = it[1].w * (1.0 - smoothstep(0.8, 0.97, max(abs(at.x), abs(at.y))));
  if (near <= 0.0) { return none; }
  return Showers_(near, textureSampleLevel(u_weatherShowers, weatherHolds_, at * 0.5 + 0.5, 0.0));
}
fn weatherSeen(d: vec3f, px: f32) -> Weathered_ {
  let u: f32 = weatherHeld_.hour.x;
  let first: i32 = i32(weatherHeld_.hour.y);
  var out: Weathered_;
  if (u < 1.0) { weatherHalf_(d, px, first, u, 1.0 - u, &out); }
  if (u > 0.0) { weatherHalf_(d, px, 1 - first, u - 1.0, u, &out); }
  let showers: vec4f = showersSeen_(d);
  out.pictures[2].x = mix(out.pictures[2].x, showers.y, showers.x);
  return out;
}
