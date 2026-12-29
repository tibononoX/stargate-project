//! uses: holo

// The ship as light: of one colour, lit by its turn, brighter along its edges.
@fragment
fn pixels(in: HoloHull) -> @location(0) vec4f {
  let to = normalize(holo.eye.xyz - in.place);
  var n = normalize(in.out);
  if (dot(n, to) < 0.0) {
    n = -n;
  }
  let lit = holo.light.w + (1.0 - holo.light.w) * max(dot(n, holo.light.xyz), 0.0);
  let c = holo.hull.rgb * (1.15 * lit + 0.45 * pow(1.0 - max(dot(n, to), 0.0), 2.0));
  return vec4f(min(c, vec3f(1.0)) * holo.hull.a, holo.hull.a);
}
