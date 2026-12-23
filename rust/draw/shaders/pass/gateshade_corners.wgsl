//! uses: bound, shades, gate, made/flora

// The gate as the sun's near map sees it, its depth alone: each corner where its faces' program puts it (made/pass_gate_corners), but its iris's
// blades, which cast nothing there.
@vertex
fn corners(c: GateCorner) -> @invariant @builtin(position) vec4f {
  gateTold(c.drawn);
  let what: vec3i = vec3i(floor(c.a_what + 0.5));
  let moves: i32 = what.y / 10;
  if (what.y - moves * 10 >= 7) {
    return vec4f(2.0, 2.0, 2.0, 1.0);
  }
  let at: vec3f = vec3f(turned_gate(slid(c.a_at.xy, moves)), c.a_at.z);
  return mapped_(dr.u_see * vec4f((gt.u_place * vec4f(at * 3.300, 1.0)).xyz, 1.0));
}
