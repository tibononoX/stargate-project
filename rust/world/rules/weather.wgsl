//! uses: hash, sums, winds, world

// The weather's systems at a place: what each low, block, cyclone and easterly wave alive now brings there, summed. Where they are is worked out by the processor
// (world/src/weather/systems), hour by hour; what they are like at a place, here, once for the card and the processor both.

// Those alive: how many, the noise's age (whole), the world's own salt; how far the trades and the westerlies have carried what drifts with them, radians, how
// much of the noise's age is over, its sun's lean; how deep in winter its north and its south are. Four a system: the way to it, its radius (of the world's); the
// way downstream there, which hand poleward is of it; how much of it shows, how strong it is, how much of its life is over, what it is (0 a low, 1 a block,
// 2 a cyclone, 3 an easterly wave); how far wound, how far its fronts lie from its middle and how long its cold one is, radii, how deep it is, hPa. Then what makes its fields even: by 24 bands from
// its rain belt, by 32 values of a field, the share of the hours each of the four lies under it (`systems/evened.rs`).
// (Then the way to its sun, and how much its day does: 0 on a world locked to it.)
struct Systems_ { many: vec4i, drift: vec4f, season: vec4f, sun: vec4f, told: array<vec4f, 384>, even: array<vec4f, 1536> }
@group(3) @binding(130) var<uniform> systems_: Systems_;

// What is over a place: its clouds low, middle and high, 0 to 1, its towers; how hard it rains, mm/h; how much its air presses, hPa from its belt's; how
// far its nearest front is, km (+ on the cold side) and which arm of it (- its cold front, + its warm one, 0 none within some 1500 km);
// what kinds they are: how heaped its low ones (0 a sheet, 1 cumulus) and its middle ones, how streaked its high ones, how much its towers' anvils cover; how high its low ones'
// bases and tops stand over the ground, km, as in the Earth's air.
struct Sky_ { low: f32, middle: f32, high: f32, tower: f32, rain: f32, press: f32, front: f32, arm: f32, kinds: vec4f, heights: vec2f }
var<private> sky_: Sky_;
// (The noises there: broad, 700 km, and fine, 200 km, -0.5 to 0.5 in the mean.)
var<private> broad_: f32;
var<private> fine_: f32;
// (Where a sea is broken by clouds and where it lies clear, 2500 km: heaps and storms come in groups, with wide clear seas between.)
var<private> vast_: f32;
// (What the air aloft carries of its own, 1500 km: its middle and high clouds lie over clear air as often as over low ones.)
var<private> veil_: f32;
// (The wind that combs what is there: its drift and its turn round each low, m/s, in the map's own frame.)
var<private> combed_: vec3f;
// (How much of what drifts there goes with the westerlies; how far it is from its rain belt, degrees north; how much a cyclone's eye clears it.)
// What its systems blow at the ground over open sea, m/s.
var<private> gales_: vec3f;
var<private> west_: f32;
var<private> band_: f32;
// Its latitude, degrees north: what its systems are placed by, so what they are made even by.
var<private> lat_: f32;
var<private> eye_: f32;
// (Whose air is there, by the lows that brought it: cold behind a front, warm between its two; 1 as far from its season's as its days stray.)
var<private> airs_: f32;
// (How thick its fog lies, 0 to 1; how warm it is now, °C; how hard the land lifts its wind, -1 to 1; how much of its rain is no shower's, mm/h.)
var<private> place_: vec4f;

