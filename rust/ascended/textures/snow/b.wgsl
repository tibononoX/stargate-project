//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Old snow the sun has eaten: shallow cups a foot wide side by side, thin crests between them, coarse grains; its second face, broad: soft hollows.
fn painted(uv: vec2f) -> vec2f {
  let grain: f32 = grain_(uv, 1251);
  let fine: f32 = swells_(uv, 44, 1253, 3);
  if (fr.u_paint_variant == 1) {
    let broad: f32 = swells_(uv, 4, 1255, 4);
    return vec2f(0.5 + 0.05 * broad + 0.03 * fine, 0.48 + 0.44 * broad + 0.05 * fine);
  }
  let low: f32 = swells_(uv, 3, 1257, 3);
  let at: vec2f = bent_(uv, 0.014, 8, 1259);
  let n: i32 = 6;
  let p: vec2f = at * f32(n);
  let cell: vec2i = vec2i(floor(p));
  // (How far the middles of the cups near are, the nearest most: a bowl round each, a crest where two are as near.)
  var sum: f32 = 0.0;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(cell + vec2i(k % 5 - 2, k / 5 - 2), n, 1261);
    let d: vec2f = c.xy - p;
    sum += exp(-9.0 * dot(d, d) * (0.75 + 0.5 * c.z));
  }
  let bowl: f32 = clamp(-log(max(sum, 1e-6)) / 9.0, 0.0, 0.7);
  let alive: f32 = smoothstep(-0.4, 0.15, swell_(uv, 3, 1263));
  let up: f32 = mix(0.16, bowl, alive);
  return vec2f(0.47 + 0.05 * low + 0.12 * (up - 0.16) + 0.05 * grain + 0.03 * fine, clamp(0.26 + 0.2 * low + 1.05 * up + 0.05 * fine + 0.02 * grain, 0.0, 1.0));
}
