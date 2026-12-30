//! uses: bound, kinds, suns, suns_told, made/blocks

// Each kind of star's own glare, out in space (world/src/sky/halo.rs): the owner's choices of 2026-12-30.

// How far out along a long point over a pole, and beside it, degrees: how bright. `foot`: how wide it begins.
fn sunPoint_(along: f32, beside: f32, long: f32, foot: f32, px: f32) -> f32 {
  let s = along / long;
  if (s <= -0.02 || s >= 1.0) { return 0.0; }
  let w = foot * (1.0 - s) * (1.0 - 0.5 * s) + 0.7 * px;
  return (1.0 - s) * (1.0 - s) * exp(-beside * beside / (w * w)) * foot / w * smoothstep(-0.02, 0.03, s);
}
// The `k`th's, looking that way, as it is shown over black (1 less e to the less it); `px`: a pixel's width, degrees.
fn sunHalo_(k: i32, d: vec3f, px: f32) -> vec3f {
  let told_ = suns_.sun[k].halo[0];
  if (told_.x <= 0.0) { return vec3f(0.0); }
  let way = suns_.sun[k].seen.xyz;
  let off = degrees(sunOff_(d, way));
  let reach = told_.y;
  let tone = suns_.sun[k].halo[1];
  let outer = suns_.sun[k].halo[2];
  let shape = suns_.sun[k].halo[3];
  let shell = suns_.sun[k].halo[4];
  // Its poles as they are seen: over one, it is round.
  let north = suns_.sun[k].north.xyz;
  let leans = north - way * dot(north, way);
  let aside = length(leans);
  let pole = leans / max(aside, 1e-6);
  let across = normalize(d - way * dot(d, way) + vec3f(1e-9, 0.0, 0.0));
  let high = dot(across, pole);
  let level = dot(across, cross(pole, way));
  let pressed = mix(vec2f(max(shape.x, shape.y)), shape.xy, smoothstep(0.0, 0.5, aside));
  let out_ = max(off * length(vec2f(level, high) * pressed) - told_.w, 0.0);
  var g = told_.x * (0.62 / (1.0 + pow(out_ / reach, told_.z)) + 0.75 / (1.0 + pow(out_ / (0.3 * reach), 2.6)));
  if (outer.w > 0.0) { g += outer.w * smoothstep(0.0, 0.5, aside) * sunPoint_(off * abs(high) - 0.8 * told_.w, off * level, shape.z, shape.w, px); }
  if (shell.z < 0.0) {
    g += shell.x * smoothstep(1.5 * shell.y, 0.5 * shell.y, out_);
  } else if (shell.x > 0.0) {
    let round_ = clamp(atan2(high, level) / 6.2831853 + 0.5, 0.0, 0.999999);
    for (var i = 0; i < 2; i++) {
      let f = f32(i);
      let there = (out_ - shell.y * (1.0 + 0.75 * f)) / max(shell.z * (1.0 + 0.6 * f), 0.7 * px);
      let broken = pow(sunRound_(round_, 5u + 4u * u32(i), 51u + u32(i)), 2.2) * (0.55 + 0.45 * sunRound_(round_, 61u, 53u + u32(i)));
      g += shell.x * (1.0 - 0.45 * f) * broken * exp(-there * there);
    }
  }
  // (Round its disc, not over it: its face is seen.)
  var rs = degrees(fr.u_seen.x);
  if (k > 0) { rs = degrees(fr.u_suns[k - 1].w); }
  let kind = i32(suns_.sun[k].shape.w);
  if (kind >= HOLE_DISC_) {
    g *= smoothstep(0.0, 0.5 * rs, off);
  } else {
    rs *= suns_.sun[k].shape.y;
    let soft = suns_.sun[k].edge.w * rs + px;
    g *= mix(1.0, smoothstep(rs - soft, rs + soft, off), smoothstep(1.5, 4.0, rs / px));
  }
  let first = mix(tone.rgb, vec3f(1.0), tone.w);
  return g * mix(mix(first, tone.rgb, smoothstep(0.0, 1.1 * reach, out_)), outer.rgb, smoothstep(0.5 * reach, 1.8 * reach, out_));
}
