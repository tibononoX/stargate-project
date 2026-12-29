// What the jumper's HUD lays on the land itself (draw/src/onland.rs): where it may set down, the ridges in the dark, the sweep. All in the eye's own
// frame (right, up, ahead; m).
struct OnLand {
  // The window, px; a pixel's way from the eye a pixel off its middle; how bright it all is.
  window: vec2f,
  per_px: f32,
  bright: f32,
  // The way up; how much the eye lacks light, 0 to 1.
  up: vec4f,
  // The jumper: the middle of its room, 1 where the eye is in it; its port, its roof's way and its nose's, each with half of how far it reaches there.
  middle: vec4f,
  port: vec4f,
  top: vec4f,
  nose: vec4f,
  // Two outlines on the ground, four rows each: its middle, how strong; its level way right and how the ground rises along it; the same ahead; its colour,
  // 1 where the ground refuses it.
  prints: array<vec4f, 8>,
  // The sweep: the ground it goes out from, for how long it has gone, s (none: under 0); the gate's middle, how far round it reaches (none: 0).
  sweep: vec4f,
  gate: vec4f,
  // Night vision's colour: the ship's own; how many times the light a white sheet on the land gives makes one of day.
  edge: vec4f,
  // The ship's outline (`u_outlines`): its first place in its own frame, port and nose, m; how many places a metre (0: not there yet); its layer.
  sole: vec4f,
  // The first outline: how far out of it the second line lies, m, by how high the ship is; how far off its plane a pixel is still the ground, m; half of the ship's length and of its breadth, with the
  // room it keeps.
  how: vec4f,
  // What stands in its way: right of its middle and ahead of it, how far round it reaches, m, 1 where there is one.
  against: array<vec4f, 4>,
  // Where its ground refuses it, 0 to 1: three rows across, left, middle, right, each from its back to its nose.
  ill: array<vec4f, 3>,
}
@group(3) @binding(152) var u_outlines: texture_2d_array<f32>;
@group(3) @binding(128) var<uniform> onland: OnLand;
