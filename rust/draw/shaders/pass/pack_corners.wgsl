//! uses: bound, piece, packed, made/pass_pack_corners

@vertex
fn corners(p: Piece, @builtin(instance_index) which: u32) -> Packed {
  a_grid = p.a_grid;
  a_middle = p.a_middle;
  a_along = p.a_along;
  a_across = p.a_across;
  a_from = p.a_from;
  main_();
  return Packed(placed(gl_Position), v_at, v_out, v_way, v_q, v_depth, v_slots, v_abk, v_along, v_climate, v_shape, v_k, v_lie, v_north, vec3u(pagesOf[which], u32(p.a_along.w) & 3u));
}
var<private> gl_Position: vec4f;
