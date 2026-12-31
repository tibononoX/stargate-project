//! uses: bound, glowing

// A size of the glow's pictures made of the one twice as wide: the sixteen points round each of its own, the nearer ones three times as much.
@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let size = vec2f(textureDimensions(u_glowFrom));
  // (Two of its points for each of these, from the first corner on, whatever is left over at the last: as `glowUp` lays them back, or each step put the glow a little
  // farther off its light.)
  let mid = 2.0 * at.xy / size;
  // (Each read a quarter of a point in from between two: all sixteen alike, a small light far brighter than white had a square glow; the owner, 2026-12-30.)
  var sum = vec4f(0.0);
  for (var k = 0; k < 4; k++) {
    sum += textureSampleLevel(u_glowFrom, held, mid + (vec2f(vec2i(k & 1, k >> 1u)) * 1.5 - 0.75) / size, 0.0);
  }
  return 0.25 * sum;
}
