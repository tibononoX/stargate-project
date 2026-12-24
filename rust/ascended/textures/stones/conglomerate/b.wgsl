//! uses: bound, made/blocks, textures/painting, textures/crystals
// Sharp bits, of every size, that lay where they broke and were bound there, pale stuff between them (a breccia). Worn: rubbed flat, bits and all.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let sand: f32 = grain_(uv, 1221) + 0.7 * swell_(uv, 160, 1222);
  let rough: f32 = swells_(uv, 32, 1223, 3);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 1224), 4, 1225, 3);
  let big: vec3f = bits_(uv, 6, 1226, 0.8, 0.0);
  let mid: vec3f = bits_(uv, 14, 1228, 0.8, 0.0);
  let small: vec3f = bits_(uv, 32, 1230, 0.7, 0.0);
  let break_: vec2f = facets_(bent_(uv, 0.006, 30, 1232), 6, 1233, 0.26);
  var tone: f32 = 0.6 + 0.06 * sand + 0.08 * rough;
  var high: f32 = 0.4 + 0.12 * rough + 0.05 * sand;
  tone = mix(tone, 0.44 + 0.26 * (small.y - 0.5), 0.9 * smoothstep(0.0, 0.3, small.x));
  high += 0.08 * smoothstep(0.0, 0.3, small.x);
  tone = mix(tone, 0.44 + 0.3 * (mid.y - 0.5), 0.95 * smoothstep(0.0, 0.2, mid.x));
  high = mix(high, 0.5, smoothstep(0.0, 0.2, mid.x));
  tone = mix(tone, 0.43 + 0.3 * (big.y - 0.5) + 0.04 * rough, smoothstep(0.0, 0.12, big.x));
  high = mix(high, 0.54, smoothstep(0.0, 0.12, big.x));
  return vec2f(tone + 0.05 * low + (1.0 - worn) * 0.04 * (break_.y - 0.5), (0.5 + (1.0 - 0.5 * worn) * (high - 0.5)) + 0.5 * low + (1.0 - worn) * break_.x);
}
