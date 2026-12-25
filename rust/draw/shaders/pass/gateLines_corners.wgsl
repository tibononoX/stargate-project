//! uses: bound, piece, gate, made/pass_gateLines_corners

@vertex
fn corners(l: GateLine) -> GateCut {
  gateTold(l.drawn);
  gl_VertexID = i32(l.corner);
  a_ends = l.a_ends;
  a_how = l.a_how;
  a_far = l.a_far;
  a_before = l.a_before;
  a_after = l.a_after;
  main_();
  return GateCut(placed(gl_Position), v_how_gateLines, v_off, v_half, v_air_gateLines, v_shine_gateLines, v_world, l.drawn);
}
var<private> gl_Position: vec4f;
var<private> gl_VertexID: i32;
