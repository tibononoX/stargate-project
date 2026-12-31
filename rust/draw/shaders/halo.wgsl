//! uses: bound, kinds, suns, suns_told, made/blocks

// Each kind of star's own glare, out in space (world/src/sky/halo.rs): a halo of its colours, the owner's choices of 2026-12-30.

// How much the worlds before a sun leave of what is behind them that way: its giant and its moons, its system's other planets, and the world one is over, as a ball (its
// land hides by itself where it is drawn). `px`: a pixel's width, radians.
fn worldsLeave_(d: vec3f, px: f32) -> f32 {
  var left = bodiesLeave_(d, px);
  if (fr.u_globe.x > 0.0 && fr.u_globe.y > 0.0) {
    let edge = -acos(1.0 / (1.0 + fr.u_globe.y));
    left *= mix(1.0, smoothstep(-px, px, asin(clamp(d.y, -1.0, 1.0)) - edge), fr.u_globe.x);
  }
  let way = fr.u_frame * vec3f(d.x, d.y, -d.z);
  for (var i = 0; i < min(fr.u_planetCount, 17); i++) {
    let ball = fr.u_planets[i];
    if (ball.w < px || fr.u_planetSun[i].w < 0.5) { continue; }
    left *= leaves_(vec4f(ball.xyz, sin(ball.w)), way, px);
  }
  return left;
}

// The `k`th's, looking that way, as it is shown over black (1 less e to the less it).
fn sunHalo_(k: i32, d: vec3f) -> vec3f {
  let told_ = suns_.sun[k].halo[0];
  if (told_.x <= 0.0) { return vec3f(0.0); }
  let way = suns_.sun[k].seen.xyz;
  let off = degrees(sunOff_(d, way));
  let reach = told_.y;
  let tone = suns_.sun[k].halo[1];
  let outer = suns_.sun[k].halo[2];
  // (From its own edge, that way: an oval's is nearer over its poles.)
  let hole = i32(suns_.sun[k].shape.w) >= HOLE_DISC_;
  let on = select(onSun_(k, d, way, radians(max(told_.w, 1e-6))).q, off / max(told_.w, 1e-9), hole);
  let beyond = off * max(1.0 - 1.0 / max(on, 1e-6), 0.0);
  let out_ = max(sqrt(beyond * beyond + outer.w * outer.w) - outer.w, 0.0);
  var g = told_.x * (0.62 / (1.0 + pow(out_ / reach, told_.z)) + 0.75 / (1.0 + pow(out_ / (0.3 * reach), 2.6)));
  // (Over its disc too while it is hardly more than a point, or that was darker than the glow round it; off it by degrees, as its face comes to be seen (`WARMS`, halo.rs), but for its
  // very edge, so that no line is there.)
  if (hole) {
    g *= smoothstep(0.0, 0.5 * told_.w, off);
  } else {
    g *= mix(1.0, exp(-max(1.0 - on, 0.0) / 0.12), smoothstep(log(0.12), log(11.0), log(max(told_.w, 1e-6))));
  }
  let first = mix(tone.rgb, vec3f(1.0), tone.w);
  return g * mix(mix(first, tone.rgb, smoothstep(0.0, 1.1 * reach, out_)), outer.rgb, smoothstep(0.5 * reach, 1.8 * reach, out_));
}
