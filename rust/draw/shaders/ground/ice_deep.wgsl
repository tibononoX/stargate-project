//! uses: bound, falls, ground/clear, ground/drift, ground/ice_tones, ground/laid, ground/lake_net, ground/plates, made/inputs, made/nearWaterPaint, mirrored

// Clear ice near, seen into (rust-plan/20, part 15): in the place of ice_flat.wgsl in the program of the tiles that hold some (pass/sort.wgsl `ICE`), no other land's
// paying for it. Its ground is painted with the mean of what is seen into it, `ICE_INTO_`; here, that goes out and what is seen into it there comes in.
// How much of it is worked out there: none by a pixel 0.11 m wide, short of where its tiles end (pass/sort.wgsl); none where the ground's relief is seen in no depth.
fn iceNear_(px: f32) -> f32 { return select(0.0, iceInto_ * (1.0 - smoothstep(0.02, 0.11, px)), fr.u_parallax > 0.0); }
fn iceDeep_(c: vec3f, p: vec2f, rel: vec3f, px: f32) -> vec3f {
  let much: f32 = iceNear_(px);
  if (much <= 0.004) {
    return c;
  }
  let sun: vec2f = fr.u_sunTo.xz / max(length(fr.u_sunTo.xz), 1e-3);
  return max(c + much * (clearIce_(p, rel, sun, px) - ICE_INTO_), vec3f(0.0));
}
// How much of a frozen lake's clear top is seen there, no snow on it: the star shines in it.
var<private> lakeTop_: f32 = 0.0;
// The snow on a lake near, 0 to 1, where so much of it lies (`some`, lakeIce.wgsl `lakeCovered_`): the same, its thin parts broken into threads and grains.
fn lakeDrifts_(p: vec2f, some: f32, px: f32) -> f32 {
  let w: vec2f = lakeWind_(p);
  // (Thin snow is not a mist: it lies in threads and grains, as many as make up its share, with bare ice between.)
  let grain: f32 = 0.34 * onDrift_(w / vec2f(1.9, 0.11), 982u) + 0.26 * onDrift_(w / vec2f(0.55, 0.035), 984u) + 0.40 * fineIn_(p, 0.21, 983u, px);
  let from_: f32 = clamp(0.5 + 1.7 * (grain - 0.5), 0.05, 0.95);
  let soft: f32 = 0.05 + 4.0 * px;
  return mix(smoothstep(from_ - soft, from_ + soft, some), some, smoothstep(0.03, 0.08, px));
}
// A lake's ice near, in the place of the same laid flat (lake_net.wgsl), which it goes to as a pixel grows too wide for its depth: its plates, over what its water shows of its bed, its snow on them.
fn lakeIce_(c_in: vec3f, p: vec2f, rel: vec3f, px: f32) -> vec3f {
  let some: f32 = lakeSnow_;
  let c: vec3f = lakeFlat_(c_in, p, rel, px);
  // (Beyond, its walls laid flat are as wide, and what lies under it slides the same.)
  let much: f32 = select(0.0, lakeK_ * (1.0 - smoothstep(0.02, 0.055, px)), fr.u_parallax > 0.0);
  if (much <= 0.004) {
    return c;
  }
  let snow: f32 = lakeDrifts_(p, some, px);
  var seen: vec3f = fr.u_snow * 0.97;
  if (snow < 0.995) {
    let sun: vec2f = fr.u_sunTo.xz / max(length(fr.u_sunTo.xz), 1e-3);
    seen = mix(platesOver_(underIce_, p, rel, sun, px), seen, snow);
  }
  seen = longCracks_(seen, p, wayIn_(rel), clamp(-rel.y / max(length(rel), 1e-3), 0.02, 1.0), snow, px);
  let white: f32 = max(snow, lakeFrost_);
  lakeTop_ = much * (1.0 - white);
  lakeSnow_ = mix(lakeSnow_, white, much);
  return mix(c, seen, much);
}
// How much of wet ground's own shine it has near: little, or the star stood in it as a lamp in a mist, ten degrees wide.
fn iceDull_(px: f32) -> f32 { return 1.0 - 0.8 * iceNear_(px); }
// Smoother than wet ground: more of the sky from low over it, and the star itself, small and bright, broken by what is uneven of its top.
fn iceGlint_(p: vec2f, look: vec3f, sun: vec3f, ambient: vec3f, direct: vec3f, px: f32) -> vec3f {
  if (lakeTop_ > 0.004) {
    let flat_: vec3f = normalize(v_out + 0.02 * vec3f(patches_(p, 0.9, 0.5, 955u, px), 0.0, patches_(p, 0.9, 2.0, 956u, px)));
    return 2.6 * lakeTop_ * pow(max(dot(flat_, normalize(look + sun)), 0.0), 5000.0) * direct;
  }
  let much: f32 = iceNear_(px);
  if (much <= 0.004) {
    return vec3f(0.0);
  }
  let wavy: vec2f = 0.05 * vec2f(patches_(p, 0.31, 0.5, 951u, px), patches_(p, 0.31, 2.0, 952u, px)) + 0.035 * vec2f(patches_(p, 0.047, 1.1, 953u, px), patches_(p, 0.047, 2.7, 954u, px));
  let n: vec3f = normalize(mix(v_out, g_n, 0.35) + vec3f(wavy.x, 0.0, wavy.y));
  let low: f32 = pow(1.0 - clamp(dot(n, look), 0.0, 1.0), 4.0);
  let glint: f32 = pow(max(dot(n, normalize(look + sun)), 0.0), 5000.0);
  let to: vec3f = reflect(-look, n);
  // (As off what is rough: the sky low down, in a valley, is behind its slopes.)
  let over_: vec3f = skyRough_(to, ambient);
  return 0.85 * much * (0.55 * low * over_ + 2.6 * glint * direct);
}
