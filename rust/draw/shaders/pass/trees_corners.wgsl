//! uses: sway, bound, piece, trees, made/pass_trees_corners, climbers, snowed

@vertex
fn corners(c: Corner) -> Leafed {
  p_at = c.p_at;
  p_normal = c.p_normal;
  p_colour = c.p_colour;
  p_uv = c.p_uv;
  a_place = c.a_place;
  a_how = c.a_how;
  a_how2 = c.a_how2;
  tr = treesOf[c.which];
  main_();
  v_at = bent_(v_at, c.a_place.xyz, c.bend);
  // (A climber this tree has not: gone, at its foot. climbers.wgsl.)
  if (climbNot_(v_mat, v_k_trees, c.a_how.x, c.a_place.w)) {
    v_at = c.a_place.xyz;
  }
  // (Seen from the eye, as the land is: the chart's ways are the eye's own there, and its round is a millimetre so near.)
  // (Where the wind has it now: lit, shaded and painted where it stands at rest; one that lies stays.)
  let high: f32 = c.a_place.w * (tr.u_crown.y + tr.u_crownSize.y);
  let sways: vec4f = swayed_(v_at, c.a_place.xyz, high, suppleOf[c.which] * (1.0 - c.a_how2.x), c.a_how.x, leafs_(v_mat, v_uv.x, v_k_trees));
  gl_Position = dr.u_see * vec4f(v_at + sways.xyz - fr.u_eyeAt, 1.0);
  return Leafed(placed(gl_Position), v_local, v_normal, v_colour, v_mat, v_uv, v_how, v_at, v_k_trees, v_h, v_air_trees, v_shine_trees, c.which, sways.w, vec3f(v_local.y * c.a_place.w, clamp(0.025 * high, 0.06, 0.35), snowOnTree_(c.a_how.x, v_h == 1)));
}
var<private> gl_Position: vec4f;
