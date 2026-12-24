//! uses: bound, glowing

// A size of the glow's pictures laid over the one twice as wide (added, as much as the blend is told): spread to its neighbours, a point far off taken less.
@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) window: vec2f) -> @location(0) vec4f {
  let size = vec2f(textureDimensions(u_glowFrom));
  var sum = vec3f(0.0);
  for (var k = 0; k < 9; k++) {
    let by = vec2f(vec2i(k % 3, k / 3) - 1);
    sum += textureSampleLevel(u_glowFrom, held, 0.5 * window + 0.5 + by / size, 0.0).rgb * (0.5 - 0.25 * abs(by.x)) * (0.5 - 0.25 * abs(by.y));
  }
  return vec4f(sum, 1.0);
}
