//! uses: bound, kinds, suns, suns_told, made/blocks

// Each kind of star's own glare, out in space (world/src/sky/halo.rs): a halo of its colours, the owner's choices of 2026-12-30.

// The `k`th's, looking that way, as it is shown over black (1 less e to the less it); `px`: a pixel's width, degrees.
fn sunHalo_(k: i32, d: vec3f, px: f32) -> vec3f {
  let told_ = suns_.sun[k].halo[0];
  if (told_.x <= 0.0) { return vec3f(0.0); }
  let way = suns_.sun[k].seen.xyz;
  let off = degrees(sunOff_(d, way));
  let reach = told_.y;
  let tone = suns_.sun[k].halo[1];
  let outer = suns_.sun[k].halo[2];
  // Its poles as they are seen: over one, it is round.
  let north = suns_.sun[k].north.xyz;
  let leans = north - way * dot(north, way);
  let aside = length(leans);
  let across = normalize(d - way * dot(d, way) + vec3f(1e-9, 0.0, 0.0));
  let high = dot(across, leans / max(aside, 1e-6));
  let much = 1.0 + abs(outer.w) * aside;
  let part = select(high * high, 1.0 - high * high, outer.w > 0.0);
  let out_ = max(off * sqrt(1.0 + (much * much - 1.0) * part) - told_.w, 0.0);
  var g = told_.x * (0.62 / (1.0 + pow(out_ / reach, told_.z)) + 0.75 / (1.0 + pow(out_ / (0.3 * reach), 2.6)));
  // (Round its disc, not over it: its face is seen.)
  var rs = degrees(fr.u_seen.x);
  if (k > 0) { rs = degrees(fr.u_suns[k - 1].w); }
  if (i32(suns_.sun[k].shape.w) >= HOLE_DISC_) {
    g *= smoothstep(0.0, 0.5 * rs, off);
  } else {
    rs *= suns_.sun[k].shape.y;
    let soft = suns_.sun[k].edge.w * rs + px;
    g *= mix(1.0, smoothstep(rs - soft, rs + soft, off), smoothstep(1.5, 4.0, rs / px));
  }
  let first = mix(tone.rgb, vec3f(1.0), tone.w);
  return g * mix(mix(first, tone.rgb, smoothstep(0.0, 1.1 * reach, out_)), outer.rgb, smoothstep(0.5 * reach, 1.8 * reach, out_));
}
