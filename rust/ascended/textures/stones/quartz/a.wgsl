//! uses: bound, made/blocks, textures/painting, textures/crystals
// Glassy: broken in shallow scoops that meet in sharp ridges, as flint is. Worn: smooth as an egg, small half moons where stones knocked on it.
fn painted(uv: vec2f) -> vec2f {
  let sugar: f32 = grain_(uv, 981);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 982), 4, 983, 3);
  if (fr.u_paint_variant == 1) {
    let many: f32 = 0.28 * smoothstep(-0.12, 0.18, swells_(uv, 4, 984, 2));
    let knock: f32 = max(arcs_(uv, 27, 985, many, 1.0), arcs_(uv, 46, 987, many, 1.0));
    return vec2f(0.5 + 0.12 * low + 0.04 * sugar - 0.09 * knock, 0.5 + 0.5 * low + 0.02 * sugar - 0.05 * knock);
  }
  let at: vec2f = bent_(uv, 0.01, 9, 989);
  let big: vec2f = scoops_(at, 5, 990, 0.42);
  let mid: vec2f = scoops_(at, 11, 992, 0.4);
  let some: f32 = smoothstep(-0.02, 0.16, swells_(uv, 4, 994, 2));
  return vec2f(0.5 + 0.08 * (big.y - 0.5) + 0.06 * some * (mid.y - 0.5) + 0.05 * low + 0.05 * sugar + 0.05 * clamp(big.x, -0.5, 1.0), 0.5 + big.x + some * mid.x + 0.03 * sugar);
}
