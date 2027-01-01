//! uses: bound, ground/clear, ground/cracks_near, ground/drift, ground/laid, ground/lake_net, ground/plates, lakeIce, made/inputs, made/nearWaterPaint

// A frozen lake near, seen into (rust-plan/20, part 15, I8): in the place of lake_flat.wgsl in the program of the tiles that hold one (pass/sort.wgsl `LAKE`), no other land's paying
// for it: carried by all the near land's programs, it cost a wall of ice 1.4 ms of a frame at 2560 by 1440, no lake in sight (2026-12-25).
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
// The star in its clear top.
fn lakeGlint_(p: vec2f, look: vec3f, sun: vec3f, direct: vec3f, px: f32) -> vec3f {
  if (lakeTop_ <= 0.004) {
    return vec3f(0.0);
  }
  let flat_: vec3f = normalize(v_out + 0.02 * vec3f(patches_(p, 0.9, 0.5, 955u, px), 0.0, patches_(p, 0.9, 2.0, 956u, px)));
  return 2.6 * lakeTop_ * pow(max(dot(flat_, normalize(look + sun)), 0.0), 5000.0) * direct;
}
