//! uses: bound, ship, swift, through, made/pass_ship

var<private> gl_FragCoord: vec4f;

// What one may use of it as one looks at it: a little lighter, and lit along its edge, where it turns away from the eye. Over what is seen, as bright by night as by day.
fn usedShows_(c: vec3f) -> vec3f {
  let much: f32 = shp.u_used[0].w;
  if (much <= 0.0 || shp.u_pass != 0 || any(v_hull < shp.u_used[0].xyz - 0.01) || any(v_hull > shp.u_used[1].xyz + 0.01)) { return c; }
  let along: f32 = 1.0 - abs(dot(normalize(v_normal), normalize(shp.u_shipEye - v_world)));
  let light: f32 = much * (0.05 + 0.5 * along * along * along);
  return c + (1.0 - c) * light * vec3f(1.0, 0.94, 0.82);
}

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
  o = vec4f(usedShows_(o.rgb), o.a);
  // (Told as going with it, pass/smooth.wgsl; the one that stands by the gate, `u_holds`' last, as the land. Its glass and its glows, laid over what is behind
  // them, do not write that channel.)
  return vec4f(o.rgb, select(o.a, select(1.0, RIDES_, shp.u_holds[1].w > 0.5), shp.u_pass == 0));
}
