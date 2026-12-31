//! uses: bound, shafts, squeeze, suns, smoothing, made/blocks, made/globe

// The one pass that gives the scene's light to the screen (docs/rust-plan/15-the-new-light, rust/docs/systems/the-light-shown.md): the sea it
// is seen through, the sun in the eye, the eye's curve and the screen's encoding, then the noise that keeps soft skies from bands. (The night's
// blue-grey was laid by each program: `rodded`.)
@group(3) @binding(1) var u_smoothed: texture_2d<f32>;
// What is scattered in the eye round what is brighter than the screen can show (draw/src/glow.rs), a quarter as wide.
@group(3) @binding(125) var u_glow: texture_2d<f32>;
var<private> gl_FragCoord: vec4f;

// It there, its points run into one another by a curve: read straight between them, a star far brighter than white stood in a small square of light. Read round a ring, as
// each of its pictures is laid on the next (glowUp.wgsl): by two rows and two columns a small lamp's was still a little square.
fn glowAt_(uv: vec2f) -> vec3f {
  let point = 1.0 / vec2f(textureDimensions(u_glow));
  var sum = 2.0 * textureSampleLevel(u_glow, held, uv, 0.0).rgb;
  for (var k = 0; k < 8; k++) {
    let way = 0.7853982 * (f32(k) + 0.5);
    sum += textureSampleLevel(u_glow, held, uv + 1.2 * point * vec2f(cos(way), sin(way)), 0.0).rgb;
  }
  return 0.1 * sum;
}

@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) @interpolate(flat) clear: vec3f) -> @location(0) vec4f {
  gl_FragCoord = at;
  let p = vec2i(at.xy);
  let size = vec2f(textureDimensions(u_smoothed));
  let seen = textureLoad(u_smoothed, p, 0);
  var x = unevened(seen.rgb);
  if (fr.u_seaWaves.w > 0.0) { x = throughWater(x, deep(p, vec2i(size) - 1), 2.0 * at.xy / size - 1.0); }
  x *= squeeze_(x, at.xy / size);
  // (What is scattered in the eye lies over all it sees: each colour of it lifts its own, as the eye's curve has it, and lowers none. Summed with the rest before that
  // curve, which keeps a bright light's hue, a red sun's glare took the green out of the sky before it went white: a pink ring round a pale disc.)
  // (White is what its suns light, for an eye that has lived there an hour: part of the way, suns.wgsl.)
  x = whitened_(x);
  var over = sunInEye_(at.xy / size, clear, seen.a);
  if (shafts.glows > 0.0) { over += whitened_(shafts.glows * glowAt_(0.25 * at.xy / vec2f(textureDimensions(u_glow)))); }
  return vec4f(noised(encoded(1.0 - (1.0 - curved(x)) * exp(-over))), 1.0);
}
