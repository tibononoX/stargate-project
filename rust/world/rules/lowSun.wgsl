//! uses: bound, made/blocks, made/globe

// A low sun's light in the air in its true colours, by four wavelengths (docs/rust-plan/15-the-new-light, parts 11 and 12): the rim from orbit reads it, and `airLight`
// for the sky, the far hills and all else that has air before it. The light reddens twice, on its way in and on its way to the eye, which no sum by three can tell: by
// three a dusk came out lilac overhead and too red round the sun. All of it is worked out from the world's own gases, dust, haze and ozone and how thick they lie
// (rules/src/light/rim.rs, whose rows and columns these are).
// (In the picture of the star's light through the air, `u_through`, under its own rows: the near land's colour reads as many pictures as a card allows.)
const RIM_UNDER_ = vec2f(256.0, 64.0);
const RIM_WIDE_ = 64.0;
const RIM_SUNS_ = 48.0;
const RIM_MANY_ = 16.0;
const RIM_HIGH_ = 114.0;
// How much of what haze scatters goes nearly straight on, and how straight: its drops' own bright ring round the sun.
const RIM_ON_ = 0.2;
const RIM_STRAIGHT_ = 0.95;

fn rimRead_(column: f32, row: f32) -> vec4f {
  return look_u_through(vec2f(column + 0.5, row + 0.5 + RIM_UNDER_.y) / (RIM_UNDER_ + vec2f(0.0, RIM_HIGH_)), 0.0);
}
fn rimNumber_(k: i32) -> vec4f { return textureLoad(u_through, vec2i(k, 129), 0); }
// What is left of a star's light so high up (`up`: the root of its share of the air), its height's sine `sun`.
fn rimSun_(up: f32, sun: f32) -> vec4f {
  let low: f32 = rimRead_(up * (RIM_SUNS_ - 1.0), RIM_SUNS_ + RIM_MANY_).x;
  let shows: f32 = clamp((sun - low) / 0.0094 + 0.5, 0.0, 1.0);
  if (shows <= 0.0) {
    return vec4f(0.0);
  }
  let g: f32 = pow(clamp((sun - low) / (1.0 - low), 1e-9, 1.0), 0.3333333);
  return shows * exp(-rimRead_(g * (RIM_WIDE_ - 1.0), up * (RIM_SUNS_ - 1.0)));
}
fn rimMany_(up: f32, sun: f32) -> vec4f {
  let v: f32 = (-0.1 + sqrt(0.01 + 3.6 * abs(sun))) / 1.8;
  return rimRead_((select(-v, v, sun >= 0.0) + 1.0) * 0.5 * (RIM_WIDE_ - 1.0), RIM_SUNS_ + up * (RIM_MANY_ - 1.0));
}
// How much of the four's sum is taken for the light all else is seen by, by the sine of the sun's height: under 5 degrees all of it, from 15 none (`low_sun.rs` `low`).
fn rimLow_(sun: f32) -> f32 { return 1.0 - smoothstep(0.087, 0.259, sun); }
fn rimPhase_(g: vec4f, c: f32) -> vec4f {
  let g2: vec4f = g * g;
  return 0.1193662 * (1.0 - g2) * (1.0 + c * c) / ((2.0 + g2) * pow(max(vec4f(1e-4), 1.0 + g2 - 2.0 * g * c), vec4f(1.5)));
}
fn rimHaze_(c: f32) -> vec4f {
  return mix(rimPhase_(vec4f(fr.u_airs2.w), c), rimPhase_(vec4f(RIM_STRAIGHT_), c), RIM_ON_);
}
// Light by the four, as the screen's three: what no screen can give held softly at its purest.
fn rimColour_(x: vec4f) -> vec3f {
  let c: vec3f = vec3f(dot(rimNumber_(8), x), dot(rimNumber_(9), x), dot(rimNumber_(10), x));
  let y: f32 = dot(c, vec3f(0.2126, 0.7152, 0.0722));
  if (y <= 0.0) {
    return vec3f(0.0);
  }
  let pure_: f32 = (y - min(c.x, min(c.y, c.z))) / y / 0.92;
  if (pure_ < 0.05) {
    return c;
  }
  return max(vec3f(0.0), y + (c - y) * pow(1.0 - exp(-pure_ * pure_ * pure_), 0.3333333) / pure_);
}

