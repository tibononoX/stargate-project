//! uses: bound, made/blocks, textures/painting, textures/crystals
// Splintered: long narrow faces, all near one way, hairlines through them. Worn: smooth, a net of thin old cracks.
fn painted(uv: vec2f) -> vec2f {
  let sugar: f32 = grain_(uv, 995);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 996), 4, 997, 3);
  let hair: f32 = splits_(bent_(uv, 0.005, 18, 998), 5, 999, 0.22, 2.4, 0.016);
  if (fr.u_paint_variant == 1) {
    let net: f32 = (1.0 - smoothstep(0.01, 0.045, plates_(bent_(uv, 0.006, 16, 1001), 9, 1002).edge)) * smoothstep(-0.04, 0.16, swells_(uv, 4, 1004, 2));
    return vec2f(0.5 + 0.12 * low + 0.04 * sugar - 0.1 * net - 0.12 * hair, 0.5 + 0.5 * low + 0.02 * sugar - 0.1 * net - 0.14 * hair);
  }
  let long_: vec2f = vec2f(uv.x, 3.0 * uv.y);
  let big: vec2f = facets_(bent_(long_, 0.006, 14, 1006), 4, 1007, 0.34);
  let mid: vec2f = facets_(bent_(long_, 0.004, 30, 1009), 9, 1010, 0.3);
  return vec2f(0.5 + 0.12 * (big.y - 0.5) + 0.07 * (mid.y - 0.5) + 0.05 * low + 0.05 * sugar - 0.14 * hair, 0.5 + big.x + 0.8 * mid.x + 0.03 * sugar - 0.16 * hair);
}
