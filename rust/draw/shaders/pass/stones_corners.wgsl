//! uses: bound, piece, things, stones/near

// A world's own stone by its corners (stones/near), told to its pixels as today's things are, its kind in the place of how thin it is.
@vertex
fn corners(t: Thing) -> Lain {
  a_at = t.a_at;
  a_out = t.a_out;
  a_color = t.a_color;
  a_place = t.a_place;
  a_how = t.a_how;
  a_own = t.a_own;
  main_();
  // (One left out is put off the picture. The others: seen from the eye, as the land is.)
  if (!all(gl_Position == vec4f(2.0, 2.0, 2.0, 1.0))) {
    gl_Position = dr.u_see * vec4f(v_at - fr.u_eyeAt, 1.0);
  }
  return Lain(placed(gl_Position), v_at, v_out, vec4f(v_color, v_thin_things), vec4f(v_snow, v_shown, a_color.z), v_ground, v_spot, v_rocky, v_grows, v_moss, v_to[0], v_to[1], v_to[2], v_air_things, v_shine_things, vec4f(v_blue, v_over.x), vec4f(v_orange, v_over.y));
}
var<private> gl_Position: vec4f;
