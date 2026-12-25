//! uses: bound, made/blocks, ground/painting
// Smooth bark (a beech's, most stems' young): low swells, a skin of fine cracks, warts in short rows round the stem. High: 1 its skin, less where it is dented.
fn painted(uv: vec2f) -> vec2f {
  let low: f32 = swells_(uv, 4, 1901, 3);
  let fine: f32 = swells_(vec2f(uv.x, 2.0 * uv.y), 38, 1905, 3);
  let skin: Plate_ = plates_(bent_(uv, 0.012, 24, 1909), 22, 1911);
  let crack: f32 = (1.0 - smoothstep(0.0, 0.12, skin.edge)) * smoothstep(-0.1, 0.25, swells_(uv, 6, 1913, 2));
  let wart: f32 = smoothstep(0.3, 0.46, swell_(vec2f(uv.x, 4.0 * uv.y), 13, 1915));
  return vec2f(0.5 + 0.3 * low + 0.2 * fine + 0.12 * wart - 0.12 * crack, clamp(0.8 + 0.3 * low + 0.12 * fine - 0.3 * crack + 0.1 * wart, 0.0, 1.0));
}
