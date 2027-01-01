//! uses: beds, bound, piece, packed, made/pass_pack_corners

// The land's pieces from straight above, for the water's depth round the eye (beds.wgsl).
@vertex
fn corners(p: Piece) -> Packed {
  a_grid = p.a_grid;
  a_middle = p.a_middle;
  a_along = p.a_along;
  a_across = p.a_across;
  a_from = p.a_from;
  main_();
  return handed_(vec4f(v_rel.x / BEDS_, -v_rel.z / BEDS_, 0.5, 1.0), v_at, v_slots, vec3u(0u));
}
var<private> gl_Position: vec4f;
