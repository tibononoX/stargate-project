//! uses: bound, piece, afar, dots, made/pass_dots_corners

const SQUARE_: array<vec2f, 4> = array<vec2f, 4>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(1.0, 1.0));

// A tree standing far, seen as a dot: all it can know worked out here, once a corner; its square as wide as today's point, so many pixels.
@vertex
fn corners(f: Far) -> Dotted {
  a_place = fallen_(f.a_place);
  a_how = f.a_how;
  a_ground = f.a_ground;
  a_which = f32(f.which);
  main_();
  let c: vec2f = SQUARE_[f.corner];
  var at: vec4f = gl_Position;
  if (!all(at == vec4f(2.0, 2.0, 2.0, 1.0))) {
    at = vec4f(at.xy + c * v_px / dts.u_window * at.w, at.zw);
  }
  // (Where a pixel is on it: as today's point has it, from its left, from its top.)
  return Dotted(placed(at), v_its, v_light, v_tone, v_rods, v_group, vec2f(0.5 + 0.5 * c.x, 0.5 - 0.5 * c.y));
}
var<private> gl_Position: vec4f;
