//! uses: bound, made/blocks, made/globe

// The rim of the world's air as it is seen from outside it, its sun low behind it or under it (docs/rust-plan/15-the-new-light/11-the-sunrise-from-orbit.md; the owner,
// 2026-12-29): a deep blue thread, pale under it, orange along the ground's edge, red where the sun is about to come up. Summed by four wavelengths where all other air is
// by three, the sun's way bent by the air, by a table of the world's own air (rules/src/light/rim.rs, whose rows and columns these are). By day, and from the ground, the
// rim is as it was.
@group(3) @binding(152) var u_rim: texture_2d<f32>;
const RIM_WIDE_ = 64.0;
const RIM_SUNS_ = 48.0;
const RIM_MANY_ = 16.0;
const RIM_HIGH_ = 114.0;
// How much of what haze scatters goes nearly straight on, and how straight: its drops' own bright ring round the sun.
const RIM_ON_ = 0.2;
const RIM_STRAIGHT_ = 0.95;
// Steps on each side of where the way passes nearest the ground.
const RIM_STEPS_ = 16;

fn rimRead_(column: f32, row: f32) -> vec4f {
  return textureSampleLevel(u_rim, held, vec2f((column + 0.5) / RIM_WIDE_, (row + 0.5) / RIM_HIGH_), 0.0);
}
// How much of the air's own light is summed so from where the eye is: none on foot, all from where the air ends; none from so far that the rim is a thread.
fn rimFrom_() -> f32 {
  return smoothstep(0.3, 1.0, fr.u_globe.y / max(fr.u_airs.z, 1e-9)) * (1.0 - smoothstep(4.0, 12.0, fr.u_globe.y));
}
// What is seen of a sun through the air, wherever the eye is, from the ground out to space (`Turns`, `Sky::bent_down`; the owner, 2026-12-29: "both should be the same
// effect that gradually and realistically shifts as you go higher"): one way of its light, turned by the air and reddened by it. In space it is as where its way leaves the air.
struct RimWay_ { row: f32, looks: f32, met: bool }
fn rimWay_(e: f32) -> RimWay_ {
  let top: f32 = max(fr.u_airs.z, 1e-9);
  let high: f32 = max(fr.u_globe.y, 0.0);
  if (high <= top) {
    return RimWay_(sqrt(high / top) * (RIM_SUNS_ - 1.0), sin(radians(e)), true);
  }
  let straight: f32 = (1.0 + high) * cos(radians(e)) - 1.0;
  if (e >= 0.0 || straight >= top) {
    return RimWay_(RIM_SUNS_ - 1.0, 1.0, false);
  }
  return RimWay_(RIM_SUNS_ - 1.0, -sqrt((top - straight) * (2.0 + top + straight)) / (1.0 + top), true);
}
fn rimColumn_(sine: f32, low: f32) -> f32 { return pow(clamp((sine - low) / (1.0 - low), 1e-9, 1.0), 0.3333333) * (RIM_WIDE_ - 1.0); }
// The lowest a sun is seen from that row: how high it truly is, how high it looks, sines.
fn rimLows_(row: f32) -> vec2f { return rimRead_(row, RIM_SUNS_ + RIM_MANY_).xy; }
// By how much what looks so high, degrees, is turned down by the air on its way, radians.
fn rimTurnAll_(way: RimWay_) -> f32 {
  return rimRead_(rimColumn_(way.looks, rimLows_(way.row).y), RIM_SUNS_ + RIM_MANY_ + 2.0 + way.row).x;
}
fn rimTurn_(e: f32) -> f32 {
  let way: RimWay_ = rimWay_(e);
  if (!way.met) {
    return 0.0;
  }
  return rimTurnAll_(way) * (1.0 - smoothstep(4.0, 12.0, fr.u_globe.y));
}
// Where a look truly goes once out of the air, turned down by it on its way; the look itself, to the last bit, where nothing turns it.
fn rimTruly_(d: vec3f) -> vec3f {
  let e: f32 = asin(clamp(d.y, -1.0, 1.0));
  let turned: f32 = rimTurn_(degrees(e));
  if (turned <= 0.0) {
    return d;
  }
  return normalize(vec3f(d.x, 0.0, d.z) * cos(e - turned) / max(1e-6, length(d.xz)) + vec3f(0.0, sin(e - turned), 0.0));
}
// What the air leaves of a sun's light there, by colour.
fn rimLeaves_(e: f32) -> vec3f {
  let way: RimWay_ = rimWay_(e);
  if (!way.met) {
    return vec3f(1.0);
  }
  let truly: f32 = sin(asin(clamp(way.looks, -1.0, 1.0)) - rimTurnAll_(way));
  return clamp(rimColour_(exp(-rimRead_(rimColumn_(truly, rimLows_(way.row).x), way.row))), vec3f(0.0), vec3f(1.0));
}
// How high the world's edge looks, radians.
fn rimEdge_() -> f32 {
  let low: f32 = rimLows_(rimWay_(0.0).row).y;
  if (fr.u_globe.y <= max(fr.u_airs.z, 1e-9)) {
    return asin(low);
  }
  return -acos(min((1.0 + fr.u_airs.z) * sqrt(1.0 - low * low) / (1.0 + fr.u_globe.y), 1.0));
}
// How many looks a pixel is, one over another, where a sun is near: as many as the air presses it flat, or its edge would crawl as it comes.
fn rimLooks_(e: f32, d: vec3f) -> i32 {
  let turned: f32 = rimTurn_(e);
  if (turned < 1e-4) {
    return 1;
  }
  let up: f32 = radians(e) - turned;
  let t: vec3f = vec3f(d.x, 0.0, d.z) * cos(up) / max(1e-6, length(d.xz)) + vec3f(0.0, sin(up), 0.0);
  var near: bool = length(t - fr.u_sunway) < 3.0 * fr.u_seen.x + 0.004;
  for (var i: i32 = 0; i < min(2, fr.u_sunCount); i++) {
    near = near || length(t - fr.u_suns[i].xyz) < 3.0 * fr.u_suns[i].w + 0.004;
  }
  if (!near) {
    return 1;
  }
  return clamp(i32(ceil(0.9 + (rimTurn_(e - 0.02) - rimTurn_(e + 0.02)) / radians(0.04))), 1, 6);
}
fn rimNumber_(k: i32) -> vec4f { return textureLoad(u_rim, vec2i(k, 65), 0); }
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

