//! uses: bound, specks, made/pass_specks

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: Specked) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_centre = in.v_centre;
  v_ball = in.v_ball;
  v_to = mat3x3f(in.v_to0.xyz, in.v_to1.xyz, in.v_to2.xyz);
  v_soil = vec4f(in.v_to0.w, in.v_to1.w, in.v_to2.w, in.v_tintB.w);
  v_right = in.v_right;
  v_up = in.v_up;
  v_cell = in.v_cell;
  v_lies = in.v_lies.xy;
  v_much = in.v_lies.zw;
  v_tintA = in.v_tintA.xyz;
  v_snow = in.v_tintA.w;
  v_tintB = in.v_tintB.xyz;
  v_shown = in.v_shown;
  v_air_specks = in.v_air;
  v_shine_specks = in.v_shine;
  v_blue = in.v_blue.xyz;
  v_orange = in.v_orange.xyz;
  v_on = vec2f(in.v_blue.w, in.v_orange.w);
  main_();
  return o;
}
