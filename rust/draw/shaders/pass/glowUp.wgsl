//! uses: bound, glowing

// A size of the glow's pictures laid over the one twice as wide (added, as much as the blend is told): read at its own place and at eight round it, a ring:
// a light's glow is then round to 2 in a hundred. (By rows and columns, three by three, it was 7 to 11 wider from corner to corner than across: "a weird squary bloom", the owner, 2026-12-30.)
@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let size = vec2f(textureDimensions(u_glowFrom));
  let mid = 0.5 * at.xy / size;
  var sum = 2.0 * textureSampleLevel(u_glowFrom, held, mid, 0.0).rgb;
  for (var k = 0; k < 8; k++) {
    let round_ = 0.7853982 * (f32(k) + 0.5);
    sum += textureSampleLevel(u_glowFrom, held, mid + 1.2 * vec2f(cos(round_), sin(round_)) / size, 0.0).rgb;
  }
  return vec4f(0.1 * sum, 1.0);
}