// How much of the four's sum a way has, by the sun's height over the point of it nearest the ground.
fn lowShare_(o: vec3f, d: vec3f, t0: f32, t1: f32) -> f32 {
  if (fr.u_airs.z < 1e-6) {
    return 0.0;
  }
  let near: vec3f = o + d * clamp(-dot(o, d), t0, t1);
  return rimLow_(dot(near, fr.u_sunAt) / length(near));
}
// The least another body may give, a share of the star's light, to be summed in the air where the star stands so high (its height's sine): by day a moon's light is lost in
// the star's own (under a thousandth of what the same air sends of it), and a planet's by the first of the sun. At night all are.
fn leastLit_(sun: f32) -> f32 { return select(select(0.0, 1e-8, sun > 0.0), 2e-5, sun > 0.1); }
fn litOf_(b: i32) -> f32 { return dot(fr.u_bodyLight[b].xyz, vec3f(0.2126, 0.7152, 0.0722)); }
// Under this, the sine of its height, a faint body gives not even the top of the air anything one could tell from the air's own glow.
fn underAll_() -> f32 { return -0.2 - sqrt(2.0 * fr.u_airs.z); }
// One step of such a way, its air as thick as `n` (`densities`): the light it sends that way, by the four, a unit long; `opens`: how much of the sun's own comes there.
struct LowAir_ { gas: vec4f, gasTakes: vec4f, dust: vec4f, dustTakes: vec4f, haze: vec4f, hazeTakes: vec4f, ozoneTakes: vec4f, dustG: vec4f, dustPhase: vec4f, hazePhase: vec4f, gasPhase: f32 }
fn lowAir_(d: vec3f) -> LowAir_ {
  let c: f32 = dot(d, fr.u_sunAt);
  let g: vec4f = rimNumber_(7);
  return LowAir_(rimNumber_(0), rimNumber_(1), rimNumber_(2), rimNumber_(3), rimNumber_(4), rimNumber_(5), rimNumber_(6), g, rimPhase_(g, c), rimHaze_(c), phaseR(c));
}
fn lowTakes_(a: LowAir_, n: vec4f) -> vec4f { return a.gasTakes * n.x + a.dustTakes * n.y + a.hazeTakes * n.z + a.ozoneTakes * n.w; }
fn lowSends_(a: LowAir_, at: vec3f, d: vec3f, n: vec4f, opens: f32) -> vec4f {
  let r: f32 = length(at);
  let root_: f32 = sqrt(clamp((r - 1.0) / fr.u_airs.z, 0.0, 1.0));
  let sg: vec4f = a.gas * n.x;
  let sd: vec4f = a.dust * n.y;
  let sh: vec4f = a.haze * n.z;
  let all_: vec4f = sg + sd + sh;
  let sun: f32 = dot(at, fr.u_sunAt) / r;
  var S: vec4f = opens * rimSun_(root_, sun) * (sg * a.gasPhase + sd * a.dustPhase + sh * a.hazePhase) + rimMany_(root_, sun) * all_;
  let least: f32 = leastLit_(sun);
  let under: f32 = underAll_();
  for (var b: i32 = 0; b < 6; b++) {
    let body: vec4f = fr.u_bodyLight[b];
    // (The brightest first: none after one that is too faint.)
    if (body.w <= 0.0 || litOf_(b) <= least) {
      break;
    }
    let mu: f32 = dot(at, fr.u_bodyAt[b]) / r;
    if (mu <= under && body.w < 1.5) {
      continue;
    }
    let cb: f32 = dot(d, fr.u_bodyAt[b]);
    S += vec4f(body.z, body.y, mix(body.y, body.x, 0.6), body.x)
      * (rimSun_(root_, mu) * (sg * phaseR(cb) + sd * rimPhase_(a.dustG, cb) + sh * rimHaze_(cb)) + rimMany_(root_, mu) * all_);
  }
  return S;
}
fn lowWithin_(gone: vec4f) -> vec4f {
  return mix(1.0 - 0.5 * gone, (1.0 - exp(-gone)) / max(gone, vec4f(1e-6)), step(vec4f(1e-3), gone));
}
