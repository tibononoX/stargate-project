//! uses: bound, made/blocks, textures/frozen, textures/painting
// Its colours by the scale, in plates.

// A frozen lake's: its plates, their walls and the water under them are seen into it (textures/plates); here, what is on its top alone: scratches, fine
// bubbles, a dusting of snow the wind left. Its second face, broad: more of it here than there.
fn painted(uv: vec2f) -> vec2f {
  let fine: f32 = swells_(uv, 50, 1807, 3);
  let grain: f32 = grain_(uv, 1809);
  if (fr.u_paint_variant == 1) {
    let broad: f32 = swells_(bent_(uv, 0.03, 5, 1856), 3, 1851, 5);
    return vec2f(0.45 + 0.04 * broad + 0.22 * smoothstep(0.25, 0.8, broad + 0.3 * fine) + 0.02 * grain, 0.5 + 0.08 * broad);
  }
  let bubbles: f32 = holes_(uv, 90, 1833, 0.5, 0.2, 0.45, 4).x;
  let scratch: f32 = standing_(bent_(uv, 0.006, 7, 1810), 7, 1824, 0.5, 2.2, 0.1).x;
  let at: vec2f = bent_(uv, 0.04, 5, 1840);
  let lies: f32 = swells_(at * vec2f(1.0, 2.0), 3, 1843, 3) + 0.4 * swells_(at * vec2f(2.0, 3.0), 7, 1846, 3);
  let snow: f32 = 0.08 * smoothstep(0.0, 0.5, lies) + 0.85 * smoothstep(0.5, 0.64, lies + 0.3 * fine + 0.12 * grain);
  var t: f32 = 0.42 + 0.02 * fine + 0.01 * grain;
  t = mix(t, 0.7, 0.4 * bubbles);
  t = mix(t, 0.66, 0.5 * scratch);
  t = mix(t, 0.8 + 0.12 * fine + 0.06 * grain, snow);
  return vec2f(t, clamp(0.5 + (0.01 + 0.08 * snow) * fine - 0.01 * scratch + 0.05 * snow, 0.0, 1.0));
}
