//! uses: bound, horizon, made/flora, made/globe, made/pass_sheet, through

// How much of the water is there by the ground it stands in, 0 to 1: it thins out over its last 7 cm, a little unevenly, the ground itself seen through
// it (the owner, 2026-12-25: "a little 'blending' effect at the bottom of the EH where it meets the ground"). None of it seen from the place behind it.
// (At 0.13 m it was "maybe a bit too soft".)
const WATER_THIN: f32 = 0.07;
fn waterFoot_(unit: vec2f) -> f32 {
  if (thr.eye.x > 0.5) { return 1.0; }
  let wide: f32 = 2.6005;
  let p = (2.0 * unit - 1.0) * wide;
  let high = sht.u_centre + p.y;
  let k = clamp((0.5 + 0.5 * p.x / wide) * 15.0, 0.0, 14.999);
  let i = i32(k);
  let over = high - mix(thr.ground[i / 4][i % 4], thr.ground[(i + 1) / 4][(i + 1) % 4], fract(k));
  if (over > 0.3) { return 1.0; }
  let uneven = 0.035 * (footAt(vec3f(p.x, high, 0.0), 6.0) - 0.5) + 0.02 * (footAt(vec3f(p.x, high, 0.0), 21.0) - 0.5);
  return smoothstep(0.0, WATER_THIN, over + uneven);
}

@fragment
fn pixels(in: SheetSeen) -> @location(0) vec4f {
  v_unit = in.v_unit;
  v_st = in.v_st;
  v_lit = in.v_lit;
  v_air_sheet = in.v_air;
  v_shine_sheet = in.v_shine;
  main_();
  // (Its light goes a little farther down than it does: the ground right under it is lit by it, or a dark line lay there at night.)
  let there = waterFoot_(in.v_unit);
  return vec4f(o.xyz * mix(there, sqrt(there), 0.7), o.w * there);
}
