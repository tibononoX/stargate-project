//! uses: bound, made/blocks, textures/painting, textures/crystals
// Laid bare: grains of sand from edge to edge, soft uneven breaks; its layers are not in it (ascended/shaders/faced.wgsl lays them through the stone). Worn: the
// same, rubbed even.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let sand: f32 = grain_(uv, 901) + 0.7 * swell_(uv, 170, 902);
  let rough: f32 = swells_(uv, 28, 903, 4);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 905), 4, 906, 3);
  let big: vec2f = facets_(bent_(bent_(uv, 0.01, 14, 907), 0.004, 40, 908), 5, 909, 0.14);
  let broke: vec2f = mix(vec2f(0.06 * (big.y - 0.5), big.x), vec2f(0.0), worn);
  return vec2f(0.5 + broke.x + 0.1 * low + 0.08 * rough + 0.09 * sand, 0.5 + broke.y + 0.7 * low + (0.17 - 0.08 * worn) * rough + 0.045 * sand);
}
