//! uses: bound, made/blocks, textures/painting, textures/crystals
// In its rind: a brown skin as thick as a finger is wide, crazed here and there, flaked off in plates over its dark core. Its tone says which of the two it is
// (ascended/shaders/faced.wgsl): some 0.64 the skin, some 0.36 the core. Worn: the skin thin, rubbed through where it is proud, no edge to it.
fn painted(uv: vec2f) -> vec2f {
  let at: vec2f = bent_(bent_(uv, 0.008, 9, 851), 0.003, 44, 852);
  let rough: f32 = swells_(uv, 34, 855, 3);
  if (fr.u_paint_variant == 1) {
    let on: f32 = smoothstep(-0.34, 0.06, swells_(at, 5, 859, 5) + 0.25 * rough);
    let low: f32 = swells_(bent_(uv, 0.02, 5, 868), 3, 869, 2);
    return vec2f(0.36 + 0.28 * on + 0.07 * rough + 0.06 * low, 0.5 + 0.1 * on + 0.6 * low + 0.1 * rough);
  }
  let skin: vec2f = sheet_(at, 6, 853, -0.03);
  let bare: f32 = 1.0 - skin.x;
  let mid: vec2f = facets_(bent_(bent_(uv, 0.007, 20, 860), 0.003, 60, 861), 12, 862, 0.42);
  // (Its cracks: a net of straight ones, there in places alone.)
  let net: f32 = (1.0 - smoothstep(0.012, 0.05, plates_(at, 15, 864).edge)) * smoothstep(0.02, 0.2, swells_(uv, 5, 866, 2));
  return vec2f(0.36 + 0.28 * skin.x - 0.05 * skin.y + 0.05 * bare * (mid.y - 0.5) - 0.07 * net * skin.x + 0.07 * rough,
    0.42 + 0.5 * skin.x + bare * mid.x - 0.14 * net * skin.x + 0.1 * rough);
}
