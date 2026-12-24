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
  if (inLight()) { return vec4f(dithered(o.xyz), clamp(o.w, 0.0, 1.0)); }
  // (Held between black and white, as eight bits held it before it is laid over.)
  return clamp(o, vec4f(0.0), vec4f(1.0));
}
