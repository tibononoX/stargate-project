//! uses: bound, made/blocks, textures/painting, textures/crystals
// Speckled: its grains are what one sees first, as wide as a fingernail, pale, grey and dark, on faces that hardly bend; here and there a chip gone. Worn: the
// grains stand out a little, pits where the soft ones went, in patches.
fn painted(uv: vec2f) -> vec2f {
  let grains: vec2f = crystals_(bent_(uv, 0.003, 60, 731), 112, 733);
  let fine: vec2f = crystals_(uv, 170, 735);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 737), 3, 739, 3);
  if (fr.u_paint_variant == 1) {
    let much: f32 = smoothstep(-0.1, 0.2, swell_(uv, 5, 741));
    let pit: f32 = much * smoothstep(0.14, 0.34, swells_(uv, 40, 743, 2));
    return vec2f(0.5 + 0.12 * low + 0.85 * grains.x + 0.25 * fine.x - 0.12 * pit, 0.5 + 0.6 * low + 0.6 * grains.y - 0.1 * pit);
  }
  let big: vec2f = facets_(bent_(uv, 0.005, 30, 747), 3, 749, 0.24);
  let chip: vec2f = facets_(bent_(uv, 0.004, 40, 751), 12, 753, 0.4);
  let gone: f32 = smoothstep(0.02, 0.2, swells_(uv, 5, 755, 3));
  return vec2f(0.5 + 0.07 * (big.y - 0.5) + 0.85 * grains.x + 0.25 * fine.x + gone * (0.03 + 0.08 * (chip.y - 0.5)),
    0.5 + big.x + 0.5 * grains.y + gone * chip.x);
}
