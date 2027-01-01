//! uses: bound, made/blocks, ran

// The water simulated near the eye, read by what draws the water's top (pass/water_corners.wgsl, pass/water.wgsl).
// At rel, m off the eye along its chart: how high it stands over the still level, m, dry ground as it stands; how deep it is; how white; how much of the ruled waves is still there beside
// it: 1 where it holds none but what moved in it.
struct Ran_ { is_: bool, high: f32, deep: f32, white: f32, keep: f32 }
fn ranRead_(at: vec2f) -> vec4f { return textureSampleLevel(u_ran, paint, at / (RAN_APART_ * f32(RAN_SIDE_)), 0.0); }
fn ranAt_(rel: vec2f) -> Ran_ {
  if (ranAsk_.stood.w == 0.0 || max(abs(rel.x), abs(rel.y)) > RAN_REACH_) {
    return Ran_(false, 0.0, 0.0, 0.0, 1.0);
  }
  let o: vec4f = ranRead_(fr.u_eyeAt.xz + rel);
  return Ran_(true, o.x, o.y, o.z, o.w);
}
// How it leans there, over so many metres.
fn ranLeans_(rel: vec2f, over: f32) -> vec2f {
  let at: vec2f = fr.u_eyeAt.xz + rel;
  let x: vec2f = vec2f(0.5 * over, 0.0);
  return vec2f(ranRead_(at + x).x - ranRead_(at - x).x, ranRead_(at + x.yx).x - ranRead_(at - x.yx).x) / over;
}
