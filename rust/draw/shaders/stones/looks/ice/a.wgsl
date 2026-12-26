//! uses: bound, made/blocks, ground/painting, stones/crystals
// Ice as it broke (rust-plan/20, part 15, I5): shallow scoops that meet in sharp ridges, small flat facets between; straight white cracks in it, few; bubbles in companies.
// Worn: its ridges gone, the same ice.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let grain: f32 = grain_(uv, 1601);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 1602), 4, 1603, 3);
  let at: vec2f = bent_(uv, 0.008, 9, 1604);
  let big: vec2f = scoops_(at, 4, 1605, 0.4);
  let mid: vec2f = facets_(at, 9, 1607, 0.36);
  let small: vec2f = facets_(at, 23, 1609, 0.3);
  let some: f32 = smoothstep(-0.12, 0.12, swells_(uv, 4, 1611, 2));
  let few: f32 = smoothstep(0.0, 0.2, swells_(uv, 5, 1612, 2));
  let crack: f32 = splits_(bent_(uv, 0.004, 21, 1613), 3, 1614, 0.24, 2.4, 0.008);
  let bubble: f32 = bubbles_(uv, 46, 1616, 0.5 * smoothstep(0.02, 0.24, swells_(uv, 3, 1617, 2)));
  let broke: f32 = (1.0 - 0.75 * worn) * (big.x + some * mid.x + 0.6 * few * small.x);
  return vec2f(0.5 + 0.07 * (big.y - 0.5) + 0.05 * some * (mid.y - 0.5) + 0.07 * low + 0.03 * grain + 0.2 * crack + 0.07 * bubble, 0.5 + broke + 0.12 * low + 0.02 * grain + 0.03 * crack);
}
