//! uses: bound, made/blocks, textures/painting, textures/crystals
// Split clean: smooth faces, thin sheets come off one over another, broken straight at their edges; its leaves are not in it (ascended/shaders/faced.wgsl lays them
// through the stone). Worn: hardly a step left.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let at: vec2f = bent_(uv, 0.004, 26, 961);
  let first: vec2f = sheet_(at, 4, 962, 0.0);
  let next: vec2f = sheet_(at, 6, 964, 0.1);
  let last: vec2f = sheet_(at, 9, 966, 0.19);
  let fine: f32 = swells_(uv, 60, 968, 2);
  let low: f32 = swells_(uv, 4, 969, 3);
  let much: f32 = 1.0 - 0.72 * worn;
  return vec2f(0.5 + much * (0.05 * first.x + 0.05 * next.x + 0.05 * last.x - 0.07 * max(first.y, max(next.y, last.y))) + 0.12 * low + 0.05 * fine,
    0.4 + much * (0.4 * first.x + 0.34 * next.x + 0.28 * last.x) + 0.3 * low + 0.06 * fine);
}
