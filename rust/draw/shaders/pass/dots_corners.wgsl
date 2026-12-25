//! uses: bound, piece, afar, dots, made/pass_dots_corners, shaped

const SQUARE_: array<vec2f, 4> = array<vec2f, 4>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(1.0, 1.0));

// A tree standing far, seen as a dot: all it can know worked out here, once a corner; its square as wide as today's point, so many pixels.
@vertex
fn corners(f: Far, @location(8) moved: vec4f) -> Dotted {
  a_place = fallen_(movedOn_(f.a_place, moved));
  a_how = f.a_how;
  a_ground = turnedOn_(f.a_ground, moved);
  a_which = f32(f.which);
  // (Its lower level's square by the corners 0 to 3, its upper's by 4 to 7: drawn apart, trees.rs.)
  a_copy = select(0.0, 1.0, f.corner >= 4u);
  main_();
  let c: vec2f = SQUARE_[f.corner & 3u];
  var at: vec4f = gl_Position;
  if (!all(at == vec4f(2.0, 2.0, 2.0, 1.0))) {
    // (Its chance's part of it, then the lower level's or the upper's: its square as much smaller, by its side's root, as it covers less, about its
    // middle. Wholly kept, as all are short of the thinning: as it was.)
    let part: f32 = v_kept * select(1.0 - v_upper, v_upper, a_copy > 0.5);
    let px: f32 = v_px * select(sqrt(part), 1.0, part >= 1.0);
    at = vec4f(at.xy + c * px / dts.u_window * at.w, at.zw);
  }
  // (Where a pixel is on it: as today's point has it, from its left, from its top. A tree standing as its model's mirror image shows its picture turned over,
  // left to right of its own up: its lit side was away from the sun. A group's picture is no one tree's.)
  var on: vec2f = c;
  if (shape_(a_how.x).x < 0.0 && (v_group.x & 1u) == 0u) {
    let up: vec2f = unpack2x16snorm(v_its.y);
    let side: vec2f = vec2f(up.y, -up.x);
    on = c - 2.0 * dot(c, side) * side;
  }
  return Dotted(placed(at), v_its, v_light, v_tone, v_rods, v_group, vec2f(0.5 + 0.5 * on.x, 0.5 - 0.5 * on.y));
}
var<private> gl_Position: vec4f;
