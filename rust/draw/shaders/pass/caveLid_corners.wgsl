//! uses: bound, cave, piece

// The land over a cave's mouth, a little nearer to the eye than it is: the land as it is drawn stands off its own height by as much, the more the farther.
@vertex
fn corners(@location(0) spot: vec3f, @location(3) which: u32) -> @builtin(position) vec4f {
  let c = &cavesOf[which];
  let rel: vec3f = (*c).at.xyz + (*c).right.xyz * spot.x + (*c).up.xyz * spot.y + (*c).back.xyz * spot.z - fr.u_eyeAt;
  let far: f32 = length(rel);
  let seen: vec4f = placed(dr.u_see * vec4f(rel, 1.0));
  return vec4f(seen.xy, seen.z * far / max(far - 0.05 - min(0.01 * far, 1.5), 0.3 * far), seen.w);
}
