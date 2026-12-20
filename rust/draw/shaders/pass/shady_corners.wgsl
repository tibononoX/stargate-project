//! uses: bound, trees, shades, made/pass_shady_corners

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
  return Shady(mapped_(gl_Position), v_mat, v_uv, v_k_shady, v_h, c.which);
}
var<private> gl_Position: vec4f;
