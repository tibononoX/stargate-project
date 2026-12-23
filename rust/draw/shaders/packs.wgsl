//! uses: packed, made/inputs, made/pass_pack

var<private> gl_FragCoord: vec4f;

struct Buffer {
  @location(0) g0: vec4u,
  @location(1) g1: vec4u,
  @location(2) g2: vec4u,
  @location(3) g3: vec4u,
  @location(4) gw: u32,
}

// A pixel of the land as its piece alone has it: what the passes after read (made/pass_pack).
fn ownOf_(in: Packed) {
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
}
// Its way north on the chart, one number for two: how far round a square it is, 0 along x, from -2 to 2 (fromHigh.wgsl northFrom_ reads it).
fn northTo_(n: vec2f) -> f32 {
  let t: f32 = n.x / max(abs(n.x) + abs(n.y), 1e-6);
  return select(1.0 - t, t - 1.0, n.y < 0.0);
}
// With its finer relief: its slopes, how much higher it stands (6e4: not kept, worked out where it is read), how fresh its craters are.
fn withFiner_(slopes: vec2f, rise: f32, fresh: f32) -> Buffer {
  g3.y = pack2x16float(vec2f(northTo_(v_north.xy), rise));
  g3.x = octOf(normalize(octTo(g3.x) + vec3f(slopes.x, 0.0, slopes.y)));
  if (!waterKept()) { g1.y = bitcast<u32>(fresh); }
  return Buffer(g0, g1, g2, g3, gw);
}
