//! uses: bound, made/blocks, textures/frozen, textures/painting
// Its colours by the scale.

// Clear, swept by the wind: deep and blue, cracks standing in it, bubbles in crowds, a film of frost here and there. Its second face, broad: clear ice and
// frosted, a few long cracks.
fn painted(uv: vec2f) -> vec2f {
  let fine: f32 = swells_(uv, 50, 1607, 3);
  let grain: f32 = grain_(uv, 1609);
  if (fr.u_paint_variant == 1) {
    let broad: f32 = swells_(uv, 3, 1651, 5);
    let cracks: vec2f = standing_(bent_(uv, 0.008, 7, 1656), 4, 1658, 0.45, 1.8, 0.5);
    return vec2f(0.44 + 0.16 * broad + 0.12 * cracks.y + 0.2 * cracks.x + 0.02 * grain, 0.5 + 0.2 * broad);
  }
  let low: f32 = swells_(uv, 2, 1601, 3);
  let mid: f32 = swells_(uv, 7, 1604, 3);
  let at: vec2f = bent_(uv, 0.008, 7, 1610);
  let long_: vec2f = standing_(at, 3, 1612, 0.5, 1.7, 0.6);
  let less: vec2f = standing_(at, 5, 1618, 0.5, 1.8, 0.6);
  let line: f32 = max(max(long_.x, 0.7 * less.x), 0.4 * standing_(at, 11, 1624, 0.5, 1.7, 0.3).x);
  let face: f32 = 1.0 - (1.0 - 0.9 * long_.y) * (1.0 - 0.6 * less.y);
  let bubbles: f32 = max(0.8 * holes_(uv, 40, 1630, 0.45, 0.1, 0.3, 3).x, 0.5 * holes_(uv, 90, 1633, 0.6, 0.2, 0.5, 4).x);
  // (Frost, drawn out by the wind: a film, thicker in few places.)
  let lies: f32 = swells_(uv * vec2f(1.0, 3.0), 3, 1640, 3) + 0.4 * swells_(uv * vec2f(2.0, 5.0), 7, 1643, 3);
  let frost: f32 = 0.22 * smoothstep(-0.1, 0.5, lies) + 0.4 * smoothstep(0.3, 0.75, lies + 0.2 * fine);
  var t: f32 = 0.4 + 0.1 * low + 0.05 * mid + 0.01 * grain + 0.17 * face;
  t = mix(t, 0.85, 0.8 * line * clamp(0.6 + 0.8 * abs(fine), 0.0, 1.0));
  t = mix(t, 0.7, 0.6 * bubbles);
  t = mix(t, 0.66 + 0.16 * fine + 0.06 * grain, frost);
  return vec2f(t, clamp(0.5 + 0.1 * low + 0.04 * mid + (0.01 + 0.1 * frost) * fine - 0.015 * line + 0.05 * frost, 0.0, 1.0));
}
