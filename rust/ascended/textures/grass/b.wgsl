//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Cropped and mossy: soft cushions a hand wide grown into one another, a nap of fine short blades over them, darker in the folds between; its second face,
// broad: drier and greener in patches.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 831, 0.7, 0.8, 0.4);
  }
  let low: f32 = swells_(uv, 3, 841, 3);
  let at: vec2f = bent_(bent_(uv, 0.012, 9, 843), 0.004, 34, 845);
  let a: Laid_ = things_(at, 10, 847, Things_(1.0, 0.8, 1.6, 1.4, 1.4, 9, 0.95, 0.42, 0.1, 0.1, 2.0, 0.12, vec3f(1.0, 0.0, 1.0), 4, 0.0));
  let b: Laid_ = things_(at, 22, 849, Things_(1.0, 0.8, 1.5, 1.4, 1.4, 8, 0.95, 0.5, 0.1, 0.1, 2.0, 0.1, vec3f(1.0, 0.0, 1.0), 4, 0.0));
  let on: f32 = max(0.14 + rests_(a, 10, 0.5), rests_(b, 22, 0.42));
  let id: f32 = select(b.id, a.id, 0.14 + rests_(a, 10, 0.5) >= on);
  let nap: Strand_ = strands_(uv, 44, 851, Strands_(1.0, 1.7, 0.2, 0.3, 0.8, 1.0));
  let fold: f32 = 1.0 - smoothstep(0.12, 0.38, on);
  let fine: f32 = swells_(uv, 70, 853, 3);
  return vec2f(0.44 + 0.08 * low + 0.1 * (id - 0.5) - 0.16 * fold + 0.14 * (nap.h - 0.45) + 0.09 * (nap.id - 0.5) + 0.06 * fine,
    clamp(0.1 + 0.16 * low + on + 0.16 * nap.h + 0.05 * fine, 0.0, 1.0));
}
