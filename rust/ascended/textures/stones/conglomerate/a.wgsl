//! uses: bound, made/blocks, textures/painting, textures/crystals
// Pebbles that touch, round, of every rock a river had, sand between: broken, it goes through most and leaves the sockets of a few. Worn: they stand out of the
// sand, which goes first.
fn painted(uv: vec2f) -> vec2f {
  let worn: f32 = f32(fr.u_paint_variant);
  let sand: f32 = grain_(uv, 1201) + 0.7 * swell_(uv, 160, 1202);
  let rough: f32 = swells_(uv, 32, 1203, 3);
  let low: f32 = swells_(bent_(uv, 0.02, 5, 1204), 4, 1205, 3);
  let big: vec3f = bits_(uv, 11, 1206, 0.92, 1.0);
  let mid: vec3f = bits_(uv, 22, 1208, 0.9, 1.0);
  let small: vec3f = bits_(uv, 41, 1210, 0.85, 1.0);
  var tone: f32 = 0.46 + 0.08 * sand + 0.08 * rough;
  var high: f32 = 0.32 + 0.1 * rough + 0.06 * sand;
  tone = mix(tone, 0.5 + 0.34 * (small.y - 0.5), 0.85 * small.x);
  high = mix(high, 0.36 + 0.1 * small.x, small.x);
  tone = mix(tone - 0.05 * mid.z, 0.5 + 0.48 * (mid.y - 0.5), 0.95 * smoothstep(0.0, 0.3, mid.x));
  high = mix(high, 0.34 + (0.1 + 0.2 * worn) * mid.x, smoothstep(0.0, 0.3, mid.x));
  // (One in six fell out as it broke.)
  let out: f32 = (1.0 - worn) * step(big.y, 0.17);
  let on: f32 = smoothstep(0.0, 0.22, big.x);
  tone = mix(tone - 0.07 * big.z, select(0.5 + 0.5 * (big.y - 0.5), 0.4, out > 0.5) + 0.04 * rough, on);
  high = mix(high, mix(0.34 + (0.14 + 0.5 * worn) * big.x, 0.3 - 0.6 * big.x, out), on);
  return vec2f(tone + 0.05 * low, high + 0.5 * low);
}
