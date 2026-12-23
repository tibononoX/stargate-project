//! uses: bound, afar, dots, made/pass_dots

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: Dotted) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_its = in.v_its;
  v_light = in.v_light;
  v_tone = in.v_tone;
  v_rods = in.v_rods;
  v_group = in.v_group;
  v_on = in.v_on;
  main_();
  return o;
}
