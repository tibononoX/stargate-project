// What a far tree's dot is told, from its point's one corner to its pixel (pass/dotted.wgsl): where its middle is on the screen (x, y, w) and how many pixels
// wide it is; then what its pixels are told (dots.wgsl `Dotted`).
struct Telling {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) on: vec4u,
  @location(1) @interpolate(flat) its: vec4u,
  @location(2) @interpolate(flat) light: vec4u,
  @location(3) @interpolate(flat) rest: vec4u,
}
