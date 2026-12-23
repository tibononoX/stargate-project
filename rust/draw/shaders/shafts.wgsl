// The sun in the eye (draw/src/shafts.rs): what its two passes are told.
struct Shafts {
  // Where the sun falls on the window, 0 to 1 each way, its first row the lowest; the window's width over its height; how many window heights a radian is.
  sun: vec2f,
  aspect: f32,
  per_rad: f32,
  // Its light through what stands before it: its colour, as strong as it is laid; 1 where it is.
  colour: vec3f,
  on: f32,
  // The view's size, points.
  window: vec2f,
  pad: vec2f,
  // Each sun's glare in the eye, as the frame told it (`glareAt`: the first the sun's, held to how much of it is seen; the other suns' after); 1 where any is.
  glare: vec4f,
  suns: array<vec4f, 2>,
}
@group(3) @binding(46) var<uniform> shafts: Shafts;