// `globeOver` (the suns left out of what is behind: `rimLeaves_`), but for a way that goes on past the ground, out through the air and away, while the sun is low where it passes nearest.
fn rimOver_(behind: vec3f, d: vec3f, px: f32) -> vec3f {
  let up: vec3f = fr.u_frame[1];
  let o: vec3f = up * (1.0 + fr.u_globe.y);
  let air: vec2f = meets(up, d, fr.u_airs.z);
  let from_: f32 = max(air.x, 0.0);
  let mid: f32 = -dot(o, d);
  if (fr.u_airs.z < 1e-6 || air.x > air.y || mid <= from_) {
    return globeOver(behind, d, px);
  }
  let near: vec3f = o + d * mid;
  let lowest: f32 = length(near);
  // (None on foot, all of it from where the air ends; the sun some 6 degrees over the ground there, less and less of it, none from 14.)
  let share: f32 = rimFrom_() * (1.0 - smoothstep(0.1, 0.25, dot(near, fr.u_sunAt) / lowest));
  let land: vec2f = meets(up, d, world_.globeUnder_ + min(fr.u_globe.y, 0.0));
  if (share <= 0.0 || (land.x <= land.y && land.x > 0.0)) {
    return globeOver(behind, d, px);
  }
  let gas: vec4f = rimNumber_(0);
  let gasTakes: vec4f = rimNumber_(1);
  let dust: vec4f = rimNumber_(2);
  let dustTakes: vec4f = rimNumber_(3);
  let haze: vec4f = rimNumber_(4);
  let hazeTakes: vec4f = rimNumber_(5);
  let ozoneTakes: vec4f = rimNumber_(6);
  let dustG: vec4f = rimNumber_(7);
  let c: f32 = dot(d, fr.u_sunAt);
  let gasPhase: f32 = phaseR(c);
  let dustPhase: vec4f = rimPhase_(dustG, c);
  let hazePhase: vec4f = rimHaze_(c);
  var thr: vec4f = vec4f(1.0);
  var sum: vec4f = vec4f(0.0);
  for (var i: i32 = 0; i < 2 * RIM_STEPS_ + fr.u_zero; i++) {
    // (Closer steps where the air is thickest.)
    let past: bool = i >= RIM_STEPS_;
    let k: f32 = select(f32(RIM_STEPS_ - i), f32(i - RIM_STEPS_), past);
    let end: f32 = select(from_ - mid, air.y - mid, past);
    let t0: f32 = end * pow(k / f32(RIM_STEPS_) + 1e-9, 1.7);
    let t1: f32 = end * pow((k + select(-1.0, 1.0, past)) / f32(RIM_STEPS_) + 1e-9, 1.7);
    let dt: f32 = t1 - t0;
    let at: vec3f = near + d * (0.5 * (t0 + t1));
    let r: f32 = length(at);
    let high: f32 = max(r - 1.0, 0.0);
    let n: vec4f = densities(high);
    let sg: vec4f = gas * n.x;
    let sd: vec4f = dust * n.y;
    let sh: vec4f = haze * n.z;
    let all_: vec4f = sg + sd + sh;
    let gone: vec4f = (gasTakes * n.x + dustTakes * n.y + hazeTakes * n.z + ozoneTakes * n.w) * dt;
    let left: vec4f = exp(-gone);
    let w: vec4f = mix(1.0 - 0.5 * gone, (1.0 - left) / max(gone, vec4f(1e-6)), step(vec4f(1e-3), gone)) * dt;
    let root_: f32 = sqrt(clamp(high / fr.u_airs.z, 0.0, 1.0));
    let sun: f32 = dot(at, fr.u_sunAt) / r;
    var S: vec4f = rimSun_(root_, sun) * (sg * gasPhase + sd * dustPhase + sh * hazePhase) + rimMany_(root_, sun) * all_;
    for (var b: i32 = 0; b < 6; b++) {
      let body: vec4f = fr.u_bodyLight[b];
      if (body.w <= 0.0) {
        break;
      }
      let cb: f32 = dot(d, fr.u_bodyAt[b]);
      let mu: f32 = dot(at, fr.u_bodyAt[b]) / r;
      S += vec4f(body.z, body.y, mix(body.y, body.x, 0.6), body.x)
        * (rimSun_(root_, mu) * (sg * phaseR(cb) + sd * rimPhase_(dustG, cb) + sh * rimHaze_(cb)) + rimMany_(root_, mu) * all_);
    }
    sum += thr * S * w;
    thr *= left;
  }
  // (A way that looks as low as the world's edge is bent into the ground.)
  let clear_: f32 = clamp((asin(clamp(dot(d, up), -1.0, 1.0)) - rimEdge_()) / (0.7 * px) + 0.5, 0.0, 1.0);
  let through: vec3f = clamp(rimColour_(thr), vec3f(0.0), vec3f(1.0));
  // (Its own glow at night, as `airLight` has it.)
  let wide: f32 = 0.8862269 * fr.u_glowAt.y;
  let inGlow: f32 = inBall(o, d, from_, air.y, 1.0 + fr.u_glowAt.x + wide) - inBall(o, d, from_, air.y, 1.0 + fr.u_glowAt.x - wide);
  let light: vec3f = fr.u_star * rimColour_(sum) + fr.u_airglow * inGlow * select(vec3f(1.0), through, length(o) < 1.0 + fr.u_glowAt.x);
  let rim: vec3f = throughAir(behind, through * clear_, asSeen(fr.u_globe.z * light));
  if (share < 1.0) {
    return mix(globeOver(behind, d, px), rim, share);
  }
  return rim;
}
