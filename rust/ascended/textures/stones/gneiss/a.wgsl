//! uses: bound, made/blocks, textures/painting, textures/crystals
// Banded: small grains locked together, broken in flat faces; its bands, light and dark, are not in it (ascended/shaders/faced.wgsl lays them through the stone).
// Worn: smooth, its grains hardly felt.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let grains: vec2f = crystals_(bent_(uv, 0.003, 60, 1161), 150, 1162);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 1164), 4, 1165, 3);
  let rough: f32 = swells_(uv, 34, 1166, 3);
  let big: vec2f = facets_(bent_(bent_(uv, 0.008, 12, 1167), 0.004, 38, 1168), 4, 1169, 0.07);
  let mid: vec2f = facets_(bent_(uv, 0.005, 34, 1171), 13, 1172, 0.1);
  let some: f32 = smoothstep(-0.04, 0.16, swells_(uv, 5, 1174, 2));
  let broke: vec2f = (1.0 - worn) * vec2f(0.05 * (big.y - 0.5) + 0.05 * some * (mid.y - 0.5), big.x + some * mid.x);
  return vec2f(0.5 + broke.x + 0.5 * grains.x + 0.08 * low + 0.05 * rough, 0.5 + broke.y + 0.35 * grains.y + 0.5 * low + (0.1 - 0.04 * worn) * rough);
}
