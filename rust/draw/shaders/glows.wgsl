//! uses: bound, made/blocks, made/globe

// What glows, in true amounts (docs/rust-plan/15-the-new-light, step L2c), where the scene's picture holds light: the event horizon, its foam, the kawoosh, the gate's
// chevrons, its DHD's keys and its dome. How bright each is on the whole, cd/m2: the numbers its light on the land is worked out from (sim/src/gate_light.rs `SHOWN`,
// which holds these to them).
const HORIZON_CD_: f32 = 206.9;
const KAWOOSH_CD_: f32 = 600.0;
const LAMP_CD_: f32 = 38.5;
// How bright each is on the whole as it is painted, in the eye's own units: the light that is shown so (`painted`; measured on the game's pictures, 2026-12-24, their
// whites held as below).
const HORIZON_PAINTED_: f32 = 0.303;
const KAWOOSH_PAINTED_: f32 = 1.216;
const LAMP_PAINTED_: f32 = 0.73;

// How much of its painting's light a lamp of so many cd/m2, painted as bright as `mean` on the whole, gives the eye as open as it is now. By day it is what it is, next to
// nothing in the sun. By night it is seen as it is painted, and no more: the eye that looks at it has settled to it, and each part of an eye settles by what it sees.
fn lampSeenAs_(mean: f32, cd: f32) -> f32 {
  let x = cd / max(fr.u_adapted.y, 1e-6) / mean;
  return x / sqrt(1.0 + x * x);
}
// Its light where it is painted so. (White held a little under, as `paintedOver` has it.)
fn glows_(painted_: vec3f, mean: f32, cd: f32) -> vec3f {
  return painted(min(painted_, vec3f(0.98))) * lampSeenAs_(mean, cd);
}
