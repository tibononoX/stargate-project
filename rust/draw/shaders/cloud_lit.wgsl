//! uses: bound, clouded, fromHigh, made/air, made/blocks, made/globe

// The light clouds stand in, asked by both passes that draw some: the flat ones (pass/clouds.wgsl) and those marched near (pass/cloudMarch.wgsl).
// The land's share of the light under them that comes back up to their undersides.
const FROM_LAND_: f32 = 0.12;
// A low sun on their undersides: how much of its light they show, till which height of it (its sine), and how much deeper its colour is on them than it comes to them (its
// blue most, its green a little: orange; all alike, it went coral red). The last two as the land has them (world/src/sky/light.rs `under_clouds`).
const LIT_: f32 = 0.3;
const LOW_SUN_: f32 = 0.3;
const DEEPER_: vec3f = vec3f(0.0, 0.3, 1.4);
// How low a sun or a moon stands over them, 0 to 1, by its height's sine. (Not from far off: a world's evening edge is as its light is.)
fn evening_(mu: f32, wide: f32) -> f32 { return (1.0 - smoothstep(0.0, LOW_SUN_, mu)) * (1.0 - smoothstep(1.5, 4.0, wide)); }
// Its light on them as they show it. (Gold round it, deeper away from it; little of it while it is still some way up, or they were mustard.)
fn warm_(light: vec3f, evening: f32, towards: f32) -> vec3f {
  let deeper: vec3f = DEEPER_ * evening * evening * (1.0 - 0.6 * pow(max(towards, 0.0), 6.0));
  return light * pow(max(light / max(max(light.x, max(light.y, light.z)), 1e-9), vec3f(1e-6)), deeper);
}
// Another sun's or a moon's light there, and what it gives their sky, as the land has them (made/globe `starLitAt`).
fn bodyOn_(m: i32, mu: f32, up: f32, sky: ptr<function, vec3f>) -> vec3f {
  let its: vec3f = fr.u_star * (fr.u_eye / 3.1415927) * fr.u_bodyLight[m].xyz;
  var light: vec3f = its * sunOnLand(up, mu);
  *sky += its * skyLightAt(up, mu);
  mistVeil(up * world_.R_ + fr.u_land.x, &light, sky, mu);
  return light;
}
