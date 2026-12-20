//! uses: bound, piece, gate, made/pass_gate_corners

@vertex
fn corners(c: GateCorner) -> GateSeen {
  gateTold(c.drawn);
  a_at = c.a_at;
  a_out = c.a_out;
  a_what = c.a_what;
  main_();
  return GateSeen(placed(gl_Position), v_at, v_own_gate, v_grain_gate, v_color, v_out, v_part, v_air_gate, v_shine_gate, v_world, c.drawn);
}
var<private> gl_Position: vec4f;
