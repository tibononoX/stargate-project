//! uses: bound, made/blocks, textures/painting, textures/crystals
// Shelly: pale and even, chipped in small curved breaks, bits of shells and stems in companies, a white vein or two. Worn: the shells left proud.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let rough: f32 = swells_(uv, 34, 931, 3);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 932), 4, 933, 3);
  let many: f32 = 0.34 * smoothstep(-0.06, 0.2, swells_(uv, 5, 934, 2));
  let shell: f32 = max(arcs_(uv, 25, 935, many, 0.0), 0.8 * arcs_(uv, 52, 937, 1.3 * many, 0.0));
  let vein: f32 = splits_(bent_(uv, 0.006, 16, 939), 3, 940, 0.1, 2.2, 0.012);
  let big: vec2f = scoops_(bent_(uv, 0.006, 24, 942), 6, 943, 0.34);
  let some: f32 = smoothstep(-0.1, 0.14, swell_(uv, 4, 945));
  let broke: vec2f = (1.0 - worn) * some * vec2f(0.05 * (big.y - 0.5), big.x);
  return vec2f(0.5 + broke.x + 0.1 * low + 0.06 * rough + 0.1 * shell + 0.13 * vein, 0.5 + broke.y + 0.6 * low + 0.07 * rough + (0.1 + 0.12 * worn) * shell + 0.1 * vein);
}
