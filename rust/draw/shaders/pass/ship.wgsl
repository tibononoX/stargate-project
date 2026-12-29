//! uses: bound, ship, swift, through, made/pass_ship

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: ShipSeen) -> @location(0) vec4f {
  // (The ship one is in, by its half on the eye's side of the gate's water: `flown_through.rs`.)
  if (shp.u_holds[1].w > 0.5 && cutAway_(in.v_chart, thr.ring.w)) { discard; }
  gl_FragCoord = in.at;
  v_normal = in.v_normal;
  v_colour = in.v_colour;
  v_at = in.v_at;
  v_hull = in.v_hull;
  v_world = in.v_world;
  v_local_ship = in.v_local;
  v_how_ship = in.v_how;
  v_chart = in.v_chart;
  v_air_ship = in.v_air;
  v_shine_ship = in.v_shine;
  main_();
  // (Told as going with it, pass/smooth.wgsl; the one that stands by the gate, `u_holds`' last, as the land. Its glass and its glows, laid over what is behind
  // them, do not write that channel.)
  return vec4f(o.rgb, select(o.a, select(1.0, RIDES_, shp.u_holds[1].w > 0.5), shp.u_pass == 0));
}
