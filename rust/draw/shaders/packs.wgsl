//! uses: north, packed, made/inputs, made/pass_pack

var<private> gl_FragCoord: vec4f;

struct Buffer {
  @location(0) g0: vec4u,
  @location(1) g1: vec4u,
  @location(2) g2: vec4u,
  @location(3) g3: vec4u,
}

// A pixel of the land as its piece alone has it: what the passes after read (made/pass_pack).
fn ownOf_(in: Packed) {
  gl_FragCoord = in.at;
  taken_(in);
  v_at = in.at_k.xyz;
  v_slots = slotsOf_(in);
  // (No slope of its own: each pixel has its piece's.)
  v_out = vec3f(0.0, 1.0, 0.0);
  main_();
}
// With its finer relief: its slopes, how much higher it stands (6e4: not kept, worked out where it is read), how fresh its craters are.
fn withFiner_(slopes: vec2f, rise: f32, fresh: f32) -> Buffer {
  g3.y = pack2x16float(vec2f(northTo_(v_north.xy), rise));
  g3.x = ledgeIn_(octOf(normalize(octTo(g3.x) + vec3f(slopes.x, 0.0, slopes.y))), ledge_);
  if (!waterKept()) { g1.y = bitcast<u32>(fresh); }
  return Buffer(g0, g1, g2, g3);
}