fn ease_(a: f32, b: f32, v: f32) -> f32 {
  let t: f32 = clamp((v - a) / (b - a), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}
// (Each finer one laid another way round: on one lattice their cells' sides fell together, and a cover cut out of them ended along straight lines.)
fn tipped_(p: vec3f) -> vec3f {
  return vec3f(0.8 * p.y + 0.6 * p.z, -0.8 * p.x + 0.36 * p.y - 0.48 * p.z, -0.6 * p.x - 0.48 * p.y + 0.64 * p.z);
}
fn drifting_(p: vec3f, salt: i32) -> f32 {
  let a: vec3f = tipped_(p);
  let b: vec3f = tipped_(a * 2.03 + vec3f(9.1, 3.7, 5.3));
  let c: vec3f = tipped_(b * 2.01 + vec3f(1.3, 7.9, 2.1));
  return (windNoise_(a, salt) + 0.5 * windNoise_(b, salt + 1) + 0.25 * windNoise_(c, salt + 2)) / 1.75 - 0.5;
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
  let at: f32 = f.x + size * (330.0 * broad_ + 420.0 * fine_);
  let warm: f32 = ease_(-0.35, 0.5, f.y);
  let young: f32 = 1.0 - ease_(0.1, 0.5, c.z);
  let grown: f32 = c.x * ease_(0.0, 0.12, c.z) * (0.55 + 0.45 * c.y);
  let along: f32 = abs(f.y) + 0.5 * broad_;
  let long_: f32 = select(1.0 - ease_(0.59, 1.7, along), 1.0 - ease_(0.75 * e.z, 1.45 * e.z, along), f.y < 0.0);
  // (Its cold front's band is broad by its middle and thins out along its tail, wider here than there.)
  let cold: f32 = 230.0 - 120.0 * ease_(0.2, 0.9 * e.z, -f.y);
  let out: f32 = size * mix(mix(cold, 420.0, warm), 240.0, young) * clamp(1.0 + 2.4 * broad_, 0.6, 1.5);
  let in_: f32 = -size * mix(150.0, 90.0, warm);
  // (Along its tail it frays: thin, broken, its edge no longer one line.)
  let frays: f32 = (1.0 - warm) * ease_(0.7, 1.9, -f.y);
  let from_: f32 = ease_(in_ - mix(110.0, 210.0, frays), in_ + mix(110.0, 210.0, frays), at);
  // (Its rear edge sharp, its fore side thinning out: as a front is seen from orbit.)
  let band: f32 = from_ * (1.0 - ease_(0.0, 1.5 * out, at)) * long_;
  let head: f32 = 0.9 * exp_(-2.0 * u * u) * ease_(0.35, 0.8, c.z) * ease_(-60.0, 60.0, at);
  // (Torn at its edges, whole at its heart.)
  let whole: f32 = max(band, head);
  let deck: f32 = 0.95 * ease_(0.1, 1.05, whole * (1.0 - 0.25 * frays + mix(3.2, 6.5, frays) * fine_ + mix(1.0, 2.6, frays) * broad_)) * (0.6 + 0.4 * long_);
  sky_.middle = over_(sky_.middle, grown * deck);
  sky_.low = over_(sky_.low, grown * max(0.8 * deck, 0.0));
  // (Its high cloud, thrown out ahead of its warm front and over its head.)
  let wide: f32 = size * mix(620.0, 1250.0, warm);
  sky_.high = over_(sky_.high, grown * 0.8 * from_ * (1.0 - ease_(0.3 * wide, wide, at)) * long_ * ease_(-0.25, 0.2, fine_ + broad_));
  // (The cold air behind it: open cells of cumulus over what warms it from under.)
  if (f.x > 0.0 && f.y < 0.6) {
    let cells: f32 = ease_(0.0, 200.0, f.x) * ease_(120.0, 420.0, at) * (1.0 - ease_(1.6, 3.0, u)) * ease_(0.25, 0.6, c.z) * c.x * (1.0 - ease_(-0.3, 0.6, f.y));
    sky_.low = over_(sky_.low, 0.6 * cells * ease_(-0.06, 0.2, fine_));
    sky_.rain = max(sky_.rain, 0.2 * cells * ease_(0.08, 0.24, fine_));
  }
  sky_.rain = max(sky_.rain, grown * ease_(0.45, 0.9, deck) * (1.0 - ease_(0.3 * out, 0.7 * out, at)));
  sky_.press -= e.w * exp_(-u * u / 1.6);
  // (Over some 250 km at its front; its cold air follows far behind it, that ahead of its warm front is but cool.)
  let brought: f32 = mix(1.8, -mix(1.4, 0.2, warm), ease_(-90.0, 160.0, f.x + 200.0 * fine_));
  airs_ += grown * brought * exp_(-u * u / 5.0) * (1.0 - ease_(2.6, 3.7, u));
  if (long_ * grown > 0.25 && abs(f.x) < abs(sky_.front)) {
    sky_.front = f.x;
    sky_.arm = select(-1.0, 1.0, f.y > 0.0);
  }
}

// Its eye, its wall, two bands that wind in to it, and what flows out over them.
fn cyclone_(x: f32, y: f32, km: f32, c: vec4f, e: vec4f) {
  let u: f32 = sqrt(x * x + y * y);
  let v: f32 = max(u, 0.01);
  let t: vec2f = sinCos_(3.4 * log_(v + 0.12));
  let arms: f32 = 0.5 + 0.5 * ((x * x - y * y) * t.y - 2.0 * x * y * t.x) / (v * v);
  let deep: f32 = e.w / 60.0;
  let edge: f32 = u + 0.2 * fine_ + 0.15 * broad_;
  let core: f32 = 1.0 - ease_(0.28, 0.5, edge);
  // (Its arms apart from one another, clear between them, and out to twice its radius: closer, what is drawn, its cover read over some 60 km, made one white disc of them. Torn, and one longer than the other.)
  let bands: f32 = ease_(0.68, 1.0, arms - 0.08 + 0.08 * x / v + 0.6 * fine_ + 0.3 * broad_) * (1.0 - ease_(1.2, 2.1, edge + 0.5 * broad_ - 0.25 * x / v));
  // (Its eye as wide as the widest of the Earth's at the least, some 45 km from its middle to its wall, for the same.)
  let wall: f32 = max(0.06, 46.0 / km);
  let eye: f32 = ease_(0.5, 0.9, deep * c.x) * (1.0 - ease_(0.5 * wall, wall, u));
  eye_ = max(eye_, eye);
  let much: f32 = c.x * max(core, 0.85 * bands) * (1.0 - eye);
  sky_.middle = over_(sky_.middle, much);
  sky_.low = over_(sky_.low, 0.9 * much);
  sky_.tower = over_(sky_.tower, c.x * ease_(0.4, 0.9, max(core, bands)) * (1.0 - eye));
  sky_.high = over_(sky_.high, c.x * (1.0 - ease_(0.6, 1.8, edge)) * mix(1.0, bands, ease_(0.3, 0.6, u)) * (1.0 - eye) * 0.85);
  sky_.rain = max(sky_.rain, much);
  sky_.press -= e.w / (1.0 + 14.0 * u * u) * (1.0 - ease_(1.2, 2.2, u));
}

// Its showers and storms behind its trough (it goes against `down`), clustered.
fn easterly_(x: f32, y: f32, c: vec4f) {
  let a: f32 = x - 0.35 + 0.35 * y * y;
  let u: f32 = sqrt(a * a * 1.7 + 0.45 * y * y);
  let much: f32 = c.x * c.y * (1.0 - ease_(0.35, 1.25, u + 0.6 * broad_));
  let towers: f32 = much * ease_(-0.1, 0.18, fine_ + 0.4 * broad_);
  sky_.tower = over_(sky_.tower, towers);
  sky_.high = over_(sky_.high, 0.75 * much * ease_(-0.25, 0.25, fine_ + broad_));
  sky_.low = over_(sky_.low, 0.5 * towers);
  sky_.rain = max(sky_.rain, towers);
  sky_.press -= 3.0 * c.x * c.y * exp_(-x * x - 0.5 * y * y);
}

// How hard a system blows 10 m over open sea so many of its radii from its middle, m/s, the way a low turns (a block the other way): as steep as its air falls away (a low 40 hPa deep
// and 900 km wide some 13, over what its belt blows already); a cyclone by the root of how deep it is, the most at its eye's wall, still in its eye, next to none at its edge.
fn gale_(u: f32, km: f32, c: vec4f, e: vec4f) -> f32 {
  if (c.w > 1.5) {
    let y: f32 = max(u, 0.001) * 15.4;
    return select(5.6 * sqrt(max(e.w, 0.0)) * 1.97 * y / (1.0 + exp_(1.7 * log_(y))) * (1.0 - ease_(0.25, 0.85, u)), 0.0, c.w > 2.5);
  }
  let by: f32 = 540.0 * e.w * select(1.0, -c.x, c.w > 0.5) / (km * max(systems_.season.z, 0.1)) * u * exp_(-u * u / 1.6);
  return by / sqrt(1.0 + by * by / 2000.0);
}
// What the systems bring to the way d (the map's own frame), over so much land; in sky_.
fn weatherSum_(d: vec3f, land: f32) {
  sky_ = Sky_(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 9999.0, 0.0, vec4f(0.0), vec2f(0.0));
  let km: f32 = world_.R_ * 0.001;
  lat_ = asin_(clamp(d.y, -1.0, 1.0)) * 57.2957795;
  band_ = select(windsBand_(windsBent_(d, lat_), land, systems_.drift.w), 90.0, world_.locked_ > 0.5);
  // (What the trades carry goes one way, what the westerlies do the other.)
  let west: f32 = ease_(world_.windBelts_.x - 6.0, world_.windBelts_.x + 4.0, abs(band_));
  west_ = west;
  eye_ = 0.0;
  airs_ = 0.0;
  broad_ = 0.0;
  vast_ = 0.0;
  veil_ = 0.0;
  fine_ = 0.0;
  for (var k: i32 = 0; k < 2; k++) {
    let share: f32 = select(west, 1.0 - west, k == 0);
    if (share > 0.0) {
      let p: vec3f = turned_(d, select(systems_.drift.y, systems_.drift.x, k == 0));
      let salt: i32 = systems_.many.z + 1024 * k;
      broad_ += share * aged_(p * (km / 700.0), salt);
      fine_ += share * aged_(p * (km / 210.0), salt + 4096);
      vast_ += share * aged_(p * (km / 2500.0), salt + 512);
      veil_ += share * aged_(p * (km / 1500.0), salt + 8192);
    }
  }
  let east_: vec3f = vec3f(d.z, 0.0, -d.x) / max(length(d.xz), 1e-4);
  combed_ = world_.windBelts_.z * mix(-6.0, 11.0, west) * east_;
  gales_ = vec3f(0.0);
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
    // (Round a low as its air goes, a little out of it aloft; round a block the other way.)
    let u2: f32 = dot(p, p);
    let turns: f32 = select(select(26.0, -14.0, c.w > 0.5), 34.0, c.w > 1.5) * select(c.x, 0.0, c.w > 2.5) * 2.0 / (1.0 + 1.6 * u2) * exp_(-0.12 * u2);
    combed_ += turns * ((-p.y + 0.18 * p.x) * down.xyz + (p.x + 0.18 * p.y) * pole);
    // (Along the ground it goes in to a low, the more the rougher it is.)
    let u: f32 = sqrt(u2);
    let in_: f32 = 0.3 + 0.25 * land;
    gales_ += gale_(u, at.w * km, c, e) / max(u, 0.001) * ((-p.y - in_ * p.x) * down.xyz + (p.x - in_ * p.y) * pole);
    if (c.w < 0.5) {
      low_(p.x, p.y, at.w * km, c, e);
    } else if (c.w < 1.5) {
      sky_.press += e.w * c.x * exp_(-dot(p, p) / 1.6);
    } else if (c.w < 2.5) {
      cyclone_(p.x, p.y, at.w * km, c, e);
    } else {
      easterly_(p.x, p.y, c);
    }
  }
}

