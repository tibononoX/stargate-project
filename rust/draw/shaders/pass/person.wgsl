//! uses: bound, person, swift, through, made/pass_person

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: PersonSeen) -> @location(0) vec4f {
  // (Nothing of him shows on the other side of the gate's water.)
  if (cutAway_(in.v_at, thr.ring.z)) { discard; }
  gl_FragCoord = in.at;
  v_at = in.v_at;
  v_out = in.v_out;
  v_color = in.v_color;
  v_paint_person = in.v_paint;
  v_look_person = in.v_look;
  v_air_person = in.v_air;
  v_shine_person = in.v_shine;
  main_();
  // (Aboard the jumper, told as going with it: `u_there` 2, draw/src/person.rs; 3 in the Tel'tak, that stands.)
  return vec4f(o.rgb, select(1.0, RIDES_, prs.u_there > 1.5 && prs.u_there < 2.5));
}
