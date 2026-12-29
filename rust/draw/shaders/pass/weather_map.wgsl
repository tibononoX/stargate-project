//! uses: weather

// The weather's map made (draw/src/weather_map.rs): one face of its cube, or one window round the eye, worked out by the very rule the processor asks; then
// each of its half sizes from the one before. Into a list, from where it is copied to its pictures.
// The way to its middle; how far across and down its edges are; its side here, which half size it is (0 worked out), how far into the list the size before it
// and it begin; how long one of its pictures is, all its sizes.
struct WeatherAsk_ { middle: vec4f, across: vec4f, down: vec4f, side: vec4i, long_: vec4i }
@group(3) @binding(131) var<uniform> weatherAsk_: WeatherAsk_;
@group(3) @binding(132) var<storage, read_write> weatherMade_: array<u32>;
// (Its grounds now, by its climate's cells: its land, its warmth, how heaped its clouds are and how dry its air, then how much each layer covers, then how often and how hard it rains, then how it rises and its coast's fog.)
@group(3) @binding(133) var u_weatherLand: texture_cube_array<f32>;
@group(3) @binding(134) var weatherSmooth_: sampler;

// (A row begins every 64 at least, as a copy wants it.)
fn weatherPlace_(at: vec2i, side: i32, from_: i32, picture: i32) -> i32 {
  return picture * weatherAsk_.long_.x + from_ + at.y * max(side, 64) + at.x;
}
fn weatherPut_(at: vec2i, side: i32, picture: i32, v: u32) { weatherMade_[weatherPlace_(at, side, 0, picture)] = v; }
@compute @workgroup_size(8, 8)
fn worked(@builtin(global_invocation_id) id: vec3u) {
  let side: i32 = weatherAsk_.side.x;
  let at: vec2i = vec2i(id.xy);
  if (any(at >= vec2i(side))) { return; }
  let p: vec2f = (vec2f(at) + 0.5) / f32(side) * 2.0 - 1.0;
  let d: vec3f = normalize(weatherAsk_.middle.xyz + p.x * weatherAsk_.across.xyz + p.y * weatherAsk_.down.xyz);
  let ground: vec4f = textureSampleLevel(u_weatherLand, weatherSmooth_, d, 0, 0.0);
  weatherAt(d, ground, textureSampleLevel(u_weatherLand, weatherSmooth_, d, 1, 0.0), textureSampleLevel(u_weatherLand, weatherSmooth_, d, 2, 0.0), textureSampleLevel(u_weatherLand, weatherSmooth_, d, 3, 0.0));
  let s: Sky_ = sky_;
  let l: f32 = max(length(d.xz), 1e-6);
  let east: vec3f = vec3f(d.z, 0.0, -d.x) / l;
  let north: vec3f = cross(d, east);
  let wind: vec4f = windOver(d, ground.x, systems_.drift.w);
  let aloft: vec2f = weatherAloft_(d);
  let low: vec2f = wind.w * vec2f(dot(wind.xyz, east), dot(wind.xyz, north));
  // (Snow under some 1 degree, rain over 3; how thick its columns are, by how deep.)
  let white: f32 = 1.0 - ease_(1.0, 3.0, place_.y);
  weatherPut_(at, side, 0, pack4x8unorm(vec4f(s.low, s.kinds.x, s.heights / 12.0)));
  weatherPut_(at, side, 1, pack4x8unorm(vec4f(s.middle, s.kinds.y, s.high, s.kinds.z)));
  weatherPut_(at, side, 2, pack4x8unorm(vec4f(s.tower, s.kinds.w, sqrt(s.rain / 100.0), white * 0.333)));
  weatherPut_(at, side, 3, pack4x8unorm(vec4f(aloft, low * 2.0) / 320.0 + 0.5));
  // (What combs its clouds: its drift and its turn round each low, m/s east and north.)
  let combed: vec2f = vec2f(dot(combed_, east), dot(combed_, north));
  weatherPut_(at, side, 4, pack4x8unorm(vec4f(clamp(combed / 100.0 + 0.5, vec2f(0.0), vec2f(1.0)), (place_.y + 80.0) / 160.0, place_.x)));
  weatherPut_(at, side, 5, pack2x16float(vec2f(14.0 * s.low * (s.heights.y - s.heights.x) + 18.0 * s.middle + 90.0 * s.tower, 1.5 * s.high)));
}
@compute @workgroup_size(8, 8)
fn halved(@builtin(global_invocation_id) id: vec3u) {
  let side: i32 = weatherAsk_.side.x;
  let at: vec2i = vec2i(id.xy);
  if (any(at >= vec2i(side))) { return; }
  for (var k: i32 = 0; k < 6; k++) {
    var sum: vec4f = vec4f(0.0);
    for (var i: i32 = 0; i < 4; i++) {
      let was: u32 = weatherMade_[weatherPlace_(2 * at + vec2i(i & 1, i >> 1u), 2 * side, weatherAsk_.side.z, k)];
      if (k < 5) { sum += unpack4x8unorm(was); } else { sum += vec4f(unpack2x16float(was), 0.0, 0.0); }
    }
    sum *= 0.25;
    var is: u32;
    if (k < 5) { is = pack4x8unorm(sum); } else { is = pack2x16float(sum.xy); }
    weatherMade_[weatherPlace_(at, side, weatherAsk_.side.w, k)] = is;
  }
}
