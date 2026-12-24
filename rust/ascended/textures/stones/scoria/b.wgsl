//! uses: bound, made/blocks, textures/painting, textures/crystals
// Tuff: ash gone hard, soft and even, bits of other rock in it, pale and dark, from a grain to a thumb's width; some fell out. Worn: the bits stand out a little.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let ash: f32 = grain_(uv, 1121) + 0.6 * swell_(uv, 150, 1122);
  let rough: f32 = swells_(uv, 30, 1123, 4);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 1124), 4, 1125, 3);
  let many: f32 = 0.5 + 0.4 * smoothstep(-0.2, 0.2, swells_(uv, 4, 1126, 2));
  let big: vec3f = bits_(uv, 19, 1127, 0.7 * many, 0.35);
  let small: vec3f = bits_(uv, 44, 1129, many, 0.4);
  let break_: vec2f = facets_(bent_(bent_(uv, 0.01, 14, 1131), 0.004, 40, 1132), 5, 1133, 0.26);
  // (Its own tone each: the pale ones pumice, the dark ones lava. One in four fell out.)
  var tone: f32 = 0.5 + 0.1 * low + 0.07 * rough + 0.06 * ash + (1.0 - worn) * 0.05 * (break_.y - 0.5);
  var high: f32 = 0.5 + 0.6 * low + (0.16 - 0.06 * worn) * rough + 0.04 * ash + (1.0 - worn) * break_.x;
  tone = mix(tone, 0.5 + 0.6 * (small.y - 0.55), 0.9 * smoothstep(0.0, 0.35, small.x));
  high += (0.05 + 0.08 * worn) * small.x;
  let out: f32 = step(big.y, 0.25);
  tone = mix(tone, select(0.5 + 0.5 * (big.y - 0.64), 0.34, out > 0.5), 0.95 * smoothstep(0.0, 0.25, big.x));
  high += big.x * mix(0.08 + 0.2 * worn, -0.4 + 0.15 * worn, out);
  return vec2f(tone - 0.05 * big.z, high);
}
