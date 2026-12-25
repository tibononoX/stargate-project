//! uses: bound, through, made/blocks, made/globe

// The outline of whoever has just come out of the water, left in it: a bright rim, paler within, closing in on itself till nothing is left (the owner,
// 2026-12-25: "the outline of the body stays in the water for a moment on the way out").
var<private> gl_FragCoord: vec4f;

fn fromLimb_(p: vec2f, limb: vec4f) -> f32 {
  let along = limb.zw - limb.xy;
  return distance(p, limb.xy + along * clamp(dot(p - limb.xy, along) / max(dot(along, along), 1e-6), 0.0, 1.0));
}
@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) p: vec2f) -> @location(0) vec4f {
  gl_FragCoord = at;
  var d = 9.0;
  for (var k = 0; k < 16; k++) {
    let one = fromLimb_(p, thr.limbs[k]) - thr.thick[k / 4][k % 4];
    // (One limb going softly into the next.)
    let h = max(0.05 - abs(d - one), 0.0) / 0.05;
    d = min(d, one) - 0.0125 * h * h;
  }
  let gone = thr.left.x;
  d += 0.20 * gone * gone * (1.6 - 0.6 * gone);
  let rim = exp(-(d * d) / 0.00045);
  let a = min((rim + 0.45 * smoothstep(0.01, -0.03, d) + 0.28 * exp(-max(d, 0.0) / 0.06)) * smoothstep(1.0, 0.55, gone), 1.0);
  if (a < 0.004) { discard; }
  let c = mix(vec3f(0.74, 0.93, 0.98), vec3f(0.98), rim);
  if (inLight()) { return vec4f(paintedOn(c) * a, a); }
  return vec4f(noised(c) * a, a);
}
