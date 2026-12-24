//! uses: bound, shafts, smoothing, made/blocks, made/globe

// The one pass that gives the scene's light to the screen (list.rs `When::NewLight`; docs/rust-plan/15-the-new-light, rust/docs/systems/the-light-shown.md): the sea it
// is seen through, the eye's curve and the screen's encoding, then the sun in the eye, and the noise that keeps soft skies from bands. (The night's
// blue-grey was laid by each program: `rodded`.)
@group(3) @binding(1) var u_smoothed: texture_2d<f32>;
var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  gl_FragCoord = at;
  let p = vec2i(at.xy);
  let size = vec2f(textureDimensions(u_smoothed));
  var x = unevened(textureLoad(u_smoothed, p, 0).rgb);
  if (fr.u_seaWaves.w > 0.0) { x = throughWater(x, deep(p, vec2i(size) - 1), 2.0 * at.xy / size - 1.0); }
  let c = encoded(curved(x));
  return vec4f(noised(c + sunInEye_(at.xy / size) * (1.0 - c)), 1.0);
}
