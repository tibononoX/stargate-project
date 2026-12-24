//! uses: bound, made/blocks, made/globe

// What glows, in true amounts (docs/rust-plan/15-the-new-light, step L2c), where the scene's picture holds light: the event horizon, its foam, the kawoosh, the gate's
// chevrons, its DHD's keys and its dome. How bright each is on the whole, cd/m2: the numbers its light on the land is worked out from (sim/src/gate_light.rs `SHOWN`,
// which holds these to them).
const HORIZON_CD_: f32 = 206.9;
const KAWOOSH_CD_: f32 = 600.0;
const LAMP_CD_: f32 = 38.5;
// How bright each is on the whole as it is painted, of white (measured on the game's pictures, 2026-12-24): the painting tells its colours and which of it is brighter,
// the lamp how bright it all is.
const HORIZON_PAINTED_: f32 = 0.164;
const KAWOOSH_PAINTED_: f32 = 0.525;
const LAMP_PAINTED_: f32 = 0.27;

// How bright a lamp of so many cd/m2, painted as bright as `mean` on the whole, is to the eye that looks at it, of its painting: by day, as open as that eye is, a lamp is
// far under a mid-grey, and is what it is; past one, where it is looked at the eye is used to it nine tenths of the way, in its log (what it lights round it, seven:
// world/src/moment/light.rs `USED`). No rule for the night: each part of an eye settles by what it sees, else every lamp was one white by night, its colours gone.
const MID_: f32 = 0.18;
const SETTLES_: f32 = 0.9;
fn lampSeenAs_(mean: f32, cd: f32) -> f32 {
  let x = cd / max(fr.u_adapted.y, 1e-6);
  return select(x, MID_ * pow(max(x, MID_) / MID_, 1.0 - SETTLES_), x > MID_) / mean;
}
// Its light where it is painted so.
fn glows_(painted_: vec3f, mean: f32, cd: f32) -> vec3f {
  return unencoded(painted_) * lampSeenAs_(mean, cd);
}
