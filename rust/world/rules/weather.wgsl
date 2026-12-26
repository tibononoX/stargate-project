//! uses: hash, sums, winds, world

// The weather's systems at a place: what each low, block, cyclone and easterly wave alive now brings there, summed. Where they are is worked out by the processor
// (world/src/weather/systems), hour by hour; what they are like at a place, here, once for the card and the processor both.

// Those alive: how many, the noise's age (whole), the world's own salt; how far the trades and the westerlies have carried what drifts with them, radians, how
// much of the noise's age is over, its sun's lean; how deep in winter its north and its south are. Four a system: the way to it, its radius (of the world's); the
// way downstream there, which hand poleward is of it; how much of it shows, how strong it is, how much of its life is over, what it is (0 a low, 1 a block,
// 2 a cyclone, 3 an easterly wave); how far wound, how far its fronts lie from its middle and how long its cold one is, radii, how deep it is, hPa.
struct Systems_ { many: vec4i, drift: vec4f, season: vec4f, told: array<vec4f, 384> }
@group(3) @binding(130) var<uniform> systems_: Systems_;

// What is over a place: its clouds low, middle and high, 0 to 1, its towers; how hard it rains, 0 to 1; how much its air presses, hPa from its belt's; how
// far its nearest front is, km (+ on the cold side) and which arm of it (- its cold front, + its warm one, 0 none within some 1500 km).
struct Sky_ { low: f32, middle: f32, high: f32, tower: f32, rain: f32, press: f32, front: f32, arm: f32 }
var<private> sky_: Sky_;
// (The noises there: broad, 700 km, and fine, 200 km, -0.5 to 0.5 in the mean.)
var<private> broad_: f32;
var<private> fine_: f32;
// (How much of what drifts there goes with the westerlies.)
var<private> west_: f32;

