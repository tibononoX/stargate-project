//! uses: bound, things, stones/lit

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: Lain) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_at = in.v_at;
  v_out = in.v_out;
  v_color = in.v_color.xyz;
  v_thin_things = in.v_color.w;
  v_snow = in.v_shown.x;
  v_shown = in.v_shown.yz;
  v_itsSide = in.v_shown.w;
  v_ground = in.v_ground;
  v_spot = in.v_spot;
  v_rocky = in.v_rocky;
  v_grows = in.v_grows;
  v_moss = in.v_moss;
  v_to = mat3x3f(in.v_to0, in.v_to1, in.v_to2);
  v_air_things = in.v_air;
  v_shine_things = in.v_shine;
  v_blue = in.v_blue.xyz;
  v_orange = in.v_orange.xyz;
  v_over = vec2f(in.v_blue.w, in.v_orange.w);
  main_();
  return o;
}