// A field between 0 and 1, by finer steps the nearer it is to what it has most hours: `even_` tells it by few, and most hours in one of them, or the wettest all in the last, have
// less than their share. Over it by steps of their own (`rare`), wide enough apart up there: a storm's heart told from its edge, or all of one has the rarest's rain.
fn spread_(f: f32, most: f32, fine: f32, rare: f32) -> f32 {
  let by: f32 = select(fine, rare, f > most);
  let off: f32 = log_(1.0 + by * abs(f - most)) / log_(1.0 + select(3.0, 2.6, f > most) * by);
  return clamp(0.5 + select(-0.5, 0.5, f > most) * off, 0.0, 1.0);
}
// Each layer's field there, 0 to 1: what the systems bring, how the air presses between them (under a high it sinks and clears), and less of the noise than of either.
fn weatherFields(d: vec3f, land: f32) -> vec4f {
  weatherSum_(d, land);
  let press: f32 = clamp(sky_.press, -30.0, 30.0);
  let f: vec4f = vec4f(
    1.8 * sky_.low - 0.017 * press + 0.42 * vast_ + 0.3 * broad_ + 0.22 * fine_,
    2.2 * sky_.middle - 0.019 * press + 0.28 * veil_ + 0.2 * fine_,
    1.25 * sky_.high + 0.3 * sky_.middle + 0.35 * sky_.tower - 0.015 * press + 0.55 * veil_ + 0.1 * fine_,
    1.2 * sky_.tower + 0.15 * sky_.rain - 0.012 * press + 0.8 * vast_ + 0.65 * broad_ + 0.35 * fine_);
  return vec4f(spread_(f.x, 0.02, 30.0, 8.0), spread_(f.y, 0.01, 50.0, 12.0), spread_(f.z, 0.02, 30.0, 8.0), spread_(f.w, 0.03, 10.0, 2.0));
}
// How often a field lies under its value there: as often at any share as at any other, wherever on the world.
fn even_(field: f32, layer: i32) -> f32 {
  let b: f32 = clamp((lat_ + 90.0) / 180.0, 0.0, 1.0) * 47.0;
  let k: f32 = clamp(field, 0.0, 1.0) * 31.0;
  let i: i32 = min(i32(b), 46) * 32 + min(i32(k), 30);
  let u: f32 = k - f32(min(i32(k), 30));
  let south: f32 = mix(systems_.even[i][layer], systems_.even[i + 1][layer], u);
  let north: f32 = mix(systems_.even[i + 32][layer], systems_.even[i + 33][layer], u);
  return mix(south, north, b - f32(min(i32(b), 46)));
}
// So much of a sky covered in the mean: none, some, all of it by how far over its cut a moment is. (At most so wide a ramp: `shares.rs` `RAMPS`.)
fn covered_(share: f32, even: f32, ramp: f32) -> f32 {
  if (share < 0.001) { return 0.0; }
  let wide: f32 = max(min(ramp, 2.0 * min(share, 1.0 - share)), 0.001);
  return clamp((even - 1.0 + share) / wide + 0.5, 0.0, 1.0);
}
// The same of a layer: under a dry sky thinner and wider, as much in the mean (its few clouds, all of one front's, stood as one hard white bar).
fn layered_(share: f32, even: f32, ramp: f32) -> f32 {
  let most: f32 = 0.55 + 0.45 * ease_(0.05, 0.4, share);
  return most * covered_(share / most, even, ramp);
}
// How hard it rains, mm/h: `often` of the hours, `hard` in the mean of those, few of them much harder.
fn falling_(often: f32, even: f32, hard: f32) -> f32 {
  if (often < 0.00002 || even <= 1.0 - often) { return 0.0; }
  return min(-log_(max((1.0 - even) / often, 0.0025)), 6.0) * hard;
}

