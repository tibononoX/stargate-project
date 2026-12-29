// The thin line round what the use key would act on (draw/src/outlined.rs).
struct Outlined {
  // The window, px; a pixel's way from the eye a pixel off its middle; how much of the line is there, 0 to 1.
  window: vec2f,
  per_px: f32,
  much: f32,
  // What of the window it may lie in, px: its least corner, its greatest.
  about_: vec4f,
  // The eye in the thing's own frame, then its right, its up and ahead there.
  eye: array<vec4f, 4>,
  // The thing's least corner (across, up, along), then how much higher it lies a metre farther along; its greatest, then 1 where it is round its middle.
  lo: vec4f,
  hi: vec4f,
  // How many points its outline has in that box (none: the box is), 1 where that is the thing itself, at 0 up, from where along it and by how much a metre it narrows; and those: across and along, two to a row.
  points: vec4f,
  line: array<vec4f, 6>,
}
@group(3) @binding(151) var<uniform> outlined: Outlined;
