//! uses: bound, cave, piece

// The land over a cave's mouth, nearer to the eye than it is by as much as it would be a hand's breadth higher, more the farther: the land as it is drawn stands off its own
// height by that, and the lower one looks over it the farther before it that is seen.
@vertex
fn corners(@location(0) spot: vec3f, @location(3) which: u32) -> @builtin(position) vec4f {
  let c = &cavesOf[which];
  let rel: vec3f = (*c).at.xyz + (*c).right.xyz * spot.x + (*c).up.xyz * spot.y + (*c).back.xyz * spot.z - fr.u_eyeAt + (*c).up.xyz * 0.04;
  let far: f32 = length(rel);
  let seen: vec4f = placed(dr.u_see * vec4f(rel, 1.0));
  let over: f32 = max(abs(dot(rel, (*c).up.xyz)), 0.3);
  let nearer: f32 = min(far * (0.12 + 0.004 * far) / over, 1.0 + 0.06 * far);
  return vec4f(seen.xy, seen.z * far / max(far - nearer, 0.3 * far), seen.w);
}
