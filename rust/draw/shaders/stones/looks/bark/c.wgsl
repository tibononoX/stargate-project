//! uses: bound, made/blocks, ground/painting, stones/crystals
// Bark that comes off in sheets (a birch's paper, a plane's flakes): High is where it has peeled, the more over 0.5 the sooner (bark.wgsl cuts it where its species'
// share says), with torn edges; its tone, thin lines round the stem and a stain.
fn painted(uv: vec2f) -> vec2f {
  let at: vec2f = bent_(uv, 0.02, 14, 1881);
  let patch_: f32 = swells_(at, 4, 1883, 3);
  let torn: vec2f = facets_(at, 13, 1887, 0.12);
  let lines: f32 = swells_(vec2f(uv.x, 9.0 * uv.y), 7, 1889, 2);
  let stain: f32 = swells_(uv, 5, 1891, 3);
  return vec2f(0.5 + 0.07 * lines + 0.1 * swells_(uv, 30, 1893, 2) + 0.2 * stain, clamp(0.5 + 0.42 * patch_ + 0.07 * torn.x, 0.0, 1.0));
}
