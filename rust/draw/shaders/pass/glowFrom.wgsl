//! uses: bound, shafts, smoothing, made/blocks

// What is scattered in the eye round what is brighter than the screen can show (draw/src/glow.rs), its first picture, a quarter as wide: of each pixel's light, what the
// screen gives none of. (What a screen does show, the player's own eye scatters.) x less the eye's curve of it, 1 - e^-x, near enough: x * x / (2 + x).
@group(3) @binding(1) var u_smoothed: texture_2d<f32>;

// Not of the suns: their glare has all their light already, worked out from what they are (`sunInEye_`). None within a degree of one while it is up, whether or not its
// glare is laid (as high as the air's bending lifts it).
fn besideSuns_(uv: vec2f) -> f32 {
  if (shafts.glare.w < 0.5 && fr.u_sunway.y < -0.02) { return 1.0; }
  let d = normalize(fr.u_way * vec3f(uv * 2.0 - 1.0, 1.0));
  var left = smoothstep(0.010, 0.016, acos(clamp(dot(d, fr.u_sunway), -1.0, 1.0)) - fr.u_seen.x);
  for (var i = 0; i < min(fr.u_sunCount, 2); i++) { left *= smoothstep(0.010, 0.016, acos(clamp(dot(d, fr.u_suns[i].xyz), -1.0, 1.0)) - fr.u_suns[i].w); }
  return left;
}

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let size = vec2i(textureDimensions(u_smoothed));
  let first = 4 * vec2i(at.xy);
  if (any(first >= size)) { return vec4f(0.0, 0.0, 0.0, 1.0); }
  var sum = vec3f(0.0);
  for (var k = 0; k < 16; k++) {
    let p = min(first + vec2i(k & 3, k >> 2u), size - 1);
    var x = unevened(textureLoad(u_smoothed, p, 0).rgb);
    if (fr.u_seaWaves.w > 0.0) { x = throughWater(x, deep(p, size - 1), 2.0 * (vec2f(p) + 0.5) / vec2f(size) - 1.0); }
    sum += x * x / (2.0 + x);
  }
  return vec4f(sum / 16.0 * besideSuns_((vec2f(first) + 2.0) / vec2f(size)), 1.0);
}
