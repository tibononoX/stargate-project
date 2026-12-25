//! uses: bound, shafts, smoothing, suns_told, made/blocks

// What is scattered in the eye round what is brighter than the screen can show (draw/src/glow.rs), its first picture, a quarter as wide: of each pixel's light, what the
// screen gives none of. (What a screen does show, the player's own eye scatters.) x less the eye's curve of it, 1 - e^-x, near enough: x * x / (2 + x).
@group(3) @binding(1) var u_smoothed: texture_2d<f32>;

// Not of the suns: their glare has all their light already, worked out from what they are (`sunInEye_`). None within a degree of one while it is up, whether or not its
// glare is laid (as high as the air's bending lifts it).
fn leftBy_(k: i32, d: vec3f, told: vec3f, wide: f32) -> f32 {
  let way = select(told, suns_.sun[k].seen.xyz, sunsTold_());
  let beside = smoothstep(0.010, 0.016, acos(clamp(dot(d, way), -1.0, 1.0)) - wide);
  // (One hidden leaves out nothing: before a sun risen from behind a planet, the bright air over it had a dark gap in its glow.)
  return select(beside, mix(1.0, beside, smoothstep(0.0, 0.02, suns_.sun[k].seen.w)), sunsTold_());
}
fn besideSuns_(uv: vec2f) -> f32 {
  if (shafts.glare.w < 0.5 && fr.u_sunway.y < -0.02) { return 1.0; }
  let d = normalize(fr.u_way * vec3f(uv * 2.0 - 1.0, 1.0));
  var left = leftBy_(0, d, fr.u_sunway, fr.u_seen.x);
  for (var i = 0; i < min(fr.u_sunCount, 2); i++) { left *= leftBy_(i + 1, d, fr.u_suns[i].xyz, fr.u_suns[i].w); }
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
