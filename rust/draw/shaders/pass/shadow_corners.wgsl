//! uses: bound, afar, shades, made/pass_shadow_corners

const TURNED_: array<vec2f, 6> = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0));

@vertex
fn corners(f: Far) -> Shadowed {
  a_place = f.a_place;
  a_how = f.a_how;
  a_ground = f.a_ground;
  a_which = f32(f.which);
  a_corner = TURNED_[f.corner];
  gl_Position = vec4f(0.0);
  main_();
  return Shadowed(mapped_(gl_Position), v_p, v_centre, v_low, v_how, v_radius, v_toward, v_gone, v_look_shadow, v_year, v_squash);
}
var<private> gl_Position: vec4f;
