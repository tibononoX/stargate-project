//! uses: bound, carries, cave, cave_skin, piece

// A cave's wall by its mesh's corners (forms/src/caves/nets.rs), laid on the chart; one with its own rock's pictures wanders from where it was cut (`out`'s last: how far
// it may there; `soft`'s: down to a hand's width, or in its broad sway alone), its paint staying with its rock. The earth spilt from its floor over the land (told as -100 and under: lids.rs `SPILLS`) is
// nearer than it is by as much as it would be some centimetres higher: the land as it is drawn stands off its own height by that, and lines of grass showed through the earth.
@vertex
fn corners(@location(0) spot: vec3f, @location(1) out: vec4f, @location(2) told: vec2f, @location(3) which: u32, @location(4) soft: vec4f) -> CaveSeen {
  let c = &cavesOf[which];
  var real: vec3f = spot;
  if ((*c).beds.z >= 0.0 && out.w > 0.0) {
    real += out.w * skinWander_(spot, soft.w);
  }
  let at: vec3f = (*c).at.xyz + (*c).right.xyz * real.x + (*c).up.xyz * real.y + (*c).back.xyz * real.z;
  let with_: Carries_ = carries_(at);
  let rel: vec3f = at - fr.u_eyeAt;
  var seen: vec4f = placed(dr.u_see * vec4f(rel, 1.0));
  if (told.y < -99.0) {
    let far: f32 = length(rel);
    let nearer: f32 = min(0.05 * far / max(abs(dot(rel, (*c).up.xyz)), 0.3), 0.5);
    seen.z *= far / max(far - nearer, 0.3 * far);
  }
  return CaveSeen(seen, at, spot, out.xyz, told, with_.air, with_.shine, which, soft.xyz);
}
