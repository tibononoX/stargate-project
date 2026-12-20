//! uses: bound, gate, made/pass_gate

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: GateSeen) -> @location(0) vec4f {
  gateTold(in.drawn);
  gl_FragCoord = in.at;
  v_at = in.v_at;
  v_own_gate = in.v_own;
  v_grain_gate = in.v_grain;
  v_color = in.v_color;
  v_out = in.v_out;
  v_part = in.v_part;
  v_air_gate = in.v_air;
  v_shine_gate = in.v_shine;
  v_world = in.v_world;
  main_();
  return o;
}
