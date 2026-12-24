//! uses: bound, made/blocks, textures/painting, textures/crystals
// Eaten by rain: round hollows of every size run into one another, crests left between them. Worn: the same, softer.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let rough: f32 = swells_(uv, 34, 951, 3);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 952), 4, 953, 3);
  let at: vec2f = bent_(uv, 0.01, 12, 954);
  let some: f32 = smoothstep(-0.16, 0.1, swells_(uv, 3, 955, 2));
  let pan: vec2f = scoops_(at, 9, 956, 0.62);
  let pit: vec2f = scoops_(at, 21, 958, 0.6);
  let hole: f32 = bubbles_(uv, 44, 960, 0.3 * some);
  // (A scoop's rim stands, its floor is dark.)
  let floor_: f32 = some * (1.0 - smoothstep(-0.6, 0.4, pan.x)) + 0.5 * (1.0 - smoothstep(-0.3, 0.2, pit.x));
  return vec2f(0.56 + 0.08 * low + 0.05 * rough - 0.09 * floor_ - 0.12 * hole, 0.5 + 0.5 * low + 0.1 * rough + (1.0 - 0.5 * worn) * (some * pan.x + 0.7 * pit.x) - 0.35 * hole);
}
