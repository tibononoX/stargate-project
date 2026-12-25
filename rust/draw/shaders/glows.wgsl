//! uses: bound, made/blocks, made/globe

// What glows, where the scene's picture holds light (docs/rust-plan/15-the-new-light): the event horizon, its foam, the kawoosh, the gate's chevrons, its DHD's keys
// and its dome. Each is seen as it is painted, by night as by day: the eye that looks at it has settled to it. And by day it is stronger still, to stand out in the
// sun as the show's does (the owner, 2026-12-25, of these lamps told as bright as they light the land: "it should clearly emit light and be stronger than this"). Its
// colours are its painting's, whatever the light round it. What it casts is another number, dimmed on their word (sim/src/gate_light.rs `DIMMED`).
// (Measured on their clip of the show, 2026-12-25: its pool beside sand in the sun, from the middle to the rim, against ours beside the same.)
const BY_DAY_: f32 = 2.0;
// From how bright a view on the eye is by day, cd/m2, and from which on wholly.
const DUSK_CD_: f32 = 3.0;
const DAY_CD_: f32 = 300.0;

// How many times its painting's light a lamp gives this eye.
fn lampStrong_() -> f32 {
  return mix(1.0, BY_DAY_, smoothstep(log(DUSK_CD_), log(DAY_CD_), log(max(fr.u_adapted.y, 1e-6))));
}
// Its light where it is painted so. (White held a little under, as `paintedOver` has it.) Stronger, it keeps on the screen the colour it is painted: the eye's curve
// pales what is bright, so its brightest part is given that many times its light, and the others in proportion of what the screen shows of them.
fn glows_(painted_: vec3f) -> vec3f {
  let shows: vec3f = unencoded(min(painted_, vec3f(0.98)));
  let most: f32 = max(shows.x, max(shows.y, shows.z));
  if (most <= 0.0) {
    return vec3f(0.0);
  }
  return uncurved(shows * ((1.0 - pow(1.0 - most, lampStrong_())) / most));
}
// How much of what lies behind what glows is hidden. (Its cover comes out of a picture of eight bits, a hair under whole; and the sun is some hundred thousand times what
// a screen shows as white: with that hair it shone through the open gate's water, 2026-12-25.)
fn wholly_(cover_: f32) -> f32 {
  return select(cover_, 1.0, cover_ > 0.97);
}
