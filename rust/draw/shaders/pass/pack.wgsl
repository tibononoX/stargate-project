//! uses: packed, made/pass_pack

var<private> gl_FragCoord: vec4f;

struct Buffer {
  @location(0) g0: vec4u,
  @location(1) g1: vec4u,
  @location(2) g2: vec4u,
  @location(3) g3: vec4u,
  @location(4) gw: u32,
}

@fragment
fn pixels(in: Packed) -> Buffer {
  gl_FragCoord = in.at;
  v_at = in.v_at;
  v_out = in.v_out;
  v_way = in.v_way;
  v_q = in.v_q;
  v_depth = in.v_depth;
  v_slots = in.v_slots;
  v_abk = in.v_abk;
  v_along = in.v_along;
  v_climate = in.v_climate;
  v_shape = in.v_shape;
  v_k = in.v_k;
  v_lie = in.v_lie;
  v_north = in.v_north;
  main_();
  return Buffer(g0, g1, g2, g3, gw);
}
