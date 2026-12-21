//! uses: bound, afar, shades, made/pass_shadow

var<private> gl_FragCoord: vec4f;

@fragment @early_depth_test(greater_equal)
fn pixels(in: Shadowed) -> @builtin(frag_depth) f32 {
  gl_FragCoord = in.at;
  v_p = in.v_p;
  v_centre = in.v_centre;
  v_low = in.v_low;
  v_how = in.v_how;
  v_radius = in.v_radius;
  v_toward = in.v_toward;
  v_gone = in.v_gone;
  v_look_shadow = in.v_look;
  v_year = in.v_year;
  v_squash = in.v_squash;
  main_();
  return clamp(0.5 * o_clip.z / o_clip.w + 0.5, 0.0, 1.0);
}
