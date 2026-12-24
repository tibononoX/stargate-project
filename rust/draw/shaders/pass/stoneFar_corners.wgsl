//! uses: bound, piece, specks, stones/far

// A world's own stone lying far (stones/far), seen by its pictures: all it can know worked out here, once a corner; its square as wide
// as today's point, so many pixels, at its ball's near side's depth (how far that is, told in the place of today's depth).
@vertex
fn corners(s: Speck) -> Specked {
  let m = s.moved;
  a_place = vec4f(m.x * s.a_place.x - m.y * s.a_place.z + m.z, s.a_place.y, m.y * s.a_place.x + m.x * s.a_place.z + m.w, s.a_place.w);
  // (Its ground's slope along x and z turned with it; its own turn, by some millionths of a radian, left: world::moment `Chart::moved`.)
  a_how = vec4f(s.a_how.xy, m.x * s.a_how.z - m.y * s.a_how.w, m.y * s.a_how.z + m.x * s.a_how.w);
  a_own = s.a_own;
  a_more = s.a_more;
  main_();
  // (Its square's corners in the order today's specks have them, `SPECK_SQUARE_`.)
  let c: vec2f = vec2f(f32(s.corner & 1u), f32(s.corner >> 1u)) * 2.0 - 1.0;
  var at: vec4f = gl_Position;
  if (all(at == vec4f(2.0, 2.0, 2.0, 1.0))) {
    at = vec4f(2.0, 2.0, NEAREST_, 1.0);
  } else {
    at = vec4f(at.x + c.x * v_px / sp.u_window.x * at.w, -(at.y + c.y * v_px / sp.u_window.y * at.w), NEAREST_ * at.w / at.z, at.w);
  }
  // (Where a pixel is on it: as today's point has it, from its left, from its top.)
  let on: vec2f = vec2f(0.5 + 0.5 * c.x, 0.5 - 0.5 * c.y);
  return Specked(at, v_centre, v_ball, vec4f(v_to[0], v_soil.x), vec4f(v_to[1], v_soil.y), vec4f(v_to[2], v_soil.z), v_right, v_up, v_cell, vec4f(v_lies, v_much), vec4f(v_tintA, v_snow), vec4f(v_tintB, v_soil.w), v_shown, v_air_specks, v_shine_specks, vec4f(v_blue, on.x), vec4f(v_orange, on.y));
}
var<private> gl_Position: vec4f;
