//! uses: piece, landed, made/pass_far_corners

@vertex
fn corners(p: Piece) -> Landed {
  a_grid = p.a_grid;
  a_middle = p.a_middle;
  a_along = p.a_along;
  a_across = p.a_across;
  a_from = p.a_from;
  main_();
  return Landed(placed(gl_Position), v_at, v_out, v_rel, v_depth, v_slots, v_abk, v_along, v_q, v_way, v_fires, v_climate, v_shape, v_k, v_north);
}
var<private> gl_Position: vec4f;
