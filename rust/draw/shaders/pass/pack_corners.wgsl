//! uses: bound, piece, packed, made/pass_pack_corners

@vertex
fn corners(p: Piece, @builtin(instance_index) which: u32) -> Packed {
  // (The foot of a wall: the edge right over it, let down once all else is worked out, so that its wall is of the edge's own ground: given.rs `walls`.)
  let foot: bool = p.a_grid.x > 31.5;
  a_grid = p.a_grid - select(0.0, 32.0, foot);
  a_middle = p.a_middle;
  a_along = p.a_along;
  a_across = p.a_across;
  a_from = p.a_from;
  main_();
  if (foot) {
    gl_Position -= dr.u_see * vec4f(fr.u_range[0].y * (v_way * fr.u_eyeFrame), 0.0);
  }
  return handed_(placed(gl_Position), v_at, v_slots, vec3u(pagesOf[which], u32(p.a_along.w) & 3u));
}
var<private> gl_Position: vec4f;
