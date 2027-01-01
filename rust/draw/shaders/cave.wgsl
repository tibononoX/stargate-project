// A cave near (draw/src/caves.rs): where it lies on the chart, its three ways and its mouth's floor; what it is painted as.
struct CaveOf {
  // Its three ways; last, whether it is limestone (1) or lava (0), how much of it drips, how much iron there is in what drips.
  right: vec4f,
  up: vec4f,
  back: vec4f,
  // How much of the ground round it lies under snow now, last.
  at: vec4f,
  // Its rock's colour, and the layer of its picture (none: -1); its floor's dust, and how much of it lies there; its roof's rock's layer, how glazed its
  // walls are, a number of its own; how much of the sky's light there is where the eye is, all of it out of a cave.
  rock: vec4f,
  dust: vec4f,
  how: vec4f,
  // How fast its beds climb along its x and its z; the first layer of its own rock's pictures (cave_skin.wgsl; none: under 0), how wet it is; where each of its
  // beds begins, from the lowest up.
  beds: vec4f,
  ends: array<vec4f, 32>,
  // Its mouth, and a hole in its roof where it has one.
  open: array<Open, 2>,
  // The land round its mouth: its cover, whether it is in the south (stones/seated.wgsl `groundAt_`); its world's two mosses, a colour in a number each (none: under 0).
  land: vec4f,
  // What is open of its mouth and of a hole in its roof, seen from over them (draw/src/caves.rs `Gap`).
  gaps: array<Gap_, 2>,
}
struct Gap_ { at: vec4f, way: vec4f, sides: array<vec4f, 16> }
// What of it is open, as an oval in the cave: its middle; its two ways, each over how far it reaches along it (world/src/caves/walled.rs `Opening`).
struct Open { mouth: vec4f, wide: vec4f, tall: vec4f }
@group(3) @binding(151) var<storage, read> cavesOf: array<CaveOf>;

struct CaveSeen {
  @builtin(position) at: vec4f,
  // Where on the chart; where in the cave, m; its wall's way out, in the cave.
  @location(0) on: vec3f,
  @location(1) spot: vec3f,
  @location(2) out: vec3f,
  // How much of the sky it sees; how much land is over it, m.
  @location(3) told: vec2f,
  @location(4) air: vec4f,
  @location(5) shine: vec4f,
  @location(6) @interpolate(flat) which: u32,
  // The way out of all that meets by there; its edges are worn by it.
  @location(7) soft: vec3f,
}