fn ease_(a: f32, b: f32, v: f32) -> f32 {
  let t: f32 = clamp((v - a) / (b - a), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}
fn drifting_(p: vec3f, salt: i32) -> f32 {
  return (windNoise_(p, salt) + 0.5 * windNoise_(p * 2.0 + vec3f(9.1, 3.7, 5.3), salt + 1) + 0.25 * windNoise_(p * 4.0 + vec3f(1.3, 7.9, 2.1), salt + 2)) / 1.75 - 0.5;
}
// A noise that goes round with its winds as one body and changes as it ages, one age giving way to the next: never drawn out into streaks.
fn aged_(p: vec3f, salt: i32) -> f32 {
  let age: i32 = systems_.many.y;
  let u: f32 = ease_(0.0, 1.0, systems_.drift.z);
  let was: f32 = drifting_(p, salt + 8 * (age % 128));
  let is: f32 = drifting_(p, salt + 8 * ((age + 1) % 128));
  return mix(was, is, u) / sqrt(1.0 - 2.0 * u + 2.0 * u * u);
}
fn turned_(d: vec3f, by: f32) -> vec3f {
  let t: vec2f = sinCos_(by);
  return vec3f(d.x * t.y - d.z * t.x, d.y, d.z * t.y + d.x * t.x);
}
fn over_(a: f32, b: f32) -> f32 {
  return 1.0 - (1.0 - a) * (1.0 - clamp(b, 0.0, 1.0));
}

// How far a low's front is, km (+ on the cold side), which way along it (- its cold arm, + its warm one, radii), and how far its middle is, radii. Its steep line,
// `off` under its middle and falling away on both sides, is turned round it by its turn there (`shape.rs`); how much that squeezes the ground, taken out.
fn frontAt_(x: f32, y: f32, wound: f32, off: f32, km: f32) -> vec3f {
  let u: f32 = sqrt(x * x + y * y);
  let k: f32 = 1.0 / (1.0 + u * u);
  let t: vec2f = sinCos_(-wound * k);
  let a: f32 = t.y * x - t.x * y;
  let b: f32 = t.x * x + t.y * y;
  let s: f32 = sqrt(a * a + 0.1225);
  let falls: f32 = 0.5 - 0.28 * (0.5 + 0.5 * a / s);
  let f: f32 = b + off + falls * (s - 0.35);
  let fa: f32 = falls * a / s - 0.14 * 0.1225 / (s * s * s) * (s - 0.35);
  let round_: f32 = (a - fa * b) * wound * 2.0 * k * k;
  let gx: f32 = fa * t.y + t.x + round_ * x;
  let gy: f32 = t.y - fa * t.x + round_ * y;
  return vec3f(f / max(sqrt(gx * gx + gy * gy), 0.5) * km, a, u);
}

fn low_(x: f32, y: f32, km: f32, c: vec4f, e: vec4f) {
  let f: vec3f = frontAt_(x, y, e.x, e.y, km);
  let u: f32 = f.z;
  let size: f32 = min(km / 900.0, 1.6);
  let at: f32 = f.x + size * (230.0 * broad_ + 170.0 * fine_);
  let warm: f32 = ease_(-0.35, 0.5, f.y);
  let young: f32 = 1.0 - ease_(0.1, 0.5, c.z);
  let grown: f32 = c.x * ease_(0.0, 0.12, c.z) * (0.55 + 0.45 * c.y);
  let along: f32 = abs(f.y) + 0.5 * broad_;
  let long_: f32 = select(1.0 - ease_(0.59, 1.7, along), 1.0 - ease_(0.45 * e.z, e.z, along), f.y < 0.0);
  // (Its cold front's band is broad by its middle and thins out along its tail, wider here than there.)
  let cold: f32 = 330.0 - 190.0 * ease_(0.2, 0.9 * e.z, -f.y);
  let out: f32 = size * mix(mix(cold, 700.0, warm), 330.0, young) * clamp(1.0 + 2.4 * broad_, 0.6, 1.5);
  let in_: f32 = -size * mix(150.0, 90.0, warm);
  let from_: f32 = ease_(in_ - 70.0, in_ + 70.0, at);
  // (Its rear edge sharp, its fore side thinning out: as a front is seen from orbit.)
  let band: f32 = from_ * (1.0 - ease_(0.0, 1.5 * out, at)) * long_;
  let head: f32 = 0.9 * exp_(-2.0 * u * u) * ease_(0.35, 0.8, c.z) * ease_(-60.0, 60.0, at);
  // (Torn at its edges, whole at its heart.)
  let whole: f32 = max(band, head);
  let deck: f32 = 0.95 * ease_(0.1, 1.05, whole * (1.0 + 3.4 * fine_ + 1.2 * broad_)) * (0.6 + 0.4 * long_);
  sky_.middle = over_(sky_.middle, grown * deck);
  sky_.low = over_(sky_.low, grown * max(0.8 * deck, 0.0));
  // (Its high cloud, thrown out ahead of its warm front and over its head.)
  let wide: f32 = size * mix(620.0, 1250.0, warm);
  sky_.high = over_(sky_.high, grown * 0.8 * from_ * (1.0 - ease_(0.3 * wide, wide, at)) * long_ * ease_(-0.25, 0.2, fine_ + broad_));
  // (The cold air behind it: open cells of cumulus over what warms it from under.)
  if (f.x > 0.0 && f.y < 0.6) {
    let cells: f32 = ease_(120.0, 420.0, at) * (1.0 - ease_(1.6, 3.0, u)) * ease_(0.25, 0.6, c.z) * c.x * (1.0 - ease_(-0.3, 0.6, f.y));
    sky_.low = over_(sky_.low, 0.6 * cells * ease_(0.02, 0.12, fine_));
    sky_.rain = max(sky_.rain, 0.2 * cells * ease_(0.12, 0.2, fine_));
  }
  sky_.rain = max(sky_.rain, grown * ease_(0.45, 0.9, deck) * (1.0 - ease_(0.3 * out, 0.7 * out, at)));
  sky_.press -= e.w * exp_(-u * u / 1.6);
  if (long_ * grown > 0.25 && abs(f.x) < abs(sky_.front)) {
    sky_.front = f.x;
    sky_.arm = select(-1.0, 1.0, f.y > 0.0);
  }
}

// Its eye, its wall, two bands that wind in to it, and what flows out over them.
fn cyclone_(x: f32, y: f32, c: vec4f, e: vec4f) {
  let u: f32 = sqrt(x * x + y * y);
  let v: f32 = max(u, 0.01);
  let t: vec2f = sinCos_(4.6 * log_(v + 0.12));
  let arms: f32 = 0.5 + 0.5 * ((x * x - y * y) * t.y - 2.0 * x * y * t.x) / (v * v);
  let deep: f32 = e.w / 60.0;
  let edge: f32 = u + 0.35 * fine_ + 0.3 * broad_;
  let core: f32 = 1.0 - ease_(0.22, 0.52, edge);
  let bands: f32 = ease_(0.35, 0.8, arms + 0.6 * fine_) * (1.0 - ease_(0.6, 1.25, edge));
  let eye: f32 = ease_(0.5, 0.9, deep * c.x) * (1.0 - ease_(0.025, 0.05, u));
  let much: f32 = c.x * max(core, 0.85 * bands) * (1.0 - eye);
  sky_.middle = over_(sky_.middle, much);
  sky_.low = over_(sky_.low, 0.9 * much);
  sky_.tower = over_(sky_.tower, c.x * ease_(0.4, 0.9, max(core, bands)) * (1.0 - eye));
  sky_.high = over_(sky_.high, c.x * (1.0 - ease_(0.5, 1.35, edge)) * (1.0 - eye) * 0.85);
  sky_.rain = max(sky_.rain, much);
  sky_.press -= e.w / (1.0 + 14.0 * u * u) * (1.0 - ease_(1.2, 2.2, u));
}

// Its showers and storms behind its trough (it goes against `down`), clustered.
fn easterly_(x: f32, y: f32, c: vec4f) {
  let a: f32 = x - 0.35 + 0.35 * y * y;
  let u: f32 = sqrt(a * a * 1.7 + 0.45 * y * y);
  let much: f32 = c.x * c.y * (1.0 - ease_(0.35, 1.25, u + 0.6 * broad_));
  let towers: f32 = much * ease_(-0.02, 0.1, fine_ + 0.4 * broad_);
  sky_.tower = over_(sky_.tower, towers);
  sky_.high = over_(sky_.high, 0.75 * much * (0.75 + broad_));
  sky_.low = over_(sky_.low, 0.5 * towers);
  sky_.rain = max(sky_.rain, towers);
  sky_.press -= 3.0 * c.x * c.y * exp_(-x * x - 0.5 * y * y);
}

// What the belts themselves bring between the systems: the rain belt's clusters, the trades' small cumulus, thin high cloud, the poles' low decks. It stands in
// for the climate's shares till those cut every cloud (weather 2c).
fn between_(d: vec3f, band: f32, much: f32) {
  let a: f32 = abs(band);
  let b: vec4f = world_.windBelts_;
  let edge: f32 = min(b.x, 60.0);
  let wet: f32 = exp_(-band * band / 40.0);
  let towers: f32 = wet * ease_(0.05, 0.16, broad_ + 0.35 * fine_);
  sky_.tower = over_(sky_.tower, towers);
  sky_.high = over_(sky_.high, 0.7 * wet * ease_(0.0, 0.14, broad_));
  sky_.rain = max(sky_.rain, towers);
  let trades: f32 = ease_(4.0, 10.0, a) * (1.0 - ease_(edge - 4.0, edge + 6.0, a));
  sky_.low = over_(sky_.low, much * (0.35 * trades * ease_(-0.02, 0.26, fine_ + 0.9 * broad_) + 0.55 * ease_(edge + 26.0, edge + 40.0, a) * ease_(-0.06, 0.12, broad_)));
  sky_.high = over_(sky_.high, much * 0.35 * ease_(edge, edge + 14.0, a) * ease_(0.05, 0.2, broad_ + 0.3 * fine_));
}

// All of it at the way d (the map's own frame), over so much land; in sky_.
fn weatherAt(d: vec3f, land: f32) {
  sky_ = Sky_(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 9999.0, 0.0);
  let km: f32 = world_.R_ * 0.001;
  let lat: f32 = asin_(clamp(d.y, -1.0, 1.0)) * 57.2957795;
  let band: f32 = select(windsBand_(windsBent_(d, lat), land, systems_.drift.w), 90.0, world_.locked_ > 0.5);
  // (What the trades carry goes one way, what the westerlies do the other.)
  let west: f32 = ease_(world_.windBelts_.x - 6.0, world_.windBelts_.x + 4.0, abs(band));
  west_ = west;
  broad_ = 0.0;
  fine_ = 0.0;
  for (var k: i32 = 0; k < 2; k++) {
    let share: f32 = select(west, 1.0 - west, k == 0);
    if (share > 0.0) {
      let p: vec3f = turned_(d, select(systems_.drift.y, systems_.drift.x, k == 0));
      let salt: i32 = systems_.many.z + 1024 * k;
      broad_ += share * aged_(p * (km / 700.0), salt);
      fine_ += share * aged_(p * (km / 210.0), salt + 4096);
    }
  }
  for (var i: i32 = 0; i < systems_.many.x; i++) {
    let at: vec4f = systems_.told[4 * i];
    let from_: vec3f = d - at.xyz;
    let c: vec4f = systems_.told[4 * i + 2];
    let far2: f32 = dot(from_, from_);
    if (far2 > 14.0 * at.w * at.w || far2 > 1.6 || c.x <= 0.0) {
      continue;
    }
    let down: vec4f = systems_.told[4 * i + 1];
    let pole: vec3f = cross(at.xyz, down.xyz) * down.w;
    // (Laid flat round its middle, as far as it is.)
    var p: vec2f = vec2f(dot(from_, down.xyz), dot(from_, pole));
    p *= sqrt(far2 / max(dot(p, p), 1e-12)) / at.w;
    let e: vec4f = systems_.told[4 * i + 3];
    if (c.w < 0.5) {
      low_(p.x, p.y, at.w * km, c, e);
    } else if (c.w < 1.5) {
      sky_.press += e.w * c.x * exp_(-dot(p, p) / 1.6);
    } else if (c.w < 2.5) {
      cyclone_(p.x, p.y, c, e);
    } else {
      easterly_(p.x, p.y, c);
    }
  }
  // (Under a high the air sinks: what is between the systems clears.)
  between_(d, band, 1.0 - ease_(4.0, 18.0, sky_.press));
}

// How what is there goes on aloft, km/h east and north, there where weatherAt was last asked: as fast as its drift has it (`Systems::give`).
fn weatherAloft_(d: vec3f) -> vec2f {
  return vec2f(world_.windBelts_.z * mix(-22.0, 38.0, west_) * length(d.xz), 0.0);
}

// For who asks the processor: its clouds and its towers; its rain, its air, its front and its arm.
fn weatherOf(d: vec3f, land: f32) -> vec4f {
  weatherAt(d, land);
  return vec4f(sky_.low, sky_.middle, sky_.high, sky_.tower);
}
fn weatherUnder() -> vec4f { return vec4f(sky_.rain, sky_.press, sky_.front, sky_.arm); }
