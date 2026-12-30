// The lines that come under the jumper in space (draw/src/sped.rs): what its pass is told each frame, each of them.
struct Sped {
  // The window, px; a pixel's way from the eye a pixel off its middle.
  window: vec2f,
  per_px: f32,
  pad: f32,
  // Their light, a whole one's.
  light: vec4f,
}
@group(3) @binding(121) var<uniform> sped: Sped;
// A line, two in a row: one end in the eye's frame (right, up, ahead; m) and half its thickness; its other end and how strong it is.
@group(3) @binding(122) var<storage, read> spedMarks: array<vec4f>;

struct SpedSeen {
  @builtin(position) at: vec4f,
  // Across it, -1 to 1; along it, px from its tail.
  @location(0) @interpolate(linear) local: vec2f,
  // How long it is on the window, px; how strong.
  @location(1) @interpolate(flat) long: f32,
  @location(2) @interpolate(flat) strong: f32,
  // How much of its light is left where it is narrower than a pixel.
  @location(3) @interpolate(linear) left: f32,
}
