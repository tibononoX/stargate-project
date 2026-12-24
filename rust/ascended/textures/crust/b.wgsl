//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Salt or lime: a pan of wide plates whose edges grew into raised ragged rims, pale and rough, the plates blistered and pitted; its second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 1071, 0.6, 0.6, 0.3);
  }
  let low: f32 = swells_(uv, 3, 1081, 3);
  let p: Plate_ = plates_(bent_(bent_(uv, 0.02, 6, 1083), 0.007, 24, 1085), 5, 1087);
  let rough: f32 = swells_(uv, 34, 1089, 5);
  // (The rim: high along the joint, crumbling outwards, split along its top.)
  let rim: f32 = exp(-p.edge * (13.0 + 9.0 * rough)) * smoothstep(-0.35, 0.1, swell_(uv, 7, 1091));
  let split: f32 = (1.0 - smoothstep(0.004, 0.022, p.edge)) * rim;
  let blister: Laid_ = things_(uv, 24, 1093, Things_(0.6, 0.3, 1.1, 1.8, 1.3, 9, 0.95, 0.5, 0.0, 0.0, 2.0, 0.1, vec3f(0.05, -0.1, 0.35), 4, 0.0));
  let pit: f32 = pits_(uv, 60, 1097, 0.1);
  let grain: f32 = grain_(uv, 1099);
  return vec2f(0.46 + 0.06 * low + 0.1 * rough + 0.22 * rim - 0.2 * split + 0.05 * smoothstep(0.0, 0.2, blister.h) - 0.1 * pit + 0.05 * grain,
    clamp(0.26 + 0.12 * low + 0.07 * rough + 0.5 * rim - 0.18 * split + rests_(blister, 24, 0.12) - 0.05 * pit, 0.0, 1.0));
}
