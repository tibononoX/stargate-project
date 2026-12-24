//! uses: bound, gate, made/globe, made/pass_gateLines

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: GateCut) -> @location(0) vec4f {
  gateTold(in.drawn);
  gl_FragCoord = in.at;
  v_how_gateLines = in.v_how;
  v_off = in.v_off;
  v_half = in.v_half;
  v_air_gateLines = in.v_air;
  v_shine_gateLines = in.v_shine;
  v_world = in.v_world;
  main_();
  // (Told in the screen's numbers. Held between black and white, as eight bits held it before it is laid over.)
  return vec4f(painted(clamp(o.xyz, vec3f(0.0), vec3f(1.0))), clamp(o.w, 0.0, 1.0));
}
