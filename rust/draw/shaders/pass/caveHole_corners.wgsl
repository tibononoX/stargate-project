//! uses: bound, cave, piece

// The same as far as can be: where it was the nearest, nothing is there any more.
@vertex
fn corners(@location(0) spot: vec3f, @location(3) which: u32) -> @builtin(position) vec4f {
  let c = &cavesOf[which];
  let rel: vec3f = (*c).at.xyz + (*c).right.xyz * spot.x + (*c).up.xyz * spot.y + (*c).back.xyz * spot.z - fr.u_eyeAt + (*c).up.xyz * 0.04;
  let seen: vec4f = placed(dr.u_see * vec4f(rel, 1.0));
  return vec4f(seen.xy, 0.0, seen.w);
}
