//! uses: bound, made/blocks, textures/frozen, textures/painting
// Its colours by the scale, seen into.

// Clear, swept by the wind: what is on its top alone, its depth and its cracks being seen into it (textures/clear): bubbles in crowds just under it, fine
// scratches, a thin film of frost, thicker in few places. Its mean is bare ice; over it, whiter. Its second face, broad: frosted here, bare there.
fn painted(uv: vec2f) -> vec2f {
  let fine: f32 = swells_(uv, 50, 1607, 3);
  let grain: f32 = grain_(uv, 1609);
  if (fr.u_paint_variant == 1) {
    let broad: f32 = swells_(bent_(uv, 0.03, 5, 1656), 3, 1651, 5);
    return vec2f(0.46 + 0.05 * broad + 0.2 * smoothstep(0.2, 0.75, broad + 0.25 * fine) + 0.02 * grain, 0.5 + 0.1 * broad);
  }
  let mid: f32 = swells_(uv, 7, 1604, 3);
  let bubbles: f32 = max(0.8 * holes_(uv, 40, 1630, 0.45, 0.1, 0.3, 3).x, 0.5 * holes_(uv, 90, 1633, 0.6, 0.2, 0.5, 4).x);
  let scratch: f32 = standing_(bent_(uv, 0.008, 7, 1610), 9, 1624, 0.4, 2.2, 0.1).x;
  let at: vec2f = bent_(uv, 0.04, 5, 1640);
  let lies: f32 = swells_(at * vec2f(1.0, 2.0), 3, 1643, 3) + 0.4 * swells_(at * vec2f(2.0, 3.0), 7, 1646, 3);
  let frost: f32 = 0.1 * smoothstep(0.0, 0.5, lies) + 0.75 * smoothstep(0.34, 0.5, lies + 0.3 * fine + 0.12 * grain);
  var t: f32 = 0.42 + 0.03 * mid + 0.02 * fine + 0.01 * grain;
  t = mix(t, 0.72, 0.6 * bubbles);
  t = mix(t, 0.66, 0.55 * scratch);
  t = mix(t, 0.8 + 0.14 * fine + 0.06 * grain, frost);
  return vec2f(t, clamp(0.5 + 0.05 * mid + (0.01 + 0.1 * frost) * fine - 0.01 * scratch + 0.05 * frost, 0.0, 1.0));
}
