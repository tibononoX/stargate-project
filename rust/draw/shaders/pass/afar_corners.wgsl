//! uses: bound, piece, afar, made/pass_afar_corners

const CORNERS_: array<vec2f, 6> = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0));

@vertex
fn corners(f: Far) -> Sided {
  a_place = fallen_(f.a_place);
  a_how = f.a_how;
  a_ground = f.a_ground;
  a_which = f32(f.which);
  a_corner = CORNERS_[f.corner];
  gl_Position = vec4f(0.0);
  main_();
  // (One left out is put off the picture. The others: seen from the eye, as the land is.)
  if (!all(gl_Position == vec4f(2.0, 2.0, 2.0, 1.0))) {
    gl_Position = dr.u_see * vec4f(v_centre + v_p + vec3f(0.0, v_low, 0.0) - fr.u_eyeAt, 1.0);
  }
  return Sided(placed(gl_Position), v_p, v_centre, v_low, v_how, v_radius, v_toward, v_gone, v_look_afar, v_year, v_squash, v_own, v_air_afar, v_shine_afar);
}
var<private> gl_Position: vec4f;
