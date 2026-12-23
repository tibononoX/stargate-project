//! uses: bound, shades, person, made/flora

// The person as the sun's near map sees him, his depth alone: each corner where his bones carry it (as his depth program has it).
@vertex
fn corners(c: PersonCorner) -> @invariant @builtin(position) vec4f {
  a_joints = c.a_joints;
  a_shares = c.a_shares;
  return mapped_(dr.u_see * vec4f(skinned(vec4f(c.a_at, 1.0)) - vec3f(prs.u_from.x, 0.0, prs.u_from.y), 1.0));
}
var<private> a_joints: vec4u;
var<private> a_shares: vec4f;
