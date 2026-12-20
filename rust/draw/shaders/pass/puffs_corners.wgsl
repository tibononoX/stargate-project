//! uses: bound, piece, horizon, made/pass_puffs_corners

@vertex
fn corners(c: PuffCorner, @builtin(vertex_index) corner: u32) -> PuffSeen {
  gl_VertexID = i32(corner);
  a_st = c.a_st;
  a_ball = c.a_ball;
  a_way = c.a_way;
  main_();
  return PuffSeen(placed(gl_Position), v_at, v_dome, v_out, v_foam, v_tuft, v_spike, v_side, v_streaks, v_clumps, v_in_puffs, v_air_puffs, v_shine_puffs, v_world);
}
var<private> gl_Position: vec4f;
var<private> gl_VertexID: i32;
