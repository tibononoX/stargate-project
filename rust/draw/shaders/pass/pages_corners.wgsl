//! uses: piece, packed, made/pass_pack_corners

// A quarter of a piece laid out flat, over its page.
@vertex
fn corners(p: Piece) -> Packed {
  a_grid = p.a_grid;
  a_middle = p.a_middle;
  a_along = p.a_along;
  a_across = p.a_across;
  a_from = p.a_from;
  main_();
  let at: vec4f = vec4f(p.a_grid.x / 8.0 - 1.0, 1.0 - p.a_grid.y / 8.0, 0.5, 1.0);
  return Packed(at, v_at, v_out, v_way, v_q, v_depth, v_slots, v_abk, v_along, v_climate, v_shape, v_k, v_lie, v_north, vec3u(0u));
}
var<private> gl_Position: vec4f;
