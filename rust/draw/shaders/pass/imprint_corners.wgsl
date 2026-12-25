//! uses: bound, piece, through

// A square in the water, as wide as it, a little before it on the eye's side: the less so the nearer the eye is, or it is seen from its edge beside the water's own.
struct ImprintSeen {
  @invariant @builtin(position) at: vec4f,
  @location(0) p: vec2f,
}
@vertex
fn corners(@builtin(vertex_index) i: u32) -> ImprintSeen {
  let p = vec2f(0.0, thr.ring.x) + (vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0) * thr.ring.y;
  let its = vec3f(p, sign(fr.u_eyeAt.z) * min(0.05, 0.4 * abs(fr.u_eyeAt.z)));
  return ImprintSeen(placed(dr.u_see * vec4f(its - fr.u_eyeAt, 1.0)), p);
}
