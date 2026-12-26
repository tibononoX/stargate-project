//! uses: bound, piece, afar, made/pass_afar

var<private> gl_FragCoord: vec4f;

@fragment @early_depth_test(less_equal)
fn pixels(in: Sided) -> SidedPixel {
  gl_FragCoord = in.at;
  v_p = in.v_p;
  v_centre = in.v_centre;
  v_low = in.v_low;
  v_how = in.v_how;
  v_radius = in.v_radius;
  v_toward = in.v_toward;
  v_gone = in.v_gone;
  v_look_afar = in.v_look;
  v_year = in.v_year;
  v_squash = in.v_squash;
  v_own = in.v_own;
  v_air_afar = in.v_air;
  v_shine_afar = in.v_shine;
  v_snowy = in.v_snowy;
  main_();
  return SidedPixel(o, NEAREST_ / o_clip.w);
}