// How near its sun is to where it stands at an hour of the day, 1 then, -1 half a day off, nought in the mean of any day; the less the nearer a pole, where it goes round level.
fn hourly_(d: vec3f, hour: f32) -> f32 {
  let s: vec4f = systems_.sun;
  let l: f32 = length(d.xz) * length(s.xz);
  // (How far past its noon, whichever way it turns.)
  let past: vec2f = vec2f(d.x * s.x + d.z * s.z, world_.windBelts_.z * (d.x * s.z - d.z * s.x)) / (0.2 + 0.8 * l);
  let at: vec2f = sinCos_((hour - 12.0) * 0.2617993877991494);
  return s.w * (past.x * at.y + past.y * at.x);
}
// The wind the systems turn there, m/s, over what always blows: that one's rain is in the climate already.
fn turning_(d: vec3f) -> vec3f {
  return combed_ - world_.windBelts_.z * mix(-6.0, 11.0, west_) * vec3f(d.z, 0.0, -d.x) / max(length(d.xz), 1e-4);
}
// How much more or less than its climate's a place has of each layer now (low, middle, high, towers), by its day and by how its land lifts the wind: one in the mean, so that
// the climate keeps what it has. Heaps after noon and towers late in the day over warm land; grey sheets and the sea's towers before dawn (part 03).
fn placeOwn_(d: vec3f, on: vec4f, skies: vec4f, place: vec4f) -> vec4f {
  let land: f32 = on.x;
  let warm: f32 = ease_(0.0, 18.0, on.y);
  let dawn: f32 = hourly_(d, 5.0);
  let east: vec3f = vec3f(d.z, 0.0, -d.x) / max(length(d.xz), 1e-4);
  let turn: vec3f = turning_(d);
  let up: f32 = (dot(turn, east) * place.x + dot(turn, cross(d, east)) * place.y) / 0.06;
  place_.z = up / (1.0 + abs(up));
  // (And by the noise between its lows: a mild spell, a cold one.)
  let air: f32 = clamp(airs_ + 2.6 * vast_ + 1.2 * broad_, -2.8, 2.6);
  place_.y = on.y + place.w * air * ease_(0.05, 0.3, systems_.season.z);
  let low: f32 = mix(0.12 * dawn, mix(0.22 * dawn, 0.45 * warm * hourly_(d, 13.5), on.z), land) + 0.5 * place_.z;
  let high: f32 = 0.15 * land * warm * hourly_(d, 20.0);
  let tower: f32 = mix(0.2 * dawn, 0.8 * warm * hourly_(d, 17.0), land) + 0.4 * place_.z;
  // (The less the more there is of it: no sky has more than all.)
  return max(vec4f(1.0) + vec4f(low, 0.6 * place_.z, high, tower) * (1.0 - skies), vec4f(0.0));
}
// How thick fog lies there, 0 to 1: over damp land in the still of a clear night, till some hours after its dawn; over a cold sea and its coast, day and night; of ice, in a great cold.
fn fogAt_(d: vec3f, on: vec4f, cold: f32) -> f32 {
  let calm: f32 = 1.0 - ease_(5.0, 13.0, length(turning_(d)));
  let still: f32 = calm * ease_(-3.0, 5.0, sky_.press + 12.0 * fine_);
  let open: f32 = (1.0 - ease_(0.3, 0.8, sky_.low)) * (1.0 - ease_(0.2, 0.7, sky_.middle));
  let night: f32 = on.x * ease_(0.15, 0.8, hourly_(d, 5.5)) * open * (1.0 - ease_(4.0, 7.5, on.w + 5.0 * broad_));
  let sea: f32 = calm * ease_(0.35, 0.9, sky_.low) * max(cold, 0.6 * (1.0 - on.x) * (1.0 - ease_(0.0, 0.2, on.z)));
  let ice: f32 = on.x * 0.7 * (1.0 - ease_(-34.0, -28.0, place_.y));
  return ease_(0.08, 0.45, max(max(still * night, sea), still * ice)) * ease_(0.05, 0.3, systems_.season.z);
}

