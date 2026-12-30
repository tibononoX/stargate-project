//! uses: bound, lowSun, made/blocks, made/globe

// The rim of the world's air as it is seen from outside it, its sun low behind it or under it (docs/rust-plan/15-the-new-light/11-the-sunrise-from-orbit.md; the owner,
// 2026-12-29): a deep blue thread, pale under it, orange along the ground's edge, red where the sun is about to come up. Summed by four wavelengths where all other air is
// by three by day, the sun's way bent by the air, by a table of the world's own air (`lowSun`). By day the rim is as it was; from the ground up to where this takes over,
// `airLight` sums a low sun's by the same four.
// Steps on each side of where the way passes nearest the ground.
const RIM_STEPS_ = 16;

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
  let its: LowAir_ = lowAir_(d);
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
    let n: vec4f = densities(max(length(at) - 1.0, 0.0));
    let gone: vec4f = lowTakes_(its, n) * dt;
    sum += thr * lowSends_(its, at, d, n, 1.0) * lowWithin_(gone) * dt;
    thr *= exp(-gone);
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
