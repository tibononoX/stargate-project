//! uses: bound, made/blocks, textures/painting, textures/crystals
// Hackly: an even dark stone with no grain to be seen, broken in sharp chips of three sizes, a few pale needles in it. Worn: smooth and even, dented here and
// there, a crack or two.
fn painted(uv: vec2f) -> vec2f {
  let pale: f32 = needles_(uv, 64, 805, 0.1);
  let rough: f32 = swells_(uv, 40, 807, 3);
  if (fr.u_paint_variant == 1) {
    let low: f32 = swells_(bent_(uv, 0.02, 5, 809), 4, 811, 3);
    let dent: f32 = smoothstep(0.05, 0.5, swells_(uv, 22, 813, 2));
    let j: f32 = splits_(bent_(bent_(uv, 0.02, 5, 815), 0.004, 24, 816), 4, 817, 0.13, 2.4, 0.011);
    return vec2f(0.5 + 0.16 * low + 0.06 * rough + 0.03 * pale - 0.07 * dent - 0.24 * j, 0.5 + 0.7 * low + 0.08 * rough - 0.14 * dent - 0.35 * j);
  }
  let big: vec2f = facets_(bent_(bent_(uv, 0.008, 11, 819), 0.004, 34, 820), 5, 821, 0.42);
  let mid: vec2f = facets_(bent_(bent_(uv, 0.007, 20, 822), 0.003, 60, 823), 13, 824, 0.5);
  let small: vec2f = facets_(bent_(uv, 0.003, 60, 825), 30, 826, 0.42);
  let some: f32 = smoothstep(-0.12, 0.16, swell_(uv, 4, 828));
  let few: f32 = smoothstep(0.02, 0.2, swells_(uv, 6, 829, 2));
  return vec2f(0.5 + 0.09 * (big.y - 0.5) + 0.08 * some * (mid.y - 0.5) + 0.05 * few * (small.y - 0.5) + 0.05 * rough + 0.035 * pale,
    0.5 + big.x + some * mid.x + few * small.x + 0.08 * rough);
}
