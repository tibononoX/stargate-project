//! uses: bound, made/blocks, made/globe, made/inputs, suns_told

// The strongest other sun's light, or the northern lights' (world/src/sky/northern.rs), from its own side (docs/rust-plan/19-the-suns/04-the-steps.md). The sky's light has it already, as it falls on level ground: here is the
// difference, more on what faces it, less on what is turned from it or stands in its shade, nothing on level ground in the open. So nothing changes under one sun.

// What stands round the eye in its way: by a picture of its own, coarser than the first sun's (world/src/moment/suns.rs), where one is drawn.
fn besideOpen_(at: vec3f, n: vec3f) -> f32 {
  if (suns_.besideTo.w < 0.5) {
    return 1.0;
  }
  let q: vec3f = (fr.u_sunsee3 * vec4f(at + n * 0.06, 1.0)).xyz * 0.5 + 0.5;
  let in_: f32 = smoothstep(0.0, 0.08, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y))) * step(q.z, 1.0);
  if (in_ <= 0.0) {
    return 1.0;
  }
  return mix(1.0, shadowAt_sunMap3(q, 1.0 / 2048.0, 0.0004), in_);
}
fn besideOn_(to: vec3f, light: vec3f, spread: f32, at: vec3f, n: vec3f, soft: f32) -> vec3f {
  let faces: f32 = besideFaces_(dot(n, to), soft);
  var open_: f32 = soft;
  if (faces > 0.0 && soft <= 0.0) {
    open_ = besideOpen_(at, n);
  }
  return light * (faces * open_ - spread * besideFaces_(to.y, soft));
}
// On what stands by the eye, `at` on the chart, facing `n`: to be given as much as the sky's light is there.
fn besideFalls_(at: vec3f, n: vec3f) -> vec3f {
  if (suns_.beside.y <= 0.0) {
    return vec3f(0.0);
  }
  return besideOn_(suns_.besideTo.xyz, suns_.beside.xyz, suns_.beside.w, at, n, max(-suns_.besideTo.w, 0.0));
}
// The same on what has the sky's light by how far it looks up, half of it on a wall (metal.wgsl `metalLit_`): as much of that sun taken off as came with it. The whole
// of it was, and the gate's side turned from its world's second sun had less than no red nor green: blue-black (ticket 182, 2026-12-26).
fn besideMetal_(at: vec3f, n: vec3f) -> vec3f {
  if (suns_.beside.y <= 0.0) {
    return vec3f(0.0);
  }
  return besideOn_(suns_.besideTo.xyz, suns_.beside.xyz, suns_.beside.w * (0.5 + 0.5 * n.y), at, n, max(-suns_.besideTo.w, 0.0));
}
// On the land, pixel by pixel, as its own place has that sun: told by `starLitAt`, asked before.
fn besideLand_(at: vec3f, n: vec3f) -> vec3f {
  if (besideLight_.y <= 0.0) {
    return vec3f(0.0);
  }
  return besideOn_(besideTo_, besideLight_, 1.0, at, n, besideSoft_);
}
