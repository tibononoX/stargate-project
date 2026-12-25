//! uses: bound, through, made/blocks, made/globe

// The outline of whoever has just come out of the water, left in it: a hollow in the shape of their body, its water a little deeper, a thin uneven glint round
// it; its limbs melt into one another as it closes, till nothing is left (the owner, 2026-12-25: "the outline of the body stays in the water for a moment
// on the way out").
// And the water rippling round whatever is in it, for as long as it is (the owner, the same day: "a constant ripple effect ... shaping like what is getting
// inside"): soft rings that go out from its own cut in the water, limb by limb, rounder and fainter as they go; seen from both sides of the water.
var<private> gl_FragCoord: vec4f;

fn fromLimb_(p: vec2f, limb: vec4f) -> f32 {
  let along = limb.zw - limb.xy;
  return distance(p, limb.xy + along * clamp(dot(p - limb.xy, along) / max(dot(along, along), 1e-6), 0.0, 1.0));
}
// How bright (x) and how deep (y) the stirred water is there.
fn ripplesAt_(p: vec2f) -> vec2f {
  let much = thr.stir.x;
  if (much <= 0.0) { return vec2f(0.0); }
  // How far from the nearest of its limbs, all of them going softly into one another; and the way from them.
  let soft = 0.075;
  var sum = 0.0;
  var way = vec2f(0.0);
  for (var k = 0; k < 16; k++) {
    let strong = thr.strong[k / 4][k % 4];
    if (strong < 0.004) { continue; }
    let limb = thr.across[k];
    let along = limb.zw - limb.xy;
    let off = p - limb.xy - along * clamp(dot(p - limb.xy, along) / max(dot(along, along), 1e-6), 0.0, 1.0);
    let far = max(length(off), 1e-4);
    let one = strong * exp(-(far - thr.wide[k / 4][k % 4]) / soft);
    sum += one;
    way += one * off / far;
  }
  if (sum < 1e-20) { return vec2f(0.0); }
  let d = -soft * log(sum);
  let n = way / max(length(way), 1e-5);
  let t = thr.stir.y;
  // (Uneven, slowly: water, not a target.)
  let lively = 0.72 + 0.28 * sin(3.1 * p.x + 0.9 * t) * sin(2.7 * p.y - 0.7 * t);
  let rim = smoothstep(thr.ring.y, thr.ring.y - 0.25, length(p - vec2f(0.0, thr.ring.x)));
  let open = smoothstep(-0.015, 0.02, d) * rim * much;
  let high = open * lively * exp(-max(d, 0.0) / 0.55) * smoothstep(thr.stir.z, thr.stir.z - 0.35, d);
  let a = 6.2831853 * (d / 0.20 - 1.7 * t);
  let b = 6.2831853 * (d / 0.125 - 2.3 * t) + 1.3;
  let up = 0.72 * sin(a) + 0.28 * sin(b);
  let lit = (0.72 * cos(a) + 0.28 * cos(b)) * dot(n, vec2f(-0.45, 0.89));
  let edge = 0.75 * exp(-(d * d) / (0.016 * 0.016)) * (0.45 + 0.55 * smoothstep(-0.5, 0.9, dot(n, vec2f(-0.45, 0.89))));
  let light = high * (0.62 * smoothstep(0.15, 1.0, lit) + 0.42 * smoothstep(0.35, 1.0, up)) + edge * much * rim;
  let deep = high * (0.42 * smoothstep(0.1, 1.0, -lit) + 0.38 * smoothstep(-0.2, -1.0, up));
  return clamp(vec2f(light, deep), vec2f(0.0), vec2f(1.0));
}
// The outline's: how bright, how deep.
fn outlineAt_(p: vec2f) -> vec2f {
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
  return vec2f(min((0.85 * glint + 0.12 * exp(-max(d, 0.0) / 0.05) * (1.0 - within)) * left_, 1.0), deep);
}
@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) p: vec2f) -> @location(0) vec4f {
  gl_FragCoord = at;
  let print = outlineAt_(p) * select(0.0, 1.0, thr.left.x < 1.0);
  let stirs = ripplesAt_(p);
  let light = print.x + stirs.x * (1.0 - print.x);
  let deep = print.y + stirs.y * (1.0 - print.y);
  // (Deep on the pale water of the place behind it, or as the eye comes to it: that place's own deeper cyan.)
  let pale = select(smoothstep(0.5, 0.0, abs(fr.u_eyeAt.z)), 1.0, thr.eye.x > 0.5) * thr.eye.w;
  let a = light + deep * (1.0 - light);
  if (a < 0.004) { discard; }
  let c = mix(mix(vec3f(0.07, 0.27, 0.58), thr.streak.rgb * vec3f(0.72, 0.84, 0.92), pale * smoothstep(0.05, 0.0, print.y)), vec3f(0.86, 0.96, 0.99), light / a);
  return vec4f(paintedOn(c) * a, a);
}
