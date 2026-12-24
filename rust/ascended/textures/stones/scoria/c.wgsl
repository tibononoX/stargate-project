//! uses: bound, made/blocks, textures/painting, textures/crystals
// A bomb's crust, as a loaf's: its skin set hard in the air while its inside went on swelling, and split; holes to be seen down the cracks. Worn: its edges gone
// round, the cracks half filled.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let at: vec2f = bent_(bent_(uv, 0.024, 5, 1141), 0.007, 19, 1142);
  let rough: f32 = swells_(uv, 40, 1143, 3);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 1144), 4, 1145, 3);
  // (Each crack as wide as its inside swelled there: some gape, some are a line.)
  let big: vec2f = crust_(at, 5, 1146);
  let small: vec2f = crust_(at, 12, 1147);
  let gape: f32 = 0.012 + 0.13 * big.y * big.y;
  let wide: f32 = 1.0 - smoothstep(0.4 * gape, gape + 0.012, big.x);
  let thin: f32 = (1.0 - smoothstep(0.01, 0.045, small.x)) * step(0.62, small.y) * (1.0 - wide);
  let inside: f32 = bubbles_(uv, 58, 1150, 0.9);
  let few: f32 = bubbles_(uv, 40, 1152, 0.12);
  let dome: f32 = smoothstep(0.0, 0.4, big.x);
  return vec2f(0.56 + 0.1 * low + 0.06 * rough - (0.22 - 0.06 * worn) * wide - 0.12 * thin - 0.1 * wide * inside - 0.08 * few,
    0.55 + 0.5 * low + 0.1 * rough + 0.3 * dome - (0.75 - 0.35 * worn) * wide - 0.18 * thin - (0.35 - 0.15 * worn) * wide * inside - 0.18 * few);
}
