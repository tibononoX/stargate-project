//! uses: bound, made/blocks, textures/frozen, textures/painting
// Its colours by the scale, dusty.

// Dusty and windswept, a cold dry land's: white packed hard in long low drifts, scoured between them down to grey ice where the grit lies; dark grains here
// and there, small broken bits of ice. Its second face, broad: drifts and scoured country.
fn painted(uv: vec2f) -> vec2f {
  let grain: f32 = grain_(uv, 1704);
  let fine: f32 = swells_(uv, 60, 1706, 3);
  if (fr.u_paint_variant == 1) {
    let at: vec2f = bent_(uv, 0.05, 4, 1751);
    let broad: f32 = swells_(at * vec2f(1.0, 2.0), 2, 1753, 5);
    let scoured: f32 = smoothstep(0.05, 0.5, -broad + 0.2 * fine);
    return vec2f(0.7 + 0.06 * broad - 0.2 * scoured + 0.03 * grain, 0.5 + 0.35 * broad);
  }
  let low: f32 = swells_(uv, 2, 1701, 3);
  let at: vec2f = bent_(uv, 0.05, 4, 1709);
  let lies: f32 = 0.9 * swells_(at * vec2f(1.0, 2.0), 3, 1711, 3) + 0.45 * swells_(at * vec2f(2.0, 5.0), 6, 1715, 3) + 0.5 * low;
  let bare: f32 = 1.0 - smoothstep(-0.55, -0.02, lies + 0.12 * fine);
  let grit: f32 = bare * smoothstep(-0.05, 0.45, 0.5 * fine + 0.6 * swells_(uv, 16, 1720, 3) + 0.3 * bare);
  let dots: f32 = holes_(uv, 70, 1725, 0.5, 0.15, 0.6, 4).x;
  // (Bits of ice, broken, few.)
  let bits: Things_ = Things_(0.2, 0.2, 0.85, 2.6, 1.7, 5, 0.15, 0.6, 0.2, 0.3, 3.0, 0.12, vec3f(0.3, -0.05, 0.3), 3, 0.8);
  let l: Laid_ = things_(uv, 26, 1728, bits);
  let there: f32 = smoothstep(0.0, 0.05, l.h);
  var t: f32 = 0.72 + 0.05 * smoothstep(-0.2, 0.5, lies) + 0.03 * low + 0.03 * grain + 0.02 * fine;
  t = mix(t, 0.64 + 0.1 * fine + 0.04 * grain, 0.6 * bare);
  t = mix(t, 0.4 + 0.14 * grain, 0.65 * grit);
  t = mix(t, 0.3, 0.75 * dots * (0.35 + 0.65 * bare));
  t = mix(t * (1.0 - 0.18 * l.foot), 0.84 + 0.08 * rounded_(l), there);
  let ground: f32 = 0.38 + 0.3 * smoothstep(-0.55, 0.6, lies) + 0.05 * low + 0.05 * fine * (0.4 + bare) + 0.03 * grain;
  return vec2f(t, clamp(ground + rests_(l, 26, 0.35), 0.0, 1.0));
}
