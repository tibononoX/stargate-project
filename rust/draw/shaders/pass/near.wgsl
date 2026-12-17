//! uses: landed, made/pass_near

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: Landed) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_at = in.v_at;
  v_out = in.v_out;
  v_rel = in.v_rel;
  v_depth = in.v_depth;
  v_slots = in.v_slots;
  v_abk = in.v_abk;
  v_along = in.v_along;
  v_q = in.v_q;
  v_way = in.v_way;
  v_fires = in.v_fires;
  v_climate = in.v_climate;
  v_shape = in.v_shape;
  v_k = in.v_k;
  v_north = in.v_north;
  main_();
  return o;
}
