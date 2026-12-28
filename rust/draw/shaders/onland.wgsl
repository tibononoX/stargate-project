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
  // The colour of the land's edges in the dark: the ship's own.
  edge: vec4f,
}
@group(3) @binding(128) var<uniform> onland: OnLand;
