//! uses: bound, falls, falls/shade, made/globe, ship, suns_told

// The light that falls on the jumper: where it flies, in the air or out of it, as it is told (desk/src/jumpered.rs: the land's under it, or `space_lit`,
// sim/src/aboard/lamps.rs: the sun's own there, no sky's, the planet's by how much of the view it fills).
fn fallsShip_() -> Falls_ {
  return Falls_(shp.u_sun, shp.u_direct, shp.u_ambient, shp.u_groundLight);
}

// How much a face takes of a light as wide as half of all there is to see, or narrower (`s`: the sine of half its width; `c`: its way's cosine): with no edge at any width.
fn broad_(c: f32, s: f32) -> f32 {
  let near: f32 = select(max(c, 0.0), (c + s) * (c + s) / (4.0 * max(s, 1e-4)), abs(c) < s);
  return mix(near, 0.5 + 0.5 * c, pow(s, 12.0));
}
// What its world's lit side sends up to it (planetshine: `Sky::shine`, world/src/sky/shine.rs), on a face `n`: from all the ground under it near the ground, from
// where that side is, high up.
fn groundShip_(n: vec3f) -> vec3f {
  return fallsShip_().ground * broad_(dot(n, shp.u_groundTo.xyz), shp.u_groundTo.w);
}
// The same as what mirrors has it that way (`up`: how much that looks over the chart's own horizon): the ground all round, or that side's bright face alone, its rim soft.
fn groundSeen_(d: vec3f, up: f32) -> vec3f {
  let s: f32 = max(shp.u_groundTo.w, 0.02);
  let all: f32 = pow(s, 12.0);
  let edge: f32 = sqrt(max(0.0, 1.0 - s * s));
  let face: f32 = smoothstep(edge - 0.25 * s, edge + 0.25 * s * s, dot(d, shp.u_groundTo.xyz)) / (s * s);
  return fallsShip_().ground * (all * (1.0 - up) + (1.0 - all) * face);
}
// Which way is up, in its own ways.
fn upShip_() -> vec3f {
  return vec3f(shp.u_park[0].y, shp.u_park[1].y, shp.u_park[2].y);
}

// Close to its star that is no beam: a ball as wide as half of all there is to see, that lights a face even turned past square from it (`u_wide`: its light on a face turned to it, for an
// eye open as it is; the sine of how wide it is; none anywhere else). What a face so turned (`c`: its cosine) takes of it past what its beam gives.
fn wideOf_(c: f32) -> f32 {
  let s: f32 = shp.u_wide.w;
  return broad_(c, s) - (1.0 - pow(s, 12.0)) * max(c, 0.0);
}
fn wideShip_(n: vec3f) -> vec3f {
  if (shp.u_wide.w <= 0.0) { return vec3f(0.0); }
  return shp.u_wide.xyz * wideOf_(dot(n, fallsShip_().to));
}
// The same in its cabin: what comes in by the windshield, as much as that is turned to it, spread from there; `day`: how much a face there sees out.
fn wideIn_(n: vec3f, day: f32) -> vec3f {
  if (shp.u_wide.w <= 0.0) { return vec3f(0.0); }
  let glass: vec3f = vec3f(0.0, 0.79467, 0.60704);
  let c: f32 = dot(glass, fallsShip_().to);
  // (And a little of it goes round from wall to wall.)
  return shp.u_wide.xyz * (wideOf_(c) + (1.0 - pow(shp.u_wide.w, 12.0)) * max(c, 0.0) * shp.u_wide.w) * (day * (0.55 + 0.45 * dot(n, glass)) + 0.03);
}
// Its face in what mirrors, that way.
fn wideSeen_(d: vec3f) -> vec3f {
  let s: f32 = shp.u_wide.w;
  if (s <= 0.0) { return vec3f(0.0); }
  let edge: f32 = sqrt(max(0.0, 1.0 - s * s));
  return shp.u_wide.xyz / (s * s) * pow(s, 12.0) * smoothstep(edge - 0.03, edge + 0.03, dot(d, fallsShip_().to));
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
