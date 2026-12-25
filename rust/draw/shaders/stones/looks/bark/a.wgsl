//! uses: bound, made/blocks, ground/painting
// Bark in long ridges (an oak's, an ash's): two runs of furrows that lean against each other, open here and shut there, so that the ridges between them part, meet and
// end; their tops in fibres, broken across. Across is round the stem, up along it, drawn out on it (bark.wgsl). High: 1 a ridge's top, 0 a furrow's bottom.
fn furrows_(uv: vec2f, lean: f32, salt: i32) -> f32 {
  let x: f32 = uv.x * 7.0 + lean * uv.y + 0.9 * swells_(uv, 3, salt, 3) + 0.12 * swell_(uv, 34, salt + 5);
  let off: f32 = 0.5 - abs(fract(x) - 0.5);
  let open: f32 = smoothstep(-0.16, 0.12, swells_(uv, 5, salt + 7, 2));
  let wide: f32 = 0.2 + 0.12 * swell_(uv, 9, salt + 9);
  return open * (1.0 - smoothstep(0.02, wide, off));
}
fn painted(uv: vec2f) -> vec2f {
  let deep: f32 = max(furrows_(uv, 2.0, 1801), furrows_(uv, -2.0, 1821));
  let fibres: f32 = swells_(bent_(uv, 0.006, 20, 1841), 42, 1843, 3);
  let bit: Plate_ = plates_(bent_(uv, 0.02, 12, 1845), 13, 1847);
  let across: f32 = 1.0 - smoothstep(0.0, 0.1, bit.edge);
  let top: f32 = 0.86 - 0.16 * across + 0.2 * fibres;
  return vec2f(0.5 + 0.2 * (bit.id - 0.5) + 0.34 * fibres - 0.06 * across, clamp((1.0 - deep) * top, 0.0, 1.0));
}
