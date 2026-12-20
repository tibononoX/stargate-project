//! uses: bound, dhd, made/pass_dhd

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: DhdSeen) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_at = in.v_at;
  v_out = in.v_out;
  v_part_dhd = in.v_part;
  v_key = in.v_key;
  v_air_dhd = in.v_air;
  v_shine_dhd = in.v_shine;
  v_world = in.v_world;
  main_();
  return o;
}
