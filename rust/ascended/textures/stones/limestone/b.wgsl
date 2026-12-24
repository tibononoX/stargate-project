//! uses: bound, made/blocks, textures/painting, textures/crystals
// Eaten by rain: round hollows of every size run into one another, crests left between them. Worn: the same, softer.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let rough: f32 = swells_(uv, 34, 951, 3);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 952), 4, 953, 3);
  let at: vec2f = bent_(bent_(uv, 0.03, 6, 954), 0.009, 19, 955);
  let some: f32 = smoothstep(-0.16, 0.1, swells_(uv, 3, 956, 2));
  let pan: f32 = scoops_(at, 7, 957, 0.3).x;
  let pit: f32 = scoops_(bent_(at, 0.006, 34, 958), 17, 959, 0.34).x;
  let hole: f32 = smoothstep(0.1, 0.32, swells_(uv, 30, 960, 2)) * some;
  // (Its hollows are dark, the crests between them pale.)
  let deep: f32 = 1.0 - 0.45 * worn;
  return vec2f(0.5 + 0.08 * low + 0.05 * rough + deep * (0.1 * clamp(pan, -1.0, 1.0) + 0.14 * some * clamp(pit, -0.6, 0.6)) - 0.05 * hole,
    0.5 + 0.5 * low + 0.07 * rough + deep * (pan + some * pit) - 0.12 * hole);
}
