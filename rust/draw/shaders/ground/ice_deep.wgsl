//! uses: bound, falls, ground/clear, ground/drift, ground/ice_tones, ground/shores, made/crowns, made/inputs, mirrored

// Clear ice near, seen into (rust-plan/20, part 15): in the place of ice_flat.wgsl in the program of the tiles that hold some (pass/sort.wgsl `ICE`), no other land's
// paying for it. Its ground is painted with the mean of what is seen into it, `ICE_INTO_`; here, that goes out and what is seen into it there comes in.
// How much of it is worked out there: none by a pixel 0.11 m wide, short of where its tiles end (pass/sort.wgsl); none where the ground's relief is seen in no depth.
fn iceNear_(px: f32) -> f32 { return select(0.0, iceInto_ * (1.0 - smoothstep(0.02, 0.11, px)), fr.u_parallax > 0.0); }
fn iceDeep_(c: vec3f, p: vec2f, rel: vec3f, px: f32) -> vec3f {
  let much: f32 = iceNear_(px);
  if (much <= 0.004) {
    return c;
  }
  let sun: vec2f = fr.u_sunTo.xz / max(length(fr.u_sunTo.xz), 1e-3);
  return max(c + much * (clearIce_(p, rel, sun, px) - ICE_INTO_), vec3f(0.0));
}
// How much of wet ground's own shine it has near: little, or the star stood in it as a lamp in a mist, ten degrees wide.
fn iceDull_(px: f32) -> f32 { return 1.0 - 0.8 * iceNear_(px); }
// Smoother than wet ground: more of the sky from low over it, and the star itself, small and bright, broken by what is uneven of its top.
fn iceGlint_(p: vec2f, look: vec3f, sun: vec3f, ambient: vec3f, direct: vec3f, px: f32) -> vec3f {
  let much: f32 = iceNear_(px);
  if (much <= 0.004) {
    return vec3f(0.0);
  }
  let wavy: vec2f = 0.05 * vec2f(patches_(p, 0.31, 0.5, 951u, px), patches_(p, 0.31, 2.0, 952u, px)) + 0.035 * vec2f(patches_(p, 0.047, 1.1, 953u, px), patches_(p, 0.047, 2.7, 954u, px));
  let n: vec3f = normalize(mix(v_out, g_n, 0.35) + vec3f(wavy.x, 0.0, wavy.y));
  let low: f32 = pow(1.0 - clamp(dot(n, look), 0.0, 1.0), 4.0);
  let glint: f32 = pow(max(dot(n, normalize(look + sun)), 0.0), 5000.0);
  let to: vec3f = reflect(-look, n);
  // (As off what is rough: the sky low down, in a valley, is behind its slopes.)
  var over_: vec3f = skyRough_(to, ambient);
  let shore_: f32 = woodsBeyond_(p, vec3f(-look.x, look.y, -look.z));
  if (shore_ > 0.01) {
    over_ = mix(crownsBeside_(Falls_(sun, direct, ambient, vec3f(0.0)), shore_, to, 1.0), over_, woodGaps(shore_, max(to.y, 0.35), 0.95));
  }
  return 0.85 * much * (0.55 * low * over_ + 2.6 * glint * direct);
}