// All of it at the way d, on such ground (how much land, its warmth, °C, how heaped its low clouds are of themselves, how far its air is from its dew point, °C), in a climate that has so much of low, middle and high clouds and towers over its season, and rain steady and in showers so often, so
// hard (`shares.rs` `Ground`); in sky_.
fn weatherAt(d: vec3f, on: vec4f, skies_: vec4f, falls_: vec4f, place: vec4f) {
  let f: vec4f = weatherFields(d, on.x);
  let own: vec4f = placeOwn_(d, on, skies_, place);
  let skies: vec4f = skies_ * own;
  // (What falls goes with the cloud it falls from.)
  let falls: vec4f = vec4f(falls_.x * own.y, falls_.y * own.w, falls_.zw);
  let deck: f32 = sky_.middle;
  let streaks: f32 = sky_.high;
  let middle: f32 = even_(f.y, 1);
  let towers: f32 = even_(f.w, 3);
  let clear: f32 = 1.0 - eye_;
  sky_.low = clear * layered_(skies.x, even_(f.x, 0), 0.6);
  sky_.middle = clear * layered_(skies.y, middle, 0.5);
  sky_.high = clear * layered_(skies.z, even_(f.z, 2), 0.8);
  sky_.tower = clear * covered_(skies.w, towers, 0.3);
  place_.w = clear * falling_(falls.x, middle, falls.z);
  sky_.rain = place_.w + clear * falling_(falls.y, towers, falls.w);
  // (Heaps in the cold air behind a front and round towers; a sheet under a front's own deck. An anvil spreads some three times as wide as what bears it.)
  let behind: f32 = select(0.0, ease_(80.0, 400.0, sky_.front) * (1.0 - ease_(1500.0, 2500.0, sky_.front)), sky_.arm < 0.0);
  let heaped: f32 = clamp(on.z + 0.4 * behind + 0.3 * sky_.tower - 0.6 * deck, 0.0, 1.0);
  sky_.kinds = vec4f(heaped, 1.0 - ease_(0.15, 0.6, deck), ease_(0.1, 0.5, streaks), clear * covered_(min(3.0 * skies.w, 0.9 * skies.z), towers, 0.3));
  let base: f32 = 0.125 * max(on.w, 0.5) * mix(0.7, 1.0, heaped);
  sky_.heights = vec2f(base, base + mix(0.3 + 0.5 * sky_.low, 0.5 + 2.2 * sky_.low * sky_.low, heaped));
  // (Its day's swing, held under cloud: least under an overcast.)
  let over: f32 = max(sky_.low, sky_.middle);
  place_.y += on.x * min(1.5 + 0.4 * on.w, 9.0) * mix(1.2, 0.6, over) * hourly_(d, 15.0);
  place_.x = fogAt_(d, on, place.z);
}

