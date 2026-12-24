//! uses: bound, made/blocks, textures/painting, textures/crystals
// Facets: broken in flat pieces that lean every way, large ones first and small ones in companies on them, their edges crisp; its grains quiet. Worn: the same
// stone gone smooth, a few long cracks left, shallow swells.
fn painted(uv: vec2f) -> vec2f {
  let grains: vec2f = crystals_(uv, 150, 715);
  let rough: f32 = swells_(uv, 36, 717, 3);
  if (fr.u_paint_variant == 1) {
    let low: f32 = swells_(bent_(uv, 0.02, 5, 721), 3, 723, 2);
    let j: f32 = splits_(bent_(bent_(uv, 0.02, 5, 724), 0.004, 24, 725), 4, 727, 0.13, 2.4, 0.012);
    return vec2f(0.5 + 0.16 * low + 0.05 * rough + 0.55 * grains.x - 0.26 * j, 0.5 + 0.7 * low + 0.07 * rough + 0.35 * grains.y - 0.35 * j);
  }
  let big: vec2f = facets_(bent_(bent_(uv, 0.008, 11, 701), 0.004, 34, 703), 4, 705, 0.38);
  let mid: vec2f = facets_(bent_(uv, 0.004, 30, 706), 10, 707, 0.42);
  let some: f32 = smoothstep(-0.08, 0.2, swell_(uv, 4, 709));
  let j: f32 = splits_(bent_(uv, 0.006, 16, 711), 4, 713, 0.1, 2.0, 0.011);
  return vec2f(0.5 + 0.1 * (big.y - 0.5) + 0.09 * some * (mid.y - 0.5) + 0.07 * rough + 0.5 * grains.x - 0.24 * j,
    0.5 + big.x + some * mid.x + 0.12 * rough + 0.4 * grains.y - 0.4 * j);
}
