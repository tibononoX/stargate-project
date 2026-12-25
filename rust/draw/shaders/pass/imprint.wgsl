//! uses: bound, through, made/blocks, made/globe

// The outline of whoever has just come out of the water, left in it: a hollow in the shape of their body, its water a little deeper, a thin uneven glint round
// it; its limbs melt into one another as it closes, till nothing is left (the owner, 2026-12-25: "the outline of the body stays in the water for a moment
// on the way out").
var<private> gl_FragCoord: vec4f;

fn fromLimb_(p: vec2f, limb: vec4f) -> f32 {
  let along = limb.zw - limb.xy;
  return distance(p, limb.xy + along * clamp(dot(p - limb.xy, along) / max(dot(along, along), 1e-6), 0.0, 1.0));
}
@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) p: vec2f) -> @location(0) vec4f {
  gl_FragCoord = at;
  let gone = thr.left.x;
  // (It draws in towards the chest, its limbs going softly into one another the more so as it closes: it ends as one drop, never as thin bones.)
  let soft = mix(0.05, 0.42, smoothstep(0.0, 0.7, gone));
  let chest = mix(thr.limbs[0].xy, thr.limbs[0].zw, 0.55);
  let small = vec2f(1.0) - vec2f(0.85, 0.72) * smoothstep(0.0, 1.0, gone);
  let q = chest + (p - chest) / small;
  var d = 9.0;
  for (var k = 0; k < 16; k++) {
    let one = fromLimb_(q, thr.limbs[k]) - thr.thick[k / 4][k % 4];
    let h = max(soft - abs(d - one), 0.0) / soft;
    d = min(d, one) - 0.25 * soft * h * h;
  }
  d = (d + 0.30 * gone * gone) * small.x;
  let slope = vec2f(dpdx(d), dpdy(d));
  let out_ = slope / max(length(slope), 1e-6);
  // The glint, brighter where its rim faces up and to a side; the water deeper within; a last breath of light round it.
  let facing = 0.30 + 0.70 * smoothstep(-0.5, 0.9, dot(out_, vec2f(0.45, -0.89)));
  let wide = mix(0.013, 0.024, gone);
  let glint = exp(-(d * d) / (wide * wide)) * facing;
  let within = smoothstep(0.012, -0.05, d);
  let left_ = smoothstep(1.0, 0.5, gone);
  let deep = 0.42 * within * left_;
  let light = min((0.85 * glint + 0.12 * exp(-max(d, 0.0) / 0.05) * (1.0 - within)) * left_, 1.0);
  let a = light + deep * (1.0 - light);
  if (a < 0.004) { discard; }
  let c = mix(vec3f(0.07, 0.27, 0.58), vec3f(0.86, 0.96, 0.99), light / a);
  if (inLight()) { return vec4f(paintedOn(c) * a, a); }
  return vec4f(noised(c) * a, a);
}
