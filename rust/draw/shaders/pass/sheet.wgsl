//! uses: bound, horizon, made/flora, made/globe, made/pass_sheet, through

// How much of the water is there by the ground it stands in, 0 to 1: it goes down into it and thins out over 7 cm there, a little unevenly, the ground itself
// seen through it (the owner, 2026-12-25: "a little 'blending' effect at the bottom of the EH where it meets the ground"; at 13 cm "maybe a bit too soft"; all
// of it over the ground, "it looks like the EH cuts too high ... it should be more 'in the ground'"). The ground's relief is seen near as lying under what is
// drawn of it, 2 to 6 cm (`G_DEPTH`, as far as `u_parallax`): the water goes down as far. None of this seen from the place behind it.
const WATER_THIN: f32 = 0.07;
fn waterFoot_(unit: vec2f) -> f32 {
  if (thr.eye.x > 0.5) { return 1.0; }
  let p = (2.0 * unit - 1.0) * 2.6005;
  let at = vec3f(p.x, sht.u_centre + p.y, 0.0);
  let over = at.y - groundBy_(p.x);
  if (over > 0.3) { return 1.0; }
  let near = 1.0 - smoothstep(0.6 * fr.u_parallax, max(fr.u_parallax, 0.01), length(at - fr.u_eyeAt));
  let uneven = 0.035 * (footAt(at, 6.0) - 0.5) + 0.02 * (footAt(at, 21.0) - 0.5);
  return smoothstep(0.0, WATER_THIN, over + uneven + mix(0.02, 0.055, near));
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
