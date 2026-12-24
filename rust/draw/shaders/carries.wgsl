//! uses: bound, falls/shade, made/airNear, made/blocks

// What goes with a thing from a corner to its pixels: the air between it and the eye (`made/airNear` airAt: its light, how much it takes), what that lets through by
// colour, and how much of the sun's light no hill keeps from there.
struct Carries_ {
  air: vec4f,
  shine: vec4f,
}
fn carries_(at: vec3f, off: f32) -> Carries_ {
  var way: vec3f = at - fr.u_eyeAt;
  let far: f32 = length(way);
  way /= max(far, 0.001);
  var through: vec3f;
  let air: vec4f = airAt(at, way, far, 1.0, &through);
  return Carries_(air, vec4f(through, hillOpen_(at - fr.u_eyeAt, off)));
}
