//! uses: apart, bound, made/blocks, made/inputs, packed, world

// How the water lies there (beds.wgsl).
var<private> v_at: vec3f;

@fragment
fn pixels(in: Packed) -> @location(0) vec4u {
  taken_(in);
  v_at = in.at_k.xyz;
  let slots: vec4i = slotsOf_(in);
  let here: f32 = waterUnder_(slots.x, slots, v_abk);
  // From the eye to its level top (as `fromG` has it, its top under the land beside it).
  let bent: f32 = (2.0 * dot(fr.u_up, v_q) + dot(v_q, v_q) / world_.R_) / world_.R_;
  let long_: f32 = sqrt(1.0 + bent);
  let dips_: f32 = 0.01 * max(0.0, 2.0 * world_.spacing_ / exp2(v_depth) - 20.0);
  let high: f32 = select(max(v_at.y, fr.u_land.x), v_at.y, v_at.y < fr.u_land.x - dips_ - 0.01) + min(here, 0.0);
  let rel: vec3f = (v_q - fr.u_lift + (high - world_.R_ * bent / (long_ * (1.0 + long_))) * v_way) * fr.u_eyeFrame;
  return bitcast<vec4u>(vec4f(here, rel.y, sunk_, max(v_climate.x - v_k.x + 300.0, 1.0)));
}
