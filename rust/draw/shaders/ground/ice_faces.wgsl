//! uses: bound, ground/frozen, ground/painting, made/blocks

// Ice as it is painted (rust-plan/20, part 15; the owner, 2026-12-24, on their pictures: "Yes, it's good"), once for a world: three grounds of its own, each of two
// faces, one 1.7 m wide and a broad one. Their colours are by the scale of ice_tones.wgsl, not by their tone alone.
// Weathered: a pale crust the sun has eaten in small cups, dust in some of them; small dark holes where dust has melted in; smooth bluer ice where water ran;
// old cracks healed as straight bands, flush. Its second face, broad: crusted country and swept, dustier here than there.
fn weathered_(uv: vec2f) -> vec2f {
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
// Clear, swept by the wind: what is on its top alone, its depth and its cracks being seen into it (ground/clear): bubbles in crowds just under it, fine
// scratches, a thin film of frost, thicker in few places. Its mean is bare ice; over it, whiter. Its second face, broad: frosted here, bare there.
fn clearTop_(uv: vec2f) -> vec2f {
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
// Dusty and windswept, a cold dry land's: white packed hard in long low drifts, scoured between them down to grey ice where the grit lies; dark grains here
// and there, small broken bits of ice. Its second face, broad: drifts and scoured country.
fn dusted_(uv: vec2f) -> vec2f {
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
// The ice `kind` paints: 11 weathered, 12 clear, 13 dusty.
fn iceFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 12: { return clearTop_(uv); }
    case 13: { return dusted_(uv); }
    default: { return weathered_(uv); }
  }
}
