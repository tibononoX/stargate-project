//! uses: made/blocks, made/inputs, world

// Near the eye the water is drawn apart from its bed (docs/rust-plan/28-water, WA3): the land lies by its bed (made/pass_pack_corners), and over all that stands or lies in it
// goes the water's own top, which is seen through (pass/water.wgsl). Over the last third of the way to `apartTo_`, m off, the bed rises to the top, and what water it is no longer
// under is painted on it, as all of it is from there on: the same losses by the same depths, so that no line shows where the one becomes the other.
// How far: 240 m by still water, further where waves are to be seen standing over one another (`Waves::reach`, told beside the first range, which no piece reads).
fn apartTo_() -> f32 { return max(fr.u_range[0].z, 240.0); }
// Under deeper water than this nothing of its bed is seen, and it is drawn no deeper, m.
const LOST_IN_: f32 = 40.0;
// How much slower light goes in water: by it a way into it is bent, and a bed looks nearer than it is (pass/water.wgsl).
const BENDS_: f32 = 1.333;
// Each colour lost in a metre of water inland, down and back up: the red first, as in the sea, and of the green and the blue more than there, by what is washed into it and lives in it.
const INLAND_TAKES_: vec3f = vec3f(0.65, 0.24, 0.27);

// How much of its water is drawn apart at a point of the land, 0 to 1: kept with each pixel of it (`sunkKept_`), read by its colour (`sunkRead_`). The rest is painted.
var<private> sunk_: f32 = 0.0;

// Whether any is: `fr.u_seaWaves.w`, 0; under it, the land whole as it was, over it the eye is under water (`drowned`).
fn waterApart_() -> bool { return fr.u_seaWaves.w == 0.0; }

// How much of it is, so far off, its top so high and its bed so deep, m, by its climate (v_climate, v_k, v_north): none where it may be ice, which lies on it. `iceBy_` has none over these
// warmths, whatever its country (1.74 °C at the most) and its floes (none 2 steps under their edge): a deep sea freezes later than shallows, and salt water later than a lake.
fn sunkAt_(off: f32, high: f32, deep: f32) -> f32 {
  // (A sea is as warm as its map says it is, however deep: what is kept with a point is that brought to the sea's level from its map's floor, 4 km down, some 26 degC colder. How its floor
  // rises over its map's makes a deep one's ice come sooner, by some 2 degC at the most: `openSea`.)
  let sea: f32 = smoothstep(150.0, 240.0, deep) * (1.0 - smoothstep(1.0, 3.0, abs(high - fr.u_land.x)));
  let summer: f32 = v_climate.x + v_k.x - fr.u_land.z * (high - fr.u_land.x + sea * min(v_lie.z, 0.0)) - 2.0 * sea;
  let now: f32 = summer - v_k.x + v_k.x * mix(-fr.u_season, fr.u_season, smoothstep(-0.05, 0.05, v_north.z));
  let shallow: f32 = 1.5 * smoothstep(-300.0, 0.0, -deep);
  let salt: f32 = 2.2 * (1.0 - smoothstep(1.0, 3.0, abs(high - fr.u_land.x)));
  return (1.0 - smoothstep(0.6667 * apartTo_(), apartTo_(), off)) * smoothstep(0.0, 1.0, summer - min(5.3 + shallow, 6.5)) * smoothstep(0.0, 1.0, now - min(1.4 + shallow - salt, 2.6));
}

// Kept in the last eight bits of how wide its pixel is, where no river's run is (flow.wgsl `flowInto_`, which has them there).
fn sunkKept_(wide: u32) -> u32 { return (wide & ~255u) | u32(clamp(sunk_, 0.0, 1.0) * 255.0 + 0.5); }
fn sunkRead_(wide: u32) { sunk_ = f32(wide & 255u) / 255.0; }
