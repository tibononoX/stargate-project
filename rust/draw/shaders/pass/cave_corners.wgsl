//! uses: bound, carries, cave, piece

// A cave's wall by its mesh's corners (forms/src/caves/mesh.rs), laid on the chart.
@vertex
fn corners(@location(0) spot: vec3f, @location(1) out: vec3f, @location(2) told: vec2f, @location(3) which: u32) -> CaveSeen {
  let c = &cavesOf[which];
  let at: vec3f = (*c).at.xyz + (*c).right.xyz * spot.x + (*c).up.xyz * spot.y + (*c).back.xyz * spot.z;
  let with_: Carries_ = carries_(at);
  return CaveSeen(placed(dr.u_see * vec4f(at - fr.u_eyeAt, 1.0)), at, spot, out, told, with_.air, with_.shine, which);
}
