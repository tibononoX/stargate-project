//! uses: bound, trees, shades, made/pass_shady_corners, climbers

@vertex
fn corners(c: Corner) -> Shady {
  p_at = c.p_at;
  p_normal = c.p_normal;
  p_colour = c.p_colour;
  p_uv = c.p_uv;
  a_place = c.a_place;
  a_how = c.a_how;
  a_how2 = c.a_how2;
  tr = treesOf[c.which];
  main_();
  // (As it grew bent: its place in the sun's map as `main_` put it, again.)
  v_at = bent_(v_at, c.a_place.xyz, c.bend);
  // (A climber this tree has not: gone, at its foot. climbers.wgsl.)
  if (climbNot_(v_mat, v_k_shady, c.a_how.x, c.a_place.w)) {
    v_at = c.a_place.xyz;
  }
  gl_Position = dr.u_see * vec4f(v_at, 1.0);
  return Shady(mapped_(gl_Position), v_mat, v_uv, v_k_shady, v_h, c.which);
}
var<private> gl_Position: vec4f;
