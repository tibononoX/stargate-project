//! uses: piece, made/pass_copy_corners

@vertex
fn corners(p: Piece) -> @invariant @builtin(position) vec4f {
  a_grid = p.a_grid;
  a_middle = p.a_middle;
  a_along = p.a_along;
  a_across = p.a_across;
  a_from = p.a_from;
  main_();
  return placed(gl_Position);
}
var<private> gl_Position: vec4f;
