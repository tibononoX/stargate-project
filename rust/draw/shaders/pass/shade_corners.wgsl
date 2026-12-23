//! uses: piece, made/pass_copy_corners

// The land as its light sees it, all ways side by side: its depth alone, 0 nearest the light.
@vertex
fn corners(p: Piece) -> @builtin(position) vec4f {
  a_grid = p.a_grid;
  a_middle = p.a_middle;
  a_along = p.a_along;
  a_across = p.a_across;
  a_from = p.a_from;
  main_();
  return vec4f(gl_Position.x, -gl_Position.y, 0.5 * (gl_Position.z + gl_Position.w), gl_Position.w);
}
var<private> gl_Position: vec4f;
