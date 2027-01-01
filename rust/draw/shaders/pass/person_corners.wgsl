//! uses: bound, piece, person, made/pass_person_corners

@vertex
fn corners(c: PersonCorner) -> PersonSeen {
  a_at = c.a_at;
  a_out = c.a_out;
  a_color = c.a_color;
  a_paint = c.a_paint;
  a_look = c.a_look;
  a_joints = c.a_joints;
  a_shares = c.a_shares;
  main_();
  return PersonSeen(placed(gl_Position), v_at, v_out, v_color, v_paint_person, v_look_person, v_air_person, v_shine_person, c.a_on);
}
var<private> gl_Position: vec4f;
