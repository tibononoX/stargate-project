//! uses: hash, sums, world

// A world's wind by its belts, 10 m over open ground, in its season: the one wind all read (what grows, the sea's glint on the card; the sound, on the processor).
// Its ways are the climate's own (world/src/map/climate.rs `Winds`, year.rs `Skies::windward`: the trades, the westerlies under its jets, the polar easterlies;
// between the equator and the rain belt gone over it, the other hemisphere's trades turned from the west: a monsoon), eased where the climate's four moments
// step. Its strength by its belts is ours till the climate map has it (docs/rust-weather-plan/15, weather 1b).

// How far one belt's wind gives way to the next, degrees either side; how far its belts bend with their swirls, degrees, those so many m across; how much
// less the belt follows its sun beyond its tropics (year.rs BENDS_BY, BENDS_SWIRLS, FOLLOWS).
const WINDS_EASED_: f32 = 4.0;
const WINDS_BEND_: f32 = 10.0;
const WINDS_SWIRLS_: f32 = 4000000.0;
const WINDS_BEYOND_: f32 = 0.45;
// Over the open sea, m/s: under the rain belt, in the trades, how much less at the tropics' edge, under the jets, beyond them.
const WINDS_SPEED_: vec4f = vec4f(4.0, 6.5, 10.0, 6.0);
const WINDS_HORSE_: f32 = 1.5;
// Of it, over open land: the same wind aloft over grass 0.03 m rough, for a sea's 0.0002.
const WINDS_LAND_: f32 = 0.7;

fn windEase_(a: f32, b: f32, v: f32) -> f32 {
  let t: f32 = clamp((v - a) / (b - a), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}

// (The map's own noise, noise.wgsl `noise3`: told again here, its other names being today's plants' in some programs.)
fn windNoise_(p: vec3f, n: i32) -> f32 {
  let i: vec3i = vec3i(floor(p));
  var u: vec3f = p - floor(p);
  u = u * u * (3.0 - 2.0 * u);
  let a: f32 = mix(one3(i, n), one3(i + vec3i(1, 0, 0), n), u.x);
  let b: f32 = mix(one3(i + vec3i(0, 1, 0), n), one3(i + vec3i(1, 1, 0), n), u.x);
  let c: f32 = mix(one3(i + vec3i(0, 0, 1), n), one3(i + vec3i(1, 0, 1), n), u.x);
  let e: f32 = mix(one3(i + vec3i(0, 1, 1), n), one3(i + vec3i(1, 1, 1), n), u.x);
  return mix(mix(a, b, u.y), mix(c, e, u.y), u.z);
}

// Its latitude as its belts have it, degrees, the way d (its map's own frame).
fn windsBent_(d: vec3f, lat: f32) -> f32 {
  let k: f32 = world_.R_ / WINDS_SWIRLS_;
  let o: f32 = world_.windSun_.w;
  let swirls: f32 = windNoise_(vec3f(d.x * k + 5.3 + o, d.y * k + 1.7, d.z * k + 9.1 - o), 2052);
  let eddies: f32 = windNoise_(vec3f(3.0 * d.x * k + 2.9 - o, 3.0 * d.y * k + 7.3, 3.0 * d.z * k + 4.1 + o), 2053);
  return clamp(lat + WINDS_BEND_ * ((swirls + 0.5 * eddies) / 1.5 - 0.5), -90.0, 90.0);
}

// How far from its rain belt that is, degrees: the belt follows the sun, `lean` of its tilt north now, further over the land (0 to 1) than over the sea.
fn windsBand_(bent: f32, land: f32, lean: f32) -> f32 {
  let b: vec4f = world_.windBelts_;
  let beyond: f32 = windEase_(b.x - 10.0, b.x + 10.0, abs(bent));
  return bent - (b.w + lean * mix(world_.windSun_.y, world_.windSun_.x, land)) * (1.0 - WINDS_BEYOND_ * beyond);
}

// The way it blows to along the ground, a unit in its map's own frame; its speed, m/s. A world not told its belts (today's): none.
fn windOver(d: vec3f, land: f32, lean: f32) -> vec4f {
  let b: vec4f = world_.windBelts_;
  let calmer: f32 = 1.0 - (1.0 - WINDS_LAND_) * land;
  if (world_.locked_ > 0.5) {
    // (From its night to under its sun, along the ground, still at both.)
    let s: vec3f = world_.sunward_ - d * dot(d, world_.sunward_);
    let l: f32 = sqrt(dot(s, s));
    return vec4f(s / max(l, 0.0001), calmer * (2.0 + 6.0 * l));
  }
  let lat: f32 = asin_(clamp(d.y, -1.0, 1.0)) * 57.2957795;
  let bent: f32 = windsBent_(d, lat);
  let band: f32 = windsBand_(bent, land, lean);
  let a: f32 = abs(band);
  let near: f32 = clamp(band / 5.0, -1.0, 1.0);
  let pole: f32 = near * (1.5 - 0.5 * near * near);
  // (The way it comes from: its east, its north.)
  let monsoon: f32 = windEase_(0.0, 4.0, -lat * pole);
  let trades: vec2f = vec2f(0.85 * (1.0 - 2.0 * monsoon), 0.45 * pole);
  let west: f32 = windEase_(b.x - WINDS_EASED_, b.x + WINDS_EASED_, a);
  let cold: f32 = windEase_(b.y - WINDS_EASED_, b.y + WINDS_EASED_, a);
  let from_: vec2f = mix(mix(trades, vec2f(-0.95, -0.3 * pole), west), vec2f(0.85, 0.3 * pole), cold) * vec2f(b.z, 1.0);
  // (At a pole no way is east: any will do.)
  let flat_: f32 = sqrt(max(d.x * d.x + d.z * d.z, 1e-12));
  let east: vec3f = vec3f(d.z, 0.0, -d.x) / flat_;
  let north: vec3f = cross(d, east);
  let to: vec3f = -(east * from_.x + north * from_.y);
  let horse: f32 = (a - b.x) / 5.0;
  let low: f32 = mix(WINDS_SPEED_.x, WINDS_SPEED_.y, windEase_(0.0, 12.0, a)) - WINDS_HORSE_ * exp_(-horse * horse);
  let jets: f32 = mix(low, WINDS_SPEED_.z, windEase_(b.x, b.y - 10.0, a));
  let speed: f32 = mix(jets, WINDS_SPEED_.w, windEase_(b.y - 6.0, b.y + 8.0, a));
  return vec4f(to / max(sqrt(dot(to, to)), 0.0001), calmer * speed);
}
