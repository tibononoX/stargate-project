//! uses: bound, made/blocks, textures/frozen, textures/painting
// Its colours by the scale.

// Weathered: a pale crust the sun has eaten in small cups, dust in some of them; small dark holes where dust has melted in; smooth bluer ice where water ran;
// old cracks healed as straight bands, flush. Its second face, broad: crusted country and swept, dustier here than there.
fn painted(uv: vec2f) -> vec2f {
  let grain: f32 = grain_(uv, 1513);
  if (fr.u_paint_variant == 1) {
    let broad: f32 = swells_(uv, 3, 1541, 5);
    let dusty: f32 = smoothstep(0.05, 0.45, swells_(bent_(uv, 0.02, 7, 1546), 4, 1548, 4));
    return vec2f(0.56 + 0.13 * broad - 0.09 * dusty + 0.03 * grain, 0.5 + 0.42 * broad);
  }
  let low: f32 = swells_(uv, 3, 1501, 3);
  let mid: f32 = swells_(uv, 8, 1504, 3);
  let fine: f32 = swells_(uv, 90, 1512, 2);
  let ran: f32 = smoothstep(0.1, 0.36, low + 0.45 * mid);
  let rough: f32 = 1.0 - 0.85 * ran;
  let crust: f32 = 0.75 * cups_(bent_(uv, 0.006, 26, 1507), 25, 1509) + 0.45 * cups_(bent_(uv, 0.003, 60, 1536), 58, 1537);
  let band: f32 = healed_(bent_(uv, 0.003, 9, 1515), 4, 1517, 0.34, 2.2, 0.05);
  let large: vec2f = holes_(bent_(bent_(uv, 0.008, 26, 1518), 0.004, 60, 1520), 20, 1521, 0.34, 0.16, 0.6, 3);
  let small: vec2f = holes_(bent_(uv, 0.004, 50, 1523), 52, 1525, 0.4, 0.2, 0.6, 4);
  let hole: f32 = max(large.x, 0.5 * small.x);
  let rim: f32 = max(large.y, 0.6 * small.y) * (1.0 - hole);
  let dust: f32 = smoothstep(0.05, 0.5, swells_(uv, 5, 1530, 3)) * rough * (0.5 + 2.2 * max(0.0, -crust));
  var t: f32 = 0.56 + 0.045 * mid + 0.03 * low + rough * (0.42 * crust + 0.08 * fine + 0.06 * grain) - 0.055 * ran - 0.09 * dust;
  t = mix(t, 0.41 + 0.04 * fine, 0.6 * band) - 0.06 * rim;
  t = mix(t, 0.16 + 0.06 * fine, 0.9 * hole);
  return vec2f(t, clamp(0.42 + 0.24 * low + 0.14 * mid + rough * (0.95 * crust + 0.12 * fine) - 0.05 * ran - 0.02 * band - 0.14 * hole - 0.03 * rim, 0.0, 1.0));
}
