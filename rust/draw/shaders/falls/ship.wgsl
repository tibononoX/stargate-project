//! uses: bound, falls, falls/shade, made/globe, ship, suns_told

// The light that falls on the jumper: where it flies, in the air or out of it, as it is told (desk/src/jumpered.rs: the land's under it, or `space_lit`,
// sim/src/aboard/lamps.rs: the sun's own there, no sky's, the planet's by how much of the view it fills).
fn fallsShip_() -> Falls_ {
  return Falls_(shp.u_sun, shp.u_direct, shp.u_ambient, shp.u_groundLight);
}

// How far the light's way goes on inside what holds it all (its hull, its pods and bays out: `u_holds`, its corners, forms/src/jumper/hull.rs) from a place of it.
fn shipOut_(p: vec3f) -> f32 {
  let to: vec3f = fallsShip_().to;
  let way: vec3f = select(to, vec3f(1e-4), abs(to) < vec3f(1e-4));
  let far: vec3f = max((shp.u_holds[0].xyz - p) / way, (shp.u_holds[1].xyz - p) / way);
  return clamp(min(far.x, min(far.y, far.z)), 0.0, 30.0);
}
// How much of that light no hill (`hills`, asked at its corners) and no tree, rock nor gate keeps from a place of it; `at`: the same on the chart.
fn shipOpen_(p: vec3f, at: vec3f, hills: f32) -> f32 {
  // (In space the sun's own way, which those pictures may not be drawn by.)
  let to: vec3f = mat3x3f(shp.u_park[0].xyz, shp.u_park[1].xyz, shp.u_park[2].xyz) * fallsShip_().to;
  if (hills <= 0.0 || dot(to, fr.u_sunTo) < 0.9998) {
    return hills;
  }
  return hills * standsOpen_(at, shipOut_(p) + 0.05, shp.u_holds[0].w);
}
// The strongest other sun's on its outside, facing `n`, as falls/suns has it, but for what stands in its way: `besideFalls_`.
fn besideShip_(n: vec3f) -> vec3f {
  let to: vec3f = suns_.besideTo.xyz;
  let soft: f32 = max(-suns_.besideTo.w, 0.0);
  let faces: f32 = besideFaces_(dot(mat3x3f(shp.u_park[0].xyz, shp.u_park[1].xyz, shp.u_park[2].xyz) * n, to), soft);
  return max(suns_.beside.xyz, vec3f(0.0)) * (faces - suns_.beside.w * besideFaces_(to.y, soft) * (0.5 + 0.5 * n.y));
}
