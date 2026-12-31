//! uses: bound, cloud_met, clouded, made/blocks

// What the clouds' pass (pass/clouds.wgsl) asks of them besides at its own pixel, at half its size, a quarter of the work: it was half of what they cost from high up
// (docs/rust-plan/14-finishing-the-game/slow.md). Of every other pixel each way: the shade on what stands there (1: none); how high their tops stand towards the sun, km;
// how far off what stands there is, the logarithm of its metres (-100: nothing does); 1 where they are seen.
@fragment
fn pixels(@builtin(position) px: vec4f, @location(0) window: vec2f) -> @location(0) vec4f {
  // (The first of its four pixels, itself: a quarter of a point of this picture's before its middle.)
  let deep: f32 = textureLoad(u_onceDepth, 2 * vec2i(px.xy), 0);
  let w: Way_ = wayAt_(window - 0.25 * (dpdx(window) + dpdy(window)), deep);
  let sun: vec3f = fr.u_toMap * fr.u_sunAt;
  var told: vec4f = vec4f(1.0, 0.0, -100.0, 0.0);
  if (deep > 0.0) {
    told.z = log2(w.land * world_.R_);
    told.x = shadeOn_(w.o, w.to, w.land, w.pixel, sun);
  }
  if (w.sees) {
    told.w = 1.0;
    let d: vec3f = normalize(w.o + w.to * w.off);
    let on: vec3f = fr.u_toMap * d;
    let wide: f32 = wideAt_(w, d);
    if (!w.under && sidesAt_(wide) > 0.0 && dot(on, sun) > -0.1) { told.y = aheadStands_(on, sun, wide); }
  }
  return told;
}
