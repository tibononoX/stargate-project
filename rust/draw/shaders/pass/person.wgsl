//! uses: bound, person, made/pass_person

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: PersonSeen) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_at = in.v_at;
  v_out = in.v_out;
  v_color = in.v_color;
  v_paint_person = in.v_paint;
  v_look_person = in.v_look;
  v_air_person = in.v_air;
  v_shine_person = in.v_shine;
  main_();
  return o;
}
