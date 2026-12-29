//! uses: holo

// A ship as light, by its own model: the one flown gold, each of its faces as lit as it is turned, so that its shape is read, its edges pale; another of what stands there's colour, gone
// toward the rim as that is.
@fragment
fn pixels(in: HoloHull) -> @location(0) vec4f {
  let to = normalize(holo.eye.xyz - in.place);
  var n = normalize(in.out);
  if (dot(n, to) < 0.0) {
    n = -n;
  }
  let lit = holo.light.w + (1.0 - holo.light.w) * max(dot(n, holo.light.xyz), 0.0);
  let rim = pow(1.0 - max(dot(n, to), 0.0), 3.0);
  if (in.which > 0.5) {
    let look = select(holo.thing, holo.room, in.which > 1.5);
    let a = look.a * holoThere_(in.place);
    if (a <= 0.0) {
      discard;
    }
    return vec4f(min(look.rgb * (lit + 0.5 * rim), vec3f(1.0)) * a, a);
  }
  // (Its colour is a lamp's: a face that looks at the light is a little under it, one that looks away a third.)
  let c = holo.hull.rgb * (0.12 + 0.8 * lit) + vec3f(0.45, 0.40, 0.28) * rim;
  return vec4f(min(c, vec3f(1.0)) * holo.hull.a, holo.hull.a);
}
