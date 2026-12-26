//! uses: bound, glowing

// A size of the glow's pictures made of the one twice as wide: the mean of the sixteen points round each of its own.
@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let size = vec2f(textureDimensions(u_glowFrom));
  // (Two of its points for each of these, from the first corner on, whatever is left over at the last: as `glowUp` lays them back, or each step put the glow a little
  // farther off its light.)
  let mid = 2.0 * at.xy / size;
  var sum = vec3f(0.0);
  for (var k = 0; k < 4; k++) {
    sum += textureSampleLevel(u_glowFrom, held, mid + (vec2f(vec2i(k & 1, k >> 1u)) * 2.0 - 1.0) / size, 0.0).rgb;
  }
  return vec4f(0.25 * sum, 1.0);
}