// How what is there goes on aloft, km/h east and north, there where weatherAt was last asked: as fast as its drift has it (`Systems::give`).
fn weatherAloft_(d: vec3f) -> vec2f {
  return vec2f(world_.windBelts_.z * mix(-22.0, 38.0, west_) * length(d.xz), 0.0);
}

// The wind 10 m over open ground there now, m/s, along the ground: what its belts always blow, harder and slacker by the hour (under the jets less than their mean, most of which is their
// storms'), and what its systems turn. Asked once weatherAt or weatherSum_ was, the same way.
fn weatherWind_(d: vec3f, land: f32) -> vec3f {
  let always: vec4f = windOver(d, land, systems_.drift.w);
  let own: f32 = select(1.0 - 0.16 * west_, 1.0, world_.locked_ > 0.5) * clamp(1.0 + 0.8 * vast_ + 0.5 * broad_, 0.4, 1.6);
  return always.w * own * always.xyz + (1.0 - (1.0 - WINDS_LAND_) * land) * gales_;
}

// For who asks the processor: its clouds and its towers; its rain, its air, its front and its arm.
fn weatherOf(d: vec3f, on: vec4f, skies: vec4f, falls: vec4f, place: vec4f) -> vec4f {
  weatherAt(d, on, skies, falls, place);
  return vec4f(sky_.low, sky_.middle, sky_.high, sky_.tower);
}
fn weatherAloft(d: vec3f) -> vec2f { return weatherAloft_(d); }
fn weatherWind(d: vec3f, land: f32) -> vec3f { return weatherWind_(d, land); }
fn weatherPlace() -> vec4f { return place_; }
fn weatherUnder() -> vec4f { return vec4f(sky_.rain, sky_.press, sky_.front, sky_.arm); }
