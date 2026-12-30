//! uses: apart, bound, made/crowns, made/inputs, world

// What a corner of the land's mesh hands to its pixels, in as few rows of four as it goes in: a mesh seen from high up has a million corners, and each row of each is
// kept till its triangles are laid (fourteen rows for eight cost 0.6 to 0.9 ms more at 2560 x 1440 from 60 to 3,000 km up, 2026-12-26). What is one and the same for a
// whole piece is told once a triangle.
struct Packed {
  @invariant @builtin(position) at: vec4f,
  // v_at, then v_abk's third; v_q, then its first; v_k, then its second.
  @location(0) at_k: vec4f,
  @location(1) q_a: vec4f,
  @location(2) k_b: vec4f,
  // v_lie and v_north, each with a half of v_climate.
  @location(3) lie_c: vec4f,
  @location(4) north_c: vec4f,
  // v_shape, then how much of its water is drawn apart (`sunk_`).
  @location(5) shape: vec4f,
  // v_along, then how deep its piece is.
  @location(6) @interpolate(flat) along_: vec4f,
  // Its pages and which quarter of its piece it is; its slopes' places (v_slots), in bits.
  @location(7) @interpolate(flat) told: vec4u,
}
fn handed_(at: vec4f, on: vec3f, slots: vec4i, pages: vec3u) -> Packed {
  let places: u32 = u32(slots.x) | (u32(slots.y + 1) << 10u) | (u32(slots.z) << 21u) | (u32(slots.w) << 22u);
  return Packed(at, vec4f(on, v_abk.z), vec4f(v_q, v_abk.x), vec4f(v_k, v_abk.y), vec4f(v_lie, v_climate.x), vec4f(v_north, v_climate.y), vec4f(v_shape, sunk_),
    vec4f(v_along, v_depth + v_abk.z), vec4u(pages, places));
}
// Taken up again by a pixel, all but where it is on the chart (`at_k`) and its slopes' places.
fn taken_(in: Packed) {
  v_q = in.q_a.xyz;
  // (The planet's point there, a step from the eye's.)
  v_way = fr.u_up + v_q / world_.R_;
  v_abk = vec3f(in.q_a.w, in.k_b.w, in.at_k.w);
  v_depth = in.along_.w - v_abk.z;
  v_along = in.along_.xyz;
  v_climate = vec2f(in.lie_c.w, in.north_c.w);
  v_shape = in.shape.xyz;
  sunk_ = in.shape.w;
  v_k = in.k_b.xyz;
  v_lie = in.lie_c.xyz;
  v_north = in.north_c.xyz;
}
fn slotsOf_(in: Packed) -> vec4i {
  let places: u32 = in.told.w;
  return vec4i(i32(places & 1023u), i32((places >> 10u) & 2047u) - 1, i32((places >> 21u) & 1u), i32((places >> 22u) & 1u));
}
