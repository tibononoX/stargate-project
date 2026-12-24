//! uses: bound, made/blocks, textures/painting, textures/stone
// Its colours by the scale.

// Salt or lime: a pan of wide plates, most of them six-sided, whose edges grew into raised ragged rims, crumbling, split along their tops, the plates blistered
// and pitted; its second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 1071, 0.6, 0.6, 0.3);
  }
  let low: f32 = swells_(uv, 3, 1081, 3);
  let p: Plate_ = columns_(bent_(bent_(uv, 0.03, 5, 1083), 0.008, 24, 1085), vec2i(5, 6), 1087);
  let rough: f32 = swells_(uv, 34, 1089, 5);
  // (The rim: high along the joint, wide here and nearly gone there, its outer side steep and ragged; a hollow of shade at its foot.)
  let grew: f32 = smoothstep(-0.45, 0.35, swells_(uv, 7, 1091, 2));
  let wide: f32 = max(0.012, 0.035 + 0.075 * grew + 0.1 * rough);
  let rim: f32 = (1.0 - smoothstep(0.35 * wide, wide, p.edge)) * mix(0.35, 1.0, grew) * (0.8 + 0.6 * rough);
  let foot: f32 = (1.0 - smoothstep(wide, wide + 0.09, p.edge)) * smoothstep(0.7 * wide, wide, p.edge) * grew;
  let split: f32 = (1.0 - smoothstep(0.004, 0.02, p.edge)) * grew;
  let blister: Laid_ = things_(uv, 24, 1093, Things_(0.6, 0.3, 1.1, 1.8, 1.3, 9, 0.95, 0.5, 0.0, 0.0, 2.0, 0.1, vec3f(0.05, -0.1, 0.35), 4, 0.0));
  let pit: f32 = pits_(uv, 60, 1097, 0.1);
  let grain: f32 = grain_(uv, 1099);
  return vec2f(0.46 + 0.06 * low + 0.1 * rough + 0.1 * rim - 0.07 * foot - 0.2 * split + 0.05 * smoothstep(0.0, 0.2, blister.h) - 0.1 * pit + 0.05 * grain,
    clamp(0.26 + 0.12 * low + 0.07 * rough + 0.34 * rim - 0.14 * split + rests_(blister, 24, 0.12) - 0.05 * pit, 0.0, 1.0));
}
